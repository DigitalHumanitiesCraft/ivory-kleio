//! Keep a second store without a session. After each individual commit, compare
//! the kept reports with fresh queries, including refusals and search metadata.

mod mixed;

use std::collections::{BTreeMap, BTreeSet};

use ivory_kleio::evidence::query;
use ivory_kleio::record::Id;
use ivory_kleio::session::Session;
use ivory_kleio::store::{Commit, Store};
use ivory_kleio::view::Perspective;
use ivory_kleio::{revision, script};
use mixed::Mixed;
use serde_json::{Value, json};

const UNRELATED: &str = r#"on 2026-12-30
agent Keeper person "Archivist"
source Catalogue synthetic "Inventory"
  shelf "location" wording "Box 12"
claim Location by Keeper from shelf because "Catalogue"
  archive shelfmark "Box 12"
adopt Location by Keeper because "Checked"
commit "inventory""#;

struct Watch {
    question: String,
    perspective: Perspective,
    without: BTreeSet<Id>,
}

impl Watch {
    fn open(question: &str) -> Self {
        Self {
            question: question.into(),
            perspective: Perspective::Open,
            without: BTreeSet::new(),
        }
    }

    fn fresh(&self, store: &Store) -> Value {
        query(
            store,
            store.revision(),
            &self.perspective,
            &self.without,
            &self.question,
            false,
            None,
        )
        .unwrap()
    }
}

// Independently compare what the reports show for each combination, even
// when adding a choice changes the order in which the answers are enumerated.
fn conclusion(report: &Value) -> Value {
    let mut branches = BTreeMap::new();
    for outcome in report["outcomes"].as_array().into_iter().flatten() {
        for (index, picks) in outcome["combinations"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
        {
            let mut found = outcome["findings"].clone();
            for f in found.as_array_mut().unwrap() {
                f["by_combination"] = f["by_combination"][index].clone();
            }
            branches.insert(
                picks.to_string(),
                json!([
                    found,
                    outcome["gaps"],
                    outcome["refusal"],
                    outcome["subtotals"][index]
                ]),
            );
        }
    }
    json!([
        report["refusal"],
        report["relevant"],
        report["contradictions"],
        report["contradiction_evidence"],
        branches
    ])
}

fn updated_names<'a>(event: &'a Value, field: &str) -> BTreeSet<&'a str> {
    let names: BTreeSet<_> = event[field]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    assert_eq!(event[field], json!(names), "unordered or duplicate names");
    names
}

#[test]
fn random_changes_agree_with_fresh_queries_after_each_step() {
    let mut random = Mixed::new(0x1254_8123);
    let mut changes = 0;
    let mut refused = 0;
    let mut accepted_steps = 0;
    let mut recomputed = 0;
    for round in 0..24 {
        random.begin();
        let mut store = Store::in_memory();
        revision::append(&mut store, UNRELATED, 0).unwrap();
        let mut session = Session::new(Store::in_memory());
        session.append(UNRELATED, 0).unwrap();

        // Watch questions before the mixed collection has been entered, so that
        // previously unknown names and searches with no hits both occur.
        let mut watches = BTreeMap::from([
            (
                "archive",
                Watch {
                    perspective: Perspective::AdoptedBy("Keeper".into()),
                    ..Watch::open("find ?s where archive shelfmark ?s")
                },
            ),
            ("links", Watch::open("find ?x, ?y where ?x p ?y")),
            ("dates", Watch::open("find ?x, ?d where ?x date ?d")),
        ]);
        for name in ["one", "two"] {
            let (perspective, without) = random.view();
            watches.insert(
                name,
                Watch {
                    question: random.question(),
                    perspective,
                    without,
                },
            );
        }
        let mut previous = BTreeMap::new();
        for (&name, w) in &watches {
            session
                .watch(
                    name,
                    &w.question,
                    w.perspective.clone(),
                    w.without.clone(),
                    None,
                )
                .unwrap();
            previous.insert(name, conclusion(&w.fresh(&store)));
        }

        let text = format!("{}{}", random.commits(), random.commits());
        for (note, records) in script::parse(&text).unwrap().commits {
            let at = store.revision();
            let input = script::write(&[Commit {
                revision: at + 1,
                note: note.clone(),
                records: records.clone(),
            }]);
            let event = session.append(&input, at);
            let accepted = store.commit(&note, records).is_ok();
            let step = format!("round {round}, step {note}: {input}");
            assert_eq!(event.is_ok(), accepted, "{step}: {event:?}");
            assert_eq!(session.revision(), store.revision(), "{step}");

            let mut changed = BTreeSet::new();
            for (&name, w) in &watches {
                let fresh = w.fresh(&store);
                assert_eq!(
                    session.report(name).unwrap(),
                    fresh,
                    "{step}: {}",
                    w.question
                );
                let current = conclusion(&fresh);
                if current != previous[name] {
                    changed.insert(name);
                    previous.insert(name, current);
                }
            }
            if let Ok(event) = event {
                assert_eq!(event["revision"], store.revision());
                let selected = updated_names(&event, "reselected");
                let computed = updated_names(&event, "recomputed");
                let rechecked = updated_names(&event, "rechecked");
                accepted_steps += 1;
                recomputed += computed.len();
                assert!(
                    selected.iter().all(|name| watches.contains_key(name)),
                    "{step}"
                );
                assert!(computed.is_subset(&selected), "{step}: {event}");
                assert!(rechecked.is_disjoint(&selected), "{step}: {event}");
                assert!(rechecked.is_subset(&changed), "{step}: {event}");
                assert!(
                    changed.is_subset(&(&selected | &rechecked)),
                    "{step}: {event}"
                );
                assert_eq!(updated_names(&event, "changed"), changed, "{step}");
                assert!(!computed.contains("archive"), "{step}: {event}");
                if at > 1 {
                    changes += changed.len();
                }
            } else {
                refused += 1;
                assert!(changed.is_empty());
            }
        }
    }
    assert!(changes > 0 && refused > 0);
    eprintln!(
        "{accepted_steps} commits, {refused} refusals, {recomputed} recomputations across five watches per session"
    );
}

#[test]
fn losing_one_ground_changes_only_the_view_that_rejects_it() {
    let mut session = Session::new(Store::in_memory());
    session
        .append(
            r#"on 2026-12-30
agent A person "Editor"
source S synthetic "Mill sale"
  t "charter" wording "on behalf of the hospital"
  u "letter" wording "with the hospital's money"
claim Charter by A from t because "Representation"
  sale buyer hospital
claim Letter by A from u because "Funds"
  sale buyer hospital
adopt Charter by A because "Reviewed"
adopt Letter by A because "Reviewed"
commit "sale""#,
            0,
        )
        .unwrap();
    let question = "find ?who where sale buyer ?who";
    session
        .watch("open", question, Perspective::Open, BTreeSet::new(), None)
        .unwrap();
    session
        .watch(
            "editor",
            question,
            Perspective::AdoptedBy("A".into()),
            BTreeSet::new(),
            None,
        )
        .unwrap();
    let before = session.report("editor").unwrap();
    let edit = "on 2026-12-30\nreject Charter by A because \"Uncertain\"";
    let valid = format!("{edit}\ncommit \"review\"");
    let bad = format!("{edit}\nagent A person \"duplicate\"\ncommit \"invalid\"");
    assert!(session.append(&valid, 0).is_err());
    assert!(session.append(&bad, 1).is_err());
    assert_eq!(session.report("editor").unwrap(), before);
    let event = session.append(&valid, 1).unwrap();
    assert_eq!(event["changed"], json!(["editor"]));
    assert_eq!(event["recomputed"], json!(["editor"]));
    for (name, expected) in [
        ("open", json!([["Charter"], ["Letter"]])),
        ("editor", json!([["Letter"]])),
    ] {
        let report = session.report(name).unwrap();
        let buyer = &report["outcomes"][0]["findings"][0];
        assert_eq!(buyer["values"]["who"], "hospital");
        assert_eq!(buyer["grounds"], expected);
        assert_eq!(report["decisions"].as_array().unwrap().len(), 3);
    }
}

#[test]
fn empty_searches_gain_and_lose_paths_through_identity_rules_and_choices() {
    let mut session = Session::new(Store::in_memory());
    session
        .append(
            r#"on 2026-12-30
agent A person "Editor"
source S synthetic "Register"
  t "entry" wording "1520a"
claim Read by A from t because "Citation"
  entry citation "1520a"
  other candidate r1
commit "register""#,
            0,
        )
        .unwrap();
    let open = Perspective::Open;
    for (name, question) in [
        ("links", "find ?r where entry candidate ?r"),
        ("derived", "find ?r where entry target ?r"),
    ] {
        session
            .watch(name, question, open.clone(), BTreeSet::new(), None)
            .unwrap();
    }
    assert_eq!(
        session.report("links").unwrap()["outcomes"][0]["findings"],
        json!([])
    );
    assert_eq!(
        session.report("derived").unwrap()["refusal"]["kind"],
        "unknown_name"
    );
    let edits = [
        (
            "claim Identity by A from t because \"Same entry\"\n  entry is other",
            json!(["links"]),
        ),
        (
            "claim Rule by A assumed because \"Hypothesis\"\n  ?x target ?r if ?x candidate ?r",
            json!(["derived"]),
        ),
        (
            "claim Direct by A from t because \"Another reading\"\n  entry candidate r2",
            json!(["derived", "links"]),
        ),
        (
            "choice C by A one of Direct, Identity because \"Exclusive\"",
            json!(["derived", "links"]),
        ),
        (
            "release C by A because \"Allow both\"",
            json!(["derived", "links"]),
        ),
        (
            "withdraw Identity by A because \"No match\"",
            json!(["derived", "links"]),
        ),
        (
            "withdraw Direct by A because \"Uncertain\"",
            json!(["derived", "links"]),
        ),
    ];
    for (index, (body, expected)) in edits.iter().enumerate() {
        let input = format!("on 2026-12-30\n{body}\ncommit \"change\"");
        let event = session.append(&input, index + 1).unwrap();
        assert_eq!(&event["changed"], expected, "{body}");
        assert!(updated_names(&event, "changed").is_subset(&updated_names(&event, "recomputed")));
        for name in ["links", "derived"] {
            if name == "derived" && index == 0 {
                continue;
            }
            let report = session.report(name).unwrap();
            let outcomes = report["outcomes"].as_array().unwrap();
            assert_eq!(outcomes.len(), if index == 3 { 2 } else { 1 });
            let values: Vec<_> = outcomes
                .iter()
                .flat_map(|outcome| outcome["findings"].as_array().unwrap())
                .map(|finding| finding["values"]["r"].as_str().unwrap())
                .collect();
            let expected: &[&str] = match index {
                0 | 1 => &["r1"],
                2 | 4 => &["r1", "r2"],
                3 => &["r2", "r1"],
                5 => &["r2"],
                _ => &[],
            };
            assert_eq!(values, expected, "{name}: {body}");
        }
    }
}
