//! Independent examples for the evidence of a number that is not a total.

use ivory_kleio::{
    evidence::{query, reproduce},
    revision,
    session::Session,
    store::Store,
    view::Perspective,
};
use serde_json::{Value, json};

const TOTAL: &str = "find ?n where ?n := sum ?i cost of (?i in page)";
const PAGE: &str = r#"on 2026-12-30
agent A person "Editor"
agent M machine "Reader"
source S synthetic "Ledger"
  t "page" wording "a 5, b"
claim List by M from t because "Entries"
  a in page
  b in page
  distinct a, b
claim Amount by A from t because "Recorded amount"
  a cost 5
commit "First""#;

fn session(text: &str) -> Session {
    let mut s = Session::new(Store::in_memory());
    s.append(text, 0).unwrap();
    s
}

fn ask(s: &Session, q: &str) -> Value {
    let request = |whole| {
        query(
            s.store(),
            s.revision(),
            &Perspective::Open,
            &Default::default(),
            q,
            whole,
            None,
        )
        .unwrap()
    };
    let result = request(false);
    assert_eq!(result["outcomes"], request(true)["outcomes"]);
    reproduce(s.store(), &result).unwrap();
    assert!(result["outcomes"].is_array(), "{result}");
    result
}

#[test]
fn the_missing_entry_belongs_to_the_list_but_supplies_no_amount() {
    let mut s = session(PAGE);
    let mut old: Value = serde_json::from_str(include_str!("fixtures/subtotal-v3.json")).unwrap();
    reproduce(s.store(), &old).unwrap();
    old["outcomes"][0]["gaps"][0]["sum"] = json!("0");
    assert!(reproduce(s.store(), &old).is_err());
    let saved = ask(&s, TOTAL);
    let o = &saved["outcomes"][0];
    assert_eq!(o["findings"], json!([]));
    assert_eq!(o["gaps"][0]["sum"], "5");
    let proof = &o["subtotals"][0][0];
    assert_eq!(proof["missing"], json!(["b"]));
    assert_eq!(proof["property"], "cost");
    assert_eq!(proof["grounds"], json!([["Amount", "List"]]));
    assert_eq!(
        proof["witnesses"][0]["claims"],
        json!([["Amount", 0], ["List", 0], ["List", 1], ["List", 2]])
    );
    assert_eq!(
        proof["witnesses"][0]["calculations"],
        json!([{"at":"question","operation":"subtotal","items":["a"],"operands":["5"],"result":"5"}])
    );
    assert_eq!(saved["version"], 8);
    assert_eq!(saved["interpretations"]["List"]["agent"], "M");
    assert_eq!(saved["traces"]["t"]["content"], "a 5, b");
    let mut wrong = saved.clone();
    wrong["outcomes"][0]["subtotals"][0][0]["witnesses"][0]["calculations"][0]["items"] =
        json!(["b"]);
    assert!(reproduce(s.store(), &wrong).is_err());
    s.append(
        "on 2026-12-30\nclaim More by A from t because \"Another reading\"\n  b cost 0\ncommit \"Complete\"",
        1,
    )
    .unwrap();
    let now = ask(&s, TOTAL);
    assert_eq!(now["outcomes"][0]["findings"][0]["values"]["n"], "5");
    assert_eq!(now["outcomes"][0]["gaps"], json!([]));
    assert!(now["outcomes"][0].get("subtotals").is_none());
    reproduce(s.store(), &saved).unwrap();
}

#[test]
fn equal_subtotals_preserve_the_operations_under_each_reading() {
    let s = session(
        r#"on 2026-12-30
agent A person "Editor"
claim List by A assumed because "Two entries"
  a in page
  b in page
  distinct a, b
claim First by A assumed because "First rate"
  a fee 3
  a cost ?n * 12 if a fee ?n
claim Second by A assumed because "Second rate"
  a fee 6
  a cost ?n * 6 if a fee ?n
choice Rates by A one of First, Second because "Alternative rates"
commit "Read""#,
    );
    let answer = ask(&s, TOTAL);
    let o = &answer["outcomes"][0];
    assert_eq!(o["gaps"][0]["sum"], "36");
    assert_eq!(
        o["combinations"],
        json!([[{"member":"First"}],[{"member":"Second"}]])
    );
    for (i, (rule, operands)) in [("First", ["3", "12"]), ("Second", ["6", "6"])]
        .into_iter()
        .enumerate()
    {
        let w = &o["subtotals"][i][0]["witnesses"][0];
        assert_eq!(w["applications"][0]["bindings"], json!({"n":operands[0]}));
        assert_eq!(w["applications"][0]["at"], json!([rule, 1]));
        assert_eq!(
            w["calculations"][0],
            json!({"at":[rule,1],"operation":"multiply","operands":operands,"result":"36"})
        );
        assert_eq!(w["calculations"][1]["items"], json!(["a"]));
    }
}

#[test]
fn two_pages_have_equal_gaps_and_separate_subtotals() {
    let s = session(
        r#"on 2026-12-30
agent A person "Editor"
claim Pages by A assumed because "Two pages"
  p kind book
  q kind book
  a in p
  b in p
  b in q
  c in q
  a cost 5
  c cost 5
  distinct a, b, c
commit "Pages""#,
    );
    let answer = ask(
        &s,
        "find ?page, ?n where ?page kind book, ?n := sum ?i cost of (?i in ?page)",
    );
    let o = &answer["outcomes"][0];
    assert_eq!(o["gaps"].as_array().unwrap().len(), 1);
    let rows = o["subtotals"][0].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for (proof, (page, item)) in rows.iter().zip([("p", "a"), ("q", "c")]) {
        assert_eq!(proof["bindings"]["page"], page);
        assert_eq!(
            proof["witnesses"][0]["calculations"][0]["items"],
            json!([item])
        );
    }
}

#[test]
fn replacing_only_the_reported_input_changes_the_witness() {
    let mut s = session(
        r#"on 2026-12-30
agent A person "Editor"
reported Q2 a price 5
claim Items by A assumed because "Entries"
  a in page
  b in page
  distinct a, b
  a cost ?n if ?q reports_subject a, ?q reports_value ?n
commit "First""#,
    );
    s.watch("cost", TOTAL, Perspective::Open, Default::default(), None)
        .unwrap();
    let old = s.report("cost").unwrap();
    let event = s
        .append("reported Q1 a price 5\ncommit \"Other report\"", 1)
        .unwrap();
    let changes =
        &revision::compare(s.store(), 1, 2, &Perspective::Open, TOTAL).unwrap()["changes"];
    for field in ["findings", "gaps", "supports", "relevant"] {
        assert_eq!(changes[field], false);
    }
    assert_eq!(changes["witnesses"], true);
    assert_eq!(event["changed"], json!(["cost"]));
    let now = ask(&s, TOTAL);
    assert_eq!(s.report("cost").unwrap(), now);
    for (answer, id) in [(old, "Q2"), (now, "Q1")] {
        assert_eq!(
            answer["outcomes"][0]["subtotals"][0][0]["witnesses"][0]["reported"],
            json!([id])
        );
        assert!(answer["reported"][id].is_object());
        reproduce(s.store(), &answer).unwrap();
    }
}

#[test]
fn a_different_context_cannot_turn_a_recorded_amount_into_a_missing_one() {
    for name in ["a", "z"] {
        let s = session(&format!(
            r#"on 2026-12-30
agent A person "Editor"
context C "one"
context D "other"
claim Scope by A assumed because "Apart"
  disjoint C, D
claim Items by A assumed because "Entries"
  {name} in page
  b in page
  {name} cost 5 within C
  b cost 7 within D
  {name} denotes x
  b denotes y
  distinct x, y
  distinct {name}, b
commit "Read""#
        ));
        for q in [TOTAL.to_owned(), format!("{TOTAL} once per denotes")] {
            let answer = ask(&s, &q);
            let o = &answer["outcomes"][0];
            assert_eq!(o["findings"], json!([]));
            assert_eq!(o["gaps"][0]["kind"], "disjoint_contexts", "{}", o["gaps"]);
            assert!(o.get("subtotals").is_none());
        }
    }
}

#[test]
fn a_zero_subtotal_needs_a_real_operand_and_a_checked_reference() {
    let s = session(&PAGE.replace(
        "a cost 5",
        "a cost 0\n  a denotes x\n  b denotes y\n  distinct x, y",
    ));
    let q = format!("{TOTAL} once per denotes");
    let answer = ask(&s, &q);
    let proof = &answer["outcomes"][0]["subtotals"][0][0];
    assert_eq!(proof["sum"], "0");
    assert_eq!(
        proof["witnesses"][0]["calculations"][0]["operands"],
        json!(["0"])
    );
    for i in 1..=3 {
        assert!(
            proof["witnesses"][0]["claims"]
                .as_array()
                .unwrap()
                .contains(&json!(["Amount", i]))
        );
    }
    let s = session(&PAGE.replace("a cost 5", "a cost 0\n  a denotes x\n  b denotes x"));
    let answer = ask(&s, &q);
    let o = &answer["outcomes"][0];
    assert_eq!(o["refusal"]["kind"], "unsafe_sum");
    assert!(o["gaps"][0]["sum"].is_null());
    assert!(o.get("subtotals").is_none());
}

#[test]
fn repeated_prices_are_not_missing_and_cannot_hide_a_unit_conflict() {
    for (wide, narrow) in [("", "C"), (" within C", "D"), (" within C", "B")] {
        let text = format!(
            r#"on 2026-12-30
agent A person "Editor"
context C "Wider"
context D "Narrower" in C
context B "Another subcontext" in C
context u "Unit"
claim Entries by A assumed because "Prices"
  a in page
  b in page
  distinct a, b
  a cost 5{wide}
  a cost 5 within {narrow}
  b cost 7 within {narrow}
  a denotes x
  b denotes y
  distinct x, y
commit "Read""#
        );
        for q in [TOTAL.to_owned(), format!("{TOTAL} once per denotes")] {
            let result = ask(&session(&text), &q);
            let o = &result["outcomes"][0];
            assert_eq!(
                o["findings"][0]["values"]["n"], "12",
                "{q} {wide} {narrow} {o}"
            );
            let units = ask(&session(&text.replace("cost 7", "cost 7 [u]")), &q);
            let o = &units["outcomes"][0];
            assert!(o.get("subtotals").is_none());
            assert!(
                o["gaps"][0]["kind"] == "incompatible_units"
                    || o["refusal"]["causes"][0]["kind"] == "incompatible_units"
            );
        }
    }
}

#[test]
fn reference_order_cannot_choose_between_two_targets() {
    for id in ["a", "w"] {
        let text = format!(
            r#"on 2026-12-30
agent A person "Editor"
context C "First"
context D "Second"
claim Scope by A assumed because "Apart"
  disjoint C, D
claim Items by A assumed because "Entries"
  {id} in page
  b in page
  {id} cost 5
  {id} denotes x within C
  b denotes y within C
  b denotes z within D
  distinct x, y
commit "Read""#
        );
        let result = ask(&session(&text), &format!("{TOTAL} once per denotes"));
        let o = &result["outcomes"][0];
        assert!(o.get("subtotals").is_none(), "{o}");
        assert!(
            o["gaps"]
                .as_array()
                .unwrap()
                .iter()
                .any(|g| g["kind"] == "unresolved_reference" && g["item"] == "b")
        );
    }
}

#[test]
fn a_repeated_membership_cannot_hide_a_price() {
    for wide in ["", " within Z"] {
        let s = session(&format!(
            r#"on 2026-12-30
agent A person "Editor"
context Z "Whole"
context C "First" in Z
context D "Second" in Z
claim Scope by A assumed because "Apart"
  disjoint C, D
claim Items by A assumed because "Entries"
  a in page within C
  a in page{wide}
  b in page
  a cost 5
  b cost 7 within D
  a denotes x
  b denotes y
  distinct x, y
  distinct a, b
commit "Read""#
        ));
        for q in [TOTAL.to_owned(), format!("{TOTAL} once per denotes")] {
            let result = ask(&s, &q);
            let o = &result["outcomes"][0];
            assert_eq!(o["findings"][0]["values"]["n"], "12", "{q} {wide} {o}");
        }
    }
}

#[test]
fn withdrawing_a_price_marks_incomplete_comparisons_across_the_display_limit() {
    let prefix = PAGE.split_once("claim Amount").unwrap().0;
    for n in [31usize, 32, 33, 64] {
        let mut prices: Vec<_> = (0..n)
            .map(|i| format!("claim I{i:02} by A from t because \"Reading\"\n  a cost 5\n"))
            .collect();
        let run = |entries: &[String]| {
            let mut s = session(&format!("{prefix}{}commit \"Read\"", entries.concat()));
            s.watch("q", TOTAL, Perspective::Open, Default::default(), None)
                .unwrap();
            let before = ask(&s, TOTAL);
            let event = s
                .append(
                    "on 2026-12-30\nwithdraw I00 by A because \"Review\"\ncommit \"Withdraw\"",
                    1,
                )
                .unwrap();
            assert_eq!(event["changed"], json!(["q"]));
            let uncertain = if n > 32 { json!(["q"]) } else { json!([]) };
            assert_eq!(event["uncertain_grounds"], uncertain);
            let after = ask(&s, TOTAL);
            assert_eq!(s.report("q").unwrap(), after);
            reproduce(s.store(), &before).unwrap();
            for (answer, count) in [(&before, n), (&after, n - 1)] {
                let part = &answer["outcomes"][0]["subtotals"][0][0];
                assert_eq!(part["missing"], json!(["b"]));
                assert_eq!(part["sum"], "5");
                assert_eq!(part["grounds_truncated"], count > 32);
                for field in ["grounds", "witnesses"] {
                    assert_eq!(part[field].as_array().unwrap().len(), count.min(32));
                }
            }
            let grounds = &after["outcomes"][0]["subtotals"][0][0]["grounds"];
            assert!(
                grounds.as_array().unwrap().iter().all(|row| row
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|id| id != "I00"))
            );
            (before["outcomes"].clone(), after["outcomes"].clone())
        };
        let original = run(&prices);
        prices.reverse();
        assert_eq!(original, run(&prices));
    }
}

#[test]
fn a_rule_can_explain_a_gap_without_establishing_its_conclusion() {
    let rule = "claim Compute by A assumed because \"Add entries\"\n  page total ?n if ?n := sum ?i cost of (?i in page)\ncommit";
    let mut s = session(&PAGE.replace("commit", rule));
    let q = "find ?n where page total ?n";
    let answer = ask(&s, q);
    let o = &answer["outcomes"][0];
    assert_eq!(o["findings"], json!([]));
    let proof = &o["subtotals"][0][0];
    assert_eq!(proof["sum"], "5");
    assert_eq!(
        proof["witnesses"][0]["calculations"][0]["at"],
        json!(["Compute", 0])
    );
    assert_eq!(proof["grounds"], json!([["Amount", "Compute", "List"]]));
    assert!(proof["witnesses"][0].get("applications").is_none());
    let replacement = "on 2026-12-30\nclaim Other by A from t replaces Amount because \"Reread\"\n  a cost 5\ncommit \"New claim\"";
    s.append(replacement, 1).unwrap();
    let changes = &revision::compare(s.store(), 1, 2, &Perspective::Open, q).unwrap()["changes"];
    assert_eq!(changes["gaps"], false);
    assert_eq!(changes["supports"], true);
    assert_eq!(changes["witnesses"], true);
}
