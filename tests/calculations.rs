//! Expected operands follow the rates and quantities in the case records.

use ivory_kleio::{
    evidence::{query, reproduce},
    script,
    store::Store,
    view::Perspective,
};
use serde_json::{Value, json};

fn load(text: &str) -> Store {
    let mut store = Store::in_memory();
    script::parse(text).unwrap().store(&mut store).unwrap();
    store
}

#[test]
fn legacy_cycles_preserve_the_old_choice_only_for_reproduction() {
    let store = load(
        r#"on 2026-12-30
agent A person "Editor"
claim Path by A assumed because "Cycle"
  a seed b
  a left b if a right b
  a left b if a seed b
  a right b if a left b
  a tail b if a right b
commit "Path""#,
    );
    let mut before: Value = serde_json::from_str(include_str!("fixtures/cycle-v2.json")).unwrap();
    reproduce(&store, &before).unwrap();
    let answer = ask(&store, 1, "whether a left b");
    let direct = json!([["Path", 0], ["Path", 2]]);
    assert_eq!(
        answer["outcomes"][0]["findings"][0]["witnesses"][0]["claims"],
        direct
    );
    before["outcomes"][0]["findings"][0]["witnesses"][0]["claims"] = direct;
    assert!(reproduce(&store, &before).is_err());
}

#[test]
fn a_denial_uses_the_expression_that_identifies_the_missing_value() {
    for constraint in ["single paid", "complete e paid ?v"] {
        let store = load(&format!(
            r#"on 2026-12-30
agent A person "Editor"
claim List by A assumed because "One payment"
  {constraint}
  e paid 3
commit "Amount""#
        ));
        let answer = ask(&store, 1, "whether e paid 2 + 2");
        assert_eq!(answer["outcomes"][0]["findings"][0]["denied"], true);
        assert_eq!(
            steps(&answer),
            &json!([{"at":"question","operation":"add","operands":["2","2"],"result":"4"}])
        );
    }
}

#[test]
fn a_proven_zero_uses_the_calculated_filter() {
    let store = load(
        r#"on 2026-12-30
agent A person "Editor"
claim List by A assumed because "All payments"
  complete ?x paid ?v
  e paid 3
commit "Amount""#,
    );
    let answer = ask(&store, 1, "find ?n where ?n := count ?x of (?x paid 2 + 2)");
    assert_eq!(answer["outcomes"][0]["findings"][0]["values"]["n"], "0");
    assert_eq!(
        steps(&answer),
        &json!([{"at":"question","operation":"add","operands":["2","2"],"result":"4"}])
    );
}

#[test]
fn a_fraction_of_a_day_survives_in_the_result_and_comparison() {
    let store = load(
        r#"on 2026-12-30
agent A person "Editor"
context modern "January style"
context day "Day"
context year "Year"
claim Date by A assumed because "Date"
  modern calendar "julian"
  modern year_begins "01-01"
  e date 1700-01-01 @modern
commit "Date""#,
    );
    let answer = ask(
        &store,
        1,
        "find ?d where e date ?t, ?d := ?t + 1/2 [day], ?d > ?t",
    );
    let later = "1700-01-01 + 0.5 [day]";
    assert_eq!(answer["outcomes"][0]["findings"][0]["values"]["d"], later);
    let rows = steps(&answer).as_array().unwrap();
    assert_eq!(
        rows.last().unwrap(),
        &json!({"at":"question","operation":">","operands":[later,"1700-01-01"],"result":"yes"})
    );
    let shifted = ask(
        &store,
        1,
        "find ?a, ?b where e date ?t, ?d := ?t + 1/2 [day], ?a := ?d + 1 [year], ?b := or(?t, ?d)",
    );
    assert_eq!(
        shifted["outcomes"][0]["findings"][0]["values"],
        json!({
            "a":"1701-01-01 + 0.5 [day]",
            "b":"1700-01-01 | 1700-01-01 + 0.5 [day]"
        })
    );
}

fn ask(store: &Store, revision: usize, question: &str) -> Value {
    let report = |whole| {
        query(
            store,
            revision,
            &Perspective::Open,
            &Default::default(),
            question,
            whole,
            None,
        )
        .unwrap()
    };
    let result = report(false);
    assert_eq!(result["outcomes"], report(true)["outcomes"]);
    reproduce(store, &result).unwrap();
    result
}

fn steps(report: &Value) -> &Value {
    &report["outcomes"][0]["findings"][0]["witnesses"][0]["calculations"]
}

#[test]
fn the_rule_and_question_have_separate_steps_and_old_reports_keep_their_contract() {
    let store = load(
        r#"on 2026-12-30
agent A person "Editor"
source S synthetic "Guild register"
  t "entry" wording "3"
claim Read by A from t because "Reading"
  e paid 3
claim Rate by A assumed because "Conversion"
  ?e worth ?n * 240 if ?e paid ?n
commit "Reading""#,
    );
    let mut old: Value =
        serde_json::from_str(include_str!("fixtures/calculation-v2.json")).unwrap();
    reproduce(&store, &old).unwrap();
    let mut answer = ask(&store, 1, "find ?n where e worth ?n, ?n + 1 > 0");
    assert_eq!(answer["version"], 8);
    assert_eq!(
        steps(&answer),
        &json!([
            {"at":["Rate",0],"operation":"multiply","operands":["3","240"],"result":"720"},
            {"at":"question","operation":"add","operands":["720","1"],"result":"721"},
            {"at":"question","operation":">","operands":["721","0"],"result":"yes"}
        ])
    );
    old["outcomes"][0]["findings"][0]["witnesses"][0]["claims"] = json!([]);
    assert!(reproduce(&store, &old).is_err());
    answer["outcomes"][0]["findings"][0]["witnesses"][0]["calculations"][0]["result"] =
        json!("721");
    assert!(reproduce(&store, &answer).is_err());
}

#[test]
fn the_conversion_changes_but_neither_purchase_counts_twice() {
    let store = load(include_str!("../cases/quantities-5-rye.ivory"));
    for (revision, rule, rate, quantity, total) in [
        (1, "R4", "0.8", "48", "88"),
        (2, "R6", "8/9", "160/3", "280/3"),
    ] {
        let answer = ask(
            &store,
            revision,
            "find ?n where ?n := sum ?p in_arnsee_measure of (hospital bought ?p, ?p in_arnsee_measure ?q)",
        );
        let rows = steps(&answer).as_array().unwrap();
        assert_eq!(rows.len(), 7);
        assert!(rows.iter().any(|s| s["at"] == json!([rule, 0])
            && s["operation"] == "divide"
            && s["result"] == rate));
        assert!(rows.contains(&json!({"at":["Prices",1],"operation":"multiply","operands":["60",rate],"result":quantity})));
        assert!(rows.contains(&json!({"at":["Prices",1],"operation":"in_unit","operands":[quantity,"arnsee"],"result":format!("{quantity} [arnsee]")})));
        assert_eq!(
            rows.last().unwrap(),
            &json!({"at":"question","operation":"sum","items":["rye_arnsee","rye_bruck"],"operands":["40 [arnsee]",format!("{quantity} [arnsee]")],"result":format!("{total} [arnsee]")})
        );
        let incomplete = ask(
            &store,
            revision,
            "find ?n where ?n := sum ?p in_arnsee_measure of (hospital bought ?p)",
        );
        assert_eq!(incomplete["outcomes"][0]["findings"], json!([]));
        assert_eq!(
            incomplete["outcomes"][0]["gaps"][0]["sum"],
            format!("{total} [arnsee]")
        );
    }
}

#[test]
fn comparisons_use_the_bounds_known_at_that_point() {
    let store = load(include_str!("../cases/quantities-6-plague.ivory"));
    let answer = ask(
        &store,
        1,
        "whether plague deaths ?n [person], ?n >= 270, ?n <= 330",
    );
    assert_eq!(
        steps(&answer),
        &json!([
            {"at":"question","operation":">=","operands":["0..","270"],"result":"possibly"},
            {"at":"question","operation":"<=","operands":["270..","330"],"result":"possibly"}
        ])
    );
}

#[test]
fn equal_results_keep_separate_calculations() {
    let store = load(
        r#"on 2026-12-30
agent A person "Editor"
claim First by A assumed because "First rate"
  e fee 3
  e worth ?n * 12 if e fee ?n
claim Second by A assumed because "Second rate"
  e fee 6
  e worth ?n * 6 if e fee ?n
choice Rates by A one of First, Second because "Alternative rates"
commit "Rates""#,
    );
    let mut answer = ask(&store, 1, "find ?n where e worth ?n");
    let f = &answer["outcomes"][0]["findings"][0];
    for (i, (rule, operands)) in [("First", ["3", "12"]), ("Second", ["6", "6"])]
        .into_iter()
        .enumerate()
    {
        let expected =
            json!([{"at":[rule,1],"operation":"multiply","operands":operands,"result":"36"}]);
        assert_eq!(f["witnesses"][i]["calculations"], expected);
        assert_eq!(
            f["by_combination"][i]["witnesses"][0]["calculations"],
            expected
        );
    }
    answer["outcomes"][0]["findings"][0]["by_combination"][0]["witnesses"][0]["calculations"] =
        json!([]);
    assert!(reproduce(&store, &answer).is_err());
}

#[test]
fn a_calculated_range_can_qualify_a_denial_through_an_alias() {
    let store = load(
        r#"on 2026-12-30
agent A person "Editor"
claim List by A assumed because "Full list"
  complete a worth ?x
claim Link by A assumed because "Alias"
  b is a
claim Range by A assumed because "Reading"
  b fee 1..3
claim Rate by A assumed because "Conversion"
  a worth ?n * 2 if a fee ?n
commit "Range""#,
    );
    let result = ask(&store, 1, "whether not a worth 4");
    let w = &result["outcomes"][0]["findings"][0]["witnesses"][0];
    assert_eq!(w["claims"], json!([["List", 0]]));
    assert!(w.get("calculations").is_none());
    assert!(w.get("applications").is_none());
    assert_eq!(
        w["qualified_by"]["applications"],
        json!([{"at":["Rate",0],
        "bindings":{"n":"1..3"},"within":[],"holds":"certain","subject":"a",
        "property":"worth","value":"2..6","denied":false}])
    );
    assert_eq!(
        w["qualified_by"]["calculations"],
        json!([{"at":["Rate",0],"operation":"multiply","operands":["1..3","2"],"result":"2..6"}])
    );
}
