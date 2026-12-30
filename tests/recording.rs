//! Recording order is independent of the dates in the historical evidence.
use ivory_kleio::{
    evidence::{query, reproduce},
    revision, script,
    session::Session,
    store::Store,
    view::Perspective,
};
use serde_json::{Value, json};

const QUESTION: &str = "find ?n where entry amount ?n";
const START: &str = r#"on 2026-12-20
agent M machine "Reader"
agent A person "Editor"
agent Q person "Researcher"
source S synthetic "Register"
  t "page 1 line 3" feature "digit region"
claim Read by M from t because "First image"
  entry digits 4
  entry year 1705
claim Parse by A assumed because "Digits give the recorded amount"
  entry amount ?n if entry digits ?n
adopt Parse by A because "Reviewed rule"
commit "Enter""#;
const ACCEPT: &str = r#"on 2026-12-21
adopt Read by A because "Reviewed first image"
commit "Accept""#;
const REVISE: &str = r#"on 2026-12-18
source Scan synthetic "Second image"
  u "page 1 line 3" feature "wider crop"
claim Correction by A from t, u replaces Read because "A second digit is visible"
  entry digits 14
commit "Record earlier annotation""#;

fn place(revision: usize, position: usize) -> Value {
    json!({"revision":revision,"position":position})
}

fn open(store: &Store, text: &str) -> Value {
    query(
        store,
        store.revision(),
        &Perspective::Open,
        &Default::default(),
        text,
        false,
        Some(&"Q".into()),
    )
    .unwrap()
}

fn amount(report: &Value) -> &Value {
    assert_eq!(report["outcomes"].as_array().unwrap().len(), 1);
    assert_eq!(
        report["outcomes"][0]["findings"].as_array().unwrap().len(),
        1
    );
    &report["outcomes"][0]["findings"][0]["values"]["n"]
}

#[test]
fn an_earlier_annotation_can_be_entered_later_without_inheriting_adoption() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history");
    let mut s = Session::new(Store::create(&path).unwrap());
    s.append(START, 0).unwrap();
    for (name, view) in [
        ("open", Perspective::Open),
        ("editor", Perspective::AdoptedBy("A".into())),
    ] {
        s.watch(name, QUESTION, view, Default::default(), Some("Q".into()))
            .unwrap();
    }
    let initial = s.report("open").unwrap();
    assert_eq!(amount(&initial), "4");
    assert_eq!(
        s.report("editor").unwrap()["outcomes"][0]["findings"],
        json!([])
    );
    let checkpoint = s.checkpoint();
    let accept = s.append(ACCEPT, 1).unwrap();
    let first = s.report("editor").unwrap();
    assert_eq!(amount(&first), "4");
    let bad = "on 2026-12-22\nreject Read by A because \"Trial\"\nagent Q person \"Duplicate\"\ncommit \"Fail\"";
    assert!(s.append(bad, 2).is_err());
    assert_eq!(s.report("editor").unwrap(), first);
    assert_eq!(open(s.store(), QUESTION), s.report("open").unwrap());
    let revise = s.append(REVISE, 2).unwrap();
    let corrected = s.report("open").unwrap();
    assert_eq!(amount(&corrected), "14");
    assert_eq!(amount(&s.report("editor").unwrap()), "4");
    let decide=s.append("on 2026-12-23\nadopt Correction by A because \"Checked both images\"\ncommit \"Adopt\"",3).unwrap();
    let current = s.report("editor").unwrap();
    assert_eq!(amount(&current), "14");
    assert_eq!(
        current["interpretations"]["Correction"]["made_on"],
        "2026-12-18"
    );
    assert_eq!(current["interpretations"]["Read"]["made_on"], "2026-12-20");
    assert_eq!(current["decisions"][1]["decided_on"], "2026-12-21");
    for (section, id, revision, position) in [
        ("agents", "M", 1, 0),
        ("agents", "A", 1, 1),
        ("agents", "Q", 1, 2),
        ("sources", "S", 1, 3),
        ("traces", "t", 1, 4),
        ("interpretations", "Read", 1, 5),
        ("interpretations", "Parse", 1, 6),
        ("sources", "Scan", 3, 0),
        ("traces", "u", 3, 1),
        ("interpretations", "Correction", 3, 2),
    ] {
        assert_eq!(
            current[section][id]["recorded_at"],
            place(revision, position),
            "{id}"
        );
    }
    for (at, expected) in [place(1, 7), place(2, 0), place(4, 0)]
        .into_iter()
        .enumerate()
    {
        assert_eq!(current["decisions"][at]["recorded_at"], expected);
    }
    assert_eq!(first["traces"]["t"], current["traces"]["t"]);
    let delta = revision::compare(
        s.store(),
        2,
        4,
        &Perspective::AdoptedBy("A".into()),
        QUESTION,
    )
    .unwrap();
    assert_eq!(
        delta["before"]["interpretations"]["Read"],
        first["interpretations"]["Read"]
    );
    assert_eq!(delta["after"]["decisions"], current["decisions"]);
    let export = script::write(s.store().commits());
    drop(s);
    let mut resumed = Session::new(Store::open(&path).unwrap());
    assert_eq!(
        resumed.resume(checkpoint).unwrap(),
        vec![accept, revise, decide]
    );
    assert_eq!(resumed.report_at("open", 1).unwrap(), initial);
    assert_eq!(resumed.report_at("editor", 2).unwrap(), first);
    assert_eq!(resumed.report_at("open", 3).unwrap(), corrected);
    assert_eq!(resumed.report("editor").unwrap(), current);
    let mut restored = Store::in_memory();
    script::parse(&export)
        .unwrap()
        .store(&mut restored)
        .unwrap();
    for report in [initial, first, corrected, current] {
        reproduce(&restored, &report).unwrap();
    }
}

#[test]
fn event_positions_refer_to_the_log_even_when_the_report_omits_other_events() {
    let text = r#"on 2026-12-30
agent Q person "Reader"
context wider "Region"
context local "District" in wider
reported Speech x claim yes within local
claim Hidden by Q assumed because "Other"
  y off topic
adopt Hidden by Q because "Other"
claim Other by Q assumed because "Unrelated"
  y off elsewhere
choice Unrelated by Q one of Hidden, Other because "Other question"
release Unrelated by Q because "Other"
claim First by Q assumed because "First"
  a says Speech
claim Second by Q assumed because "Second"
  a says Speech
choice C by Q one of First, Second because "Compare"
adopt First by Q because "Reviewed"
release C by Q because "Allow both"
adopt First by Q because "Reviewed"
release C by Q because "Allow both"
commit "Compare""#;
    let mut s = Session::new(Store::in_memory());
    s.append(text, 0).unwrap();
    let report = open(s.store(), "whether a says Speech");
    assert!(report["interpretations"].get("Hidden").is_none());
    assert_eq!(report["decisions"].as_array().unwrap().len(), 2);
    assert_eq!(report["releases"].as_array().unwrap().len(), 2);
    assert_eq!(report["decisions"][0]["recorded_at"], place(1, 12));
    assert_eq!(report["releases"][0]["recorded_at"], place(1, 13));
    assert_eq!(report["decisions"][1]["recorded_at"], place(1, 14));
    assert_eq!(report["releases"][1]["recorded_at"], place(1, 15));
    assert_eq!(report["alternatives"]["C"]["recorded_at"], place(1, 11));
    assert_eq!(report["reported"]["Speech"]["recorded_at"], place(1, 3));
    assert_eq!(report["contexts"]["local"]["recorded_at"], place(1, 2));
    assert_eq!(report["contexts"]["wider"]["recorded_at"], place(1, 1));
    reproduce(s.store(), &report).unwrap();
    let mut tampered = report;
    tampered["decisions"][0]["recorded_at"] = place(1, 14);
    assert!(reproduce(s.store(), &tampered).is_err());
}

#[test]
fn moving_a_record_changes_the_evidence_even_at_the_same_final_revision() {
    let mut s = Session::new(Store::in_memory());
    s.append(START, 0).unwrap();
    s.append(ACCEPT, 1).unwrap();
    let before = open(s.store(), QUESTION);
    let mut moved = Session::new(Store::in_memory());
    let mut commits = script::parse(&format!("{START}\n{ACCEPT}"))
        .unwrap()
        .commits;
    let accept_rule = commits[0].1.pop().unwrap();
    commits[1].1.insert(0, accept_rule);
    let mut store = Store::in_memory();
    for (note, records) in commits {
        store.commit(&note, records).unwrap();
    }
    let after = open(&store, QUESTION);
    assert_eq!(before["outcomes"], after["outcomes"]);
    assert!(reproduce(&store, &before).is_err());
    moved
        .append(
            &START
                .replace("agent Q person \"Researcher\"\n", "")
                .replace(
                    "commit \"Enter\"",
                    "agent Q person \"Researcher\"\ncommit \"Enter\"",
                ),
            0,
        )
        .unwrap();
    moved.append(ACCEPT, 1).unwrap();
    let refusal = open(s.store(), "bad question");
    assert_eq!(refusal["refusal"]["kind"], "syntax");
    assert_eq!(refusal["agents"]["Q"]["recorded_at"], place(1, 2));
    assert!(reproduce(moved.store(), &refusal).is_err());
}
