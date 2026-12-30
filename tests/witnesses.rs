//! Each expected witness follows from the numbered claims in the test records.

use std::collections::BTreeSet;

use ivory_kleio::evidence::{query, reproduce};
use ivory_kleio::script;
use ivory_kleio::store::Store;
use ivory_kleio::view::Perspective;
use serde_json::{Value, json};

fn report(records: &str, question: &str) -> Value {
    let text = format!(
        r#"on 2026-12-30
agent A person "Editor"
agent M machine "Reader"
source S synthetic "Guild register"
  t "entry" wording "weaver"
{records}
commit "Readings""#
    );
    let mut store = Store::in_memory();
    script::parse(&text).unwrap().store(&mut store).unwrap();
    let ask = |whole| {
        query(
            &store,
            1,
            &Perspective::Open,
            &BTreeSet::new(),
            question,
            whole,
            None,
        )
        .unwrap()
    };
    let result = ask(false);
    assert_eq!(result["version"], 3);
    assert_eq!(result["outcomes"], ask(true)["outcomes"]);
    reproduce(&store, &result).unwrap();
    let mut changed = result.clone();
    changed["outcomes"][0]["findings"][0]["witnesses"] = json!([]);
    assert!(reproduce(&store, &changed).is_err());
    result
}

#[test]
fn legacy_reports_check_all_original_fields_without_inventing_witnesses() {
    let mut store = Store::in_memory();
    let source = r#"on 2026-12-30
agent A person "editor"
claim First by A assumed because "One"
  a p b
claim Second by A assumed because "Two"
  a p b
choice Two by A one of First, Second because "Exclusive"
commit "readings""#;
    script::parse(source).unwrap().store(&mut store).unwrap();
    let mut saved = query(
        &store,
        1,
        &Perspective::Open,
        &BTreeSet::new(),
        "whether a p b",
        false,
        None,
    )
    .unwrap();
    saved["version"] = json!(1);
    assert!(reproduce(&store, &saved).is_err());
    let f = &mut saved["outcomes"][0]["findings"][0];
    f.as_object_mut().unwrap().remove("witnesses");
    for branch in f["by_combination"].as_array_mut().unwrap() {
        branch.as_object_mut().unwrap().remove("witnesses");
    }
    reproduce(&store, &saved).unwrap();
    saved["outcomes"][0]["findings"][0]["by_combination"][0]["grounds"] = json!([["Second"]]);
    assert!(reproduce(&store, &saved).is_err());
}

#[test]
fn a_declared_premise_and_an_unused_rule_are_not_executed_claims() {
    let records = r#"claim Reading by M from t because "Transcription"
  line reads weaver
claim Link by A given Reading because "Tentative identification"
  entry trade weaver
  entry rank master
  entry town town_a
claim Rule by A assumed because "Two possible routes to membership"
  ?x member guild if ?x rank apprentice
  ?x member guild if ?x trade weaver, ?x rank master"#;
    let result = report(records, "find ?g where entry member ?g");
    let finding = &result["outcomes"][0]["findings"][0];
    assert_eq!(finding["values"]["g"], "guild");
    assert_eq!(finding["grounds"], json!([["Link", "Reading", "Rule"]]));
    assert_eq!(
        finding["witnesses"],
        json!([{"claims":[["Link",0],["Link",1],["Rule",1]],"reported":[]}])
    );
    assert_eq!(result["interpretations"]["Rule"]["assumed"], true);
    assert_eq!(result["interpretations"]["Link"]["agent"], "A");
    assert_eq!(result["interpretations"]["Reading"]["agent"], "M");
    assert_eq!(result["interpretations"]["Reading"]["traces"], json!(["t"]));
}

#[test]
fn equal_findings_keep_the_claim_positions_of_each_reading() {
    let records = r#"claim First by M from t because "First reconstruction"
  entry member guild
  entry rank master
claim Second by M from t because "Second reconstruction"
  entry rank apprentice
  entry member guild
choice Two by A one of First, Second because "Exclusive readings""#;
    let result = report(records, "whether entry member guild");
    let outcome = &result["outcomes"][0];
    let finding = &outcome["findings"][0];
    let first = json!({"claims":[["First",0]],"reported":[]});
    let second = json!({"claims":[["Second",1]],"reported":[]});
    assert_eq!(finding["grounds"], json!([["First"], ["Second"]]));
    assert_eq!(finding["witnesses"], json!([first, second]));
    assert_eq!(
        outcome["combinations"],
        json!([[{"member":"First"}],[{"member":"Second"}]])
    );
    let branches = &finding["by_combination"];
    assert_eq!(branches[0]["witnesses"], json!([first]));
    assert_eq!(branches[1]["witnesses"], json!([second]));
}

#[test]
fn a_sum_needs_the_items_their_values_and_the_distinction_between_them() {
    let records = r#"claim List by M from t because "Read the columns"
  a part_of page
  a fee 3
  b part_of page
  b fee 5
  c fee 9
claim Separate by A assumed because "Two payments"
  distinct a, b"#;
    let result = report(
        records,
        "find ?n where ?n := sum ?x fee of (?x part_of page)",
    );
    let finding = &result["outcomes"][0]["findings"][0];
    assert_eq!(finding["values"]["n"], "8");
    assert_eq!(finding["grounds"], json!([["List", "Separate"]]));
    assert_eq!(
        finding["witnesses"],
        json!([{"claims":[["List",0],["List",1],["List",2],["List",3],["Separate",0]],"reported":[],
        "calculations":[{"at":"question","operation":"sum","items":["a","b"],"operands":["3","5"],"result":"8"}]}])
    );
}

#[test]
fn a_wider_range_can_supply_the_context_for_a_narrower_value() {
    let records = r#"context then "then"
claim C by A assumed because "One value"
  single p
claim H by A from t because "Precise"
  a p 3
claim L by M from t because "Bounded"
  a p 1..5 within then"#;
    let result = report(records, "find ?n where a p ?n");
    let found = result["outcomes"][0]["findings"].as_array().unwrap();
    let scoped = found
        .iter()
        .find(|f| f["within"] == json!(["then"]))
        .unwrap();
    assert_eq!(scoped["grounds"], json!([["C", "H"]]));
    assert_eq!(
        scoped["witnesses"][0]["qualified_by"]["claims"],
        json!([["L", 0]])
    );
}

#[test]
fn qualifications_do_not_borrow_the_first_ground_of_an_earlier_condition() {
    let records = r#"claim P by A from t because "One"
  a tag b
claim Q by M from t because "Two"
  a tag b
claim C by A assumed because "Full list"
  complete a p ?x
claim F by M from t because "Reading"
  a p 1..3"#;
    let answer = report(records, "whether a tag b, not a p 2");
    let f = &answer["outcomes"][0]["findings"][0];
    assert_eq!(f["grounds"], json!([["C", "P"], ["C", "Q"]]));
    for w in f["witnesses"].as_array().unwrap() {
        assert_eq!(w["qualified_by"]["claims"], json!([["F", 0]]));
    }
}

#[test]
fn an_input_may_supply_a_value_and_limit_another_condition() {
    let records = r#"claim C by A assumed because "Full list"
  complete a p ?x
claim F by M from t because "Reading"
  a p 1..3"#;
    for q in [
        "find ?v where a p ?v, not a p 2",
        "find ?v where not a p 2, a p ?v",
    ] {
        let answer = report(records, q);
        let w = &answer["outcomes"][0]["findings"][0]["witnesses"][0];
        assert_eq!(w["claims"], json!([["C", 0], ["F", 0]]));
        assert_eq!(w["qualified_by"]["claims"], json!([["F", 0]]));
    }
}

#[test]
fn a_range_qualifies_a_denial_by_completeness() {
    let records = r#"claim C by A assumed because "Full list"
  complete a p ?x
claim F by M from t because "Reading"
  a p 1..3"#;
    for question in ["whether a p 2", "whether not a p 2"] {
        let report = report(records, question);
        let found = report["outcomes"][0]["findings"].as_array().unwrap();
        let denial = found
            .iter()
            .find(|f| f["grounds"] == json!([["C"]]))
            .unwrap();
        assert_eq!(denial["holds"], "possible");
        assert_eq!(denial["witnesses"][0]["claims"], json!([["C", 0]]));
        assert_eq!(
            denial["witnesses"][0]["qualified_by"]["claims"],
            json!([["F", 0]])
        );
    }
    let outside = report(records, "whether a p 4");
    let denial = &outside["outcomes"][0]["findings"][0];
    assert!(denial["witnesses"][0].get("qualified_by").is_none());
}

#[test]
fn identical_support_can_need_two_reported_statements_or_an_identity_chain() {
    let text = "reported Q a p b\nreported R b q c";
    let both = report(
        text,
        "find ?v where Q reports_value ?v, R reports_subject ?v",
    );
    assert_eq!(
        both["outcomes"][0]["findings"][0]["witnesses"],
        json!([{"claims":[],"reported":["Q","R"]}])
    );
    let text = r#"claim K by A from t because "Two names"
  a is c
  not a is d
  c part group
  d part group
claim Zero by A assumed because "Full list"
  complete ?x born_here a"#;
    let denial = report(text, "whether c is d");
    assert_eq!(
        denial["outcomes"][0]["findings"][0]["witnesses"][0]["claims"],
        json!([["K", 0], ["K", 1]])
    );
    let zero = report(text, "find ?n where ?n := count ?x of (?x born_here c)");
    assert_eq!(
        zero["outcomes"][0]["findings"][0]["witnesses"][0]["claims"],
        json!([["K", 0], ["Zero", 0]])
    );
}

#[test]
fn a_rule_cycle_does_not_replace_an_existing_derivation() {
    let text = r#"claim Path by A from t because "Transitive"
  a seed b
  a left b if a right b
  a left b if a seed b
  a right b if a left b
  a tail b if a right b"#;
    let left = report(text, "whether a left b");
    assert_eq!(
        left["outcomes"][0]["findings"][0]["witnesses"][0]["claims"],
        json!([["Path", 0], ["Path", 2]])
    );
    let result = report(text, "whether a right b");
    assert_eq!(
        result["outcomes"][0]["findings"][0]["witnesses"][0]["claims"],
        json!([["Path", 0], ["Path", 2], ["Path", 3]])
    );
}

#[test]
fn a_changed_rule_path_is_visible_with_unchanged_interpretations() {
    use ivory_kleio::{revision, session::Session};
    let mut live = Session::new(Store::in_memory());
    live.append(
        r#"on 2026-12-30
agent A person "editor"
claim Rule by A assumed because "Two clauses"
  a p b if Q reports_value v
  a p b if a seed v
  a seed v
commit "initial""#,
        0,
    )
    .unwrap();
    let q = "whether a p b";
    live.watch("p", q, Perspective::Open, BTreeSet::new(), None)
        .unwrap();
    let event = live
        .append("reported Q e says v\ncommit \"report\"", 1)
        .unwrap();
    let diff = revision::compare(live.store(), 1, 2, &Perspective::Open, q).unwrap();
    assert_eq!(diff["changes"]["supports"], false);
    assert_eq!(diff["changes"]["findings"], false);
    assert_eq!(diff["changes"]["witnesses"], true);
    assert_eq!(event["changed"], json!(["p"]));
}

#[test]
fn reported_content_has_a_witness_without_scholarly_endorsement() {
    let records = r#"reported ClaimA entry rank master
reported ClaimB entry rank apprentice"#;
    let result = report(records, "find ?v where ClaimA reports_value ?v");
    let finding = &result["outcomes"][0]["findings"][0];
    assert_eq!(finding["values"]["v"], "master");
    assert_eq!(finding["grounds"], json!([[]]));
    assert_eq!(
        finding["witnesses"],
        json!([{"claims":[],"reported":["ClaimA"]}])
    );
    assert_eq!(result["interpretations"], json!({}));
}
