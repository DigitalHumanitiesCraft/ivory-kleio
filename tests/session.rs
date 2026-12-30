//! Independently specified invalidation boundaries for a live native store.
use std::collections::BTreeSet;

use ivory_kleio::session::Session;
use ivory_kleio::store::Store;
use ivory_kleio::view::Perspective;
use serde_json::json;

fn session() -> Session {
    let mut session = Session::new(Store::in_memory());
    session
        .append(
            r#"on 2026-12-30
agent A person "Editor"
source S synthetic "Register"
  t "entry" wording "weaver"
claim Reading by A from t because "occupation"
  weber occupation weaver
claim Other by A from t because "different entry"
  schmidt member guild
commit "first""#,
            0,
        )
        .unwrap();
    session
}

fn watch(s: &mut Session, name: &str, q: &str) {
    s.watch(name, q, Perspective::Open, BTreeSet::new(), None)
        .unwrap();
}

#[test]
fn matching_shortened_grounds_cannot_certify_stability() {
    let mut s = Session::new(Store::in_memory());
    let claims = (0..33)
        .map(|id| format!("claim S{id:02} by A from t because \"Reading\"\n  a p b\n"))
        .collect::<String>();
    let script = format!(
        r#"on 2026-12-30
agent A person "Test"
source S synthetic "Page"
  t "row" wording "a"
{claims}claim Z by A from t because "Another reading"
  a p c
  a p b if Q reports_value v
commit "Readings""#
    );
    s.append(&script, 0).unwrap();
    watch(&mut s, "all", "find ?x where a p ?x");
    let checkpoint = s.checkpoint();
    let event = s
        .append("reported Q s q v\ncommit \"Further attestation\"", 1)
        .unwrap();
    assert_eq!(event["recomputed"], json!(["all"]));
    assert_eq!(event["changed"], json!([]));
    assert_eq!(event["uncertain_grounds"], json!(["all"]));
    s.forget("all").unwrap();
    assert_eq!(s.resume(checkpoint).unwrap(), vec![event]);
}

#[test]
fn all_case_questions_follow_every_revision_including_early_refusals() {
    use ivory_kleio::{evidence, script, store::Commit};
    use std::{fs, path::Path};

    let mut checked = 0;
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("cases")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "ivory") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        let case = script::parse(&text).unwrap();
        let mut s = Session::new(Store::in_memory());
        let mut names = Vec::new();
        for asked in case.questions {
            let query = text
                .lines()
                .skip(asked.line)
                .map(str::trim)
                .take_while(|line| !line.starts_with("->"))
                .filter(|line| !line.starts_with('#'))
                .collect::<Vec<_>>()
                .join(" ");
            let name = asked.line.to_string();
            s.watch(&name, &query, asked.perspective, asked.without, None)
                .unwrap();
            names.push(name);
        }
        let checkpoint = s.checkpoint();
        let mut events = Vec::new();
        for (at, (note, records)) in case.commits.into_iter().enumerate() {
            let write = script::write(&[Commit {
                revision: at + 1,
                note,
                records,
            }]);
            events.push(s.append(&write, at).unwrap());
            for name in &names {
                evidence::reproduce(s.store(), &s.report(name).unwrap())
                    .unwrap_or_else(|e| panic!("{}:{name} at {}: {e}", path.display(), at + 1));
                checked += 1;
            }
        }
        for name in &names {
            s.forget(name).unwrap();
        }
        assert_eq!(s.resume(checkpoint).unwrap(), events, "{}", path.display());
        for name in &names {
            assert_eq!(
                s.report(name).unwrap(),
                s.report_at(name, s.revision()).unwrap()
            );
        }
    }
    assert!(checked > 0);
    eprintln!("{checked} case reports across revisions");
}

#[test]
fn empty_lookups_are_dependencies_and_unrelated_lookups_are_reused() {
    let mut s = session();
    watch(&mut s, "empty", "find ?g where weber member ?g");
    watch(&mut s, "fixed", "find ?g where schmidt member ?g");
    watch(&mut s, "source", "find ?o where weber occupation ?o");
    let script = r#"on 2026-12-30
claim Derived by A given Reading because "Tentative inference"
  weber member guild
commit "hypothesis""#;
    let before = s.report("empty").unwrap();
    assert_eq!(before["outcomes"][0]["findings"], json!([]));
    let event = s.append(script, 1).unwrap();
    assert_eq!(
        event,
        json!({"revision":2,"rechecked":[],"reselected":["empty"],"recomputed":["empty"],"changed":["empty"],"uncertain_grounds":[]})
    );
    let after = s.report("empty").unwrap();
    assert_eq!(
        after["outcomes"][0]["findings"][0]["grounds"],
        json!([["Derived", "Reading"]])
    );
    assert_eq!(s.report("fixed").unwrap()["revision"], 2);
    assert!(s.append(script, 1).is_err());
    assert_eq!(s.report("empty").unwrap(), after);
    let next = s
        .append(
            "on 2026-12-30\nwithdraw Reading by A because \"reconsider\"\ncommit \"change\"",
            2,
        )
        .unwrap();
    assert_eq!(next["changed"], json!(["empty", "source"]));
    assert_eq!(next["recomputed"], next["changed"]);
    assert_eq!(s.report("empty").unwrap()["outcomes"], before["outcomes"]);
}

#[test]
fn restating_a_choice_can_change_enumeration_order_without_changing_findings() {
    let mut s = Session::new(Store::in_memory());
    s.append(
        r#"on 2026-12-30
agent A person "editor"
claim I1 by A assumed because "a"
  sale buyer b1
claim I2 by A assumed because "b"
  sale buyer b2
claim I3 by A assumed because "c"
  sale buyer b3
claim I4 by A assumed because "d"
  sale buyer b4
choice J1 by A one of I1, I2 because "one"
choice J2 by A one of I3, I4 because "two"
commit "readings""#,
        0,
    )
    .unwrap();
    watch(&mut s, "buyers", "find ?x where sale buyer ?x");
    let event = s
        .append(
            "choice J0 by A one of I3, I4 because \"second source\"\ncommit \"restate\"",
            1,
        )
        .unwrap();
    let data = s.report("buyers").unwrap();
    assert_eq!(data["alternatives"]["J0"]["grounds"], "second source");
    ivory_kleio::evidence::reproduce(s.store(), &data).unwrap();
    assert_eq!(event["changed"], json!([]));
}

#[test]
fn a_new_denial_can_widen_selection_without_changing_the_exact_inputs() {
    let mut s = Session::new(Store::in_memory());
    s.append(
        r#"on 2026-12-30
agent A person "editor"
claim AB by A assumed because "one"
  a p b
claim AC by A assumed because "another"
  a p c
commit "readings""#,
        0,
    )
    .unwrap();
    watch(&mut s, "fact", "whether a p b");
    let before = s.report("fact").unwrap();
    let event=s.append("on 2026-12-30\nclaim No by A assumed because \"denial\"\n  not x p d\ncommit \"change\"",1).unwrap();
    let after = s.report("fact").unwrap();
    ivory_kleio::evidence::reproduce(s.store(), &after).unwrap();
    assert_ne!(before["effort"]["selected"], after["effort"]["selected"]);
    assert_eq!(before["outcomes"], after["outcomes"]);
    assert_eq!(event["changed"], json!([]));
    assert_eq!(event["recomputed"], json!([]));
    assert_eq!(event["reselected"], json!(["fact"]));
}

#[test]
fn a_changed_validation_refusal_needs_no_search() {
    let mut s = Session::new(Store::in_memory());
    watch(&mut s, "unknown", "find ?x where aaa zzz ?x");
    assert_eq!(
        s.report("unknown").unwrap()["refusal"]["text"],
        "no record mentions aaa"
    );
    let event = s
        .append("agent aaa person \"editor\"\ncommit \"agent\"", 0)
        .unwrap();
    assert_eq!(
        s.report("unknown").unwrap()["refusal"]["text"],
        "no record mentions zzz"
    );
    assert_eq!(
        event,
        json!({"revision":1,"rechecked":["unknown"],"reselected":[],"recomputed":[],"changed":["unknown"],"uncertain_grounds":[]})
    );
}

#[test]
fn reports_refresh_decisions_even_when_computation_is_reused() {
    let mut s = session();
    let q = "find ?x where weber occupation ?x";
    watch(&mut s, "open", q);
    assert!(
        s.watch("open", q, Perspective::Open, BTreeSet::new(), None)
            .is_err()
    );
    assert!(
        s.watch(
            "bad",
            "not a question",
            Perspective::Open,
            BTreeSet::new(),
            None
        )
        .is_err()
    );
    assert!(
        s.watch(
            "ghost",
            q,
            Perspective::Open,
            BTreeSet::new(),
            Some("missing".into())
        )
        .is_err()
    );
    let event = s
        .append(
            "on 2026-12-30\nadopt Reading by A because \"checked\"\ncommit \"review\"",
            1,
        )
        .unwrap();
    assert_eq!(event["recomputed"], json!([]));
    let current = s.report("open").unwrap();
    assert_eq!(current["decisions"][0]["grounds"], "checked");
    ivory_kleio::evidence::reproduce(s.store(), &current).unwrap();
    s.forget("open").unwrap();
    assert!(s.report("open").is_err());
    assert!(s.forget("open").is_err());
}
