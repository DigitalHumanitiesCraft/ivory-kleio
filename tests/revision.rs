use ivory_kleio::revision::{append, compare};
use ivory_kleio::store::Store;
use ivory_kleio::view::Perspective::{AdoptedBy, Open};
use serde_json::json;

const BUYER: &str = "find ?who where sale buyer ?who";

// Two independent readings of the synthetic mill sale in cases/events-1-mill-sale.ivory.
const SALE: &str = r#"on 2026-12-27
agent A person "Editor A"
source S1 synthetic "Sale charter"
  S1.sale "whole text" wording "an statt und in namen des spitals"
source S4 synthetic "Letter"
  S4.a "whole text" wording "mit des spitals gelt"
claim R3 by A from S1.sale because "Buying for the hospital"
  sale buyer hospital
claim R3b by A from S4.a because "Using the hospital's money"
  sale buyer hospital
adopt R3 by A because "Charter"
adopt R3b by A because "Letter"
commit "before""#;

const REJECT: &str = r#"on 2026-12-28
reject R3 by A because "Reconsider the charter"
commit "review""#;

#[test]
fn rejects_partial_stale_or_ambiguous_appends_and_keeps_history_on_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sale.db");
    let mut store = Store::create(&path).unwrap();
    assert_eq!(append(&mut store, SALE, 0).unwrap(), 1);
    let history = store.commits().to_vec();
    for invalid in [
        "",
        "# no records",
        "commit \"empty\"",
        "agent B person \"Editor B\"",
        &format!("{REJECT}\nagent B person \"Editor B\""),
        &format!("{REJECT}\nagent B person \"Editor B\"\ncommit \"second\""),
        &format!("{REJECT}\nask \"buyer\" at \"review\"\n  {BUYER}\n  -> always: nothing"),
        "agent B person \"Editor B\"\nagent A person \"duplicate\"\ncommit \"invalid\"",
    ] {
        assert!(append(&mut store, invalid, 1).is_err(), "{invalid}");
        assert_eq!(store.commits(), history);
        assert!(store.state().agent(&"B".into()).is_none());
    }
    for stale in [0, 2] {
        assert!(append(&mut store, REJECT, stale).is_err());
    }
    assert_eq!(append(&mut store, REJECT, 1).unwrap(), 2);
    let written = store.commits().to_vec();
    drop(store);
    let reopened = Store::open(&path).unwrap();
    assert_eq!(reopened.commits(), written);
    assert_eq!(&reopened.commits()[..1], history);
    assert_eq!(reopened.commits()[1].records.len(), 1);
}

#[test]
fn a_personal_rejection_removes_only_one_support_in_one_view() {
    let mut store = Store::in_memory();
    append(&mut store, SALE, 0).unwrap();
    append(&mut store, REJECT, 1).unwrap();
    append(
        &mut store,
        "agent B person \"Editor B\"\ncommit \"later\"",
        2,
    )
    .unwrap();
    let editor = AdoptedBy("A".into());
    let diff = compare(&store, 1, 2, &editor, BUYER).unwrap();
    assert_eq!(
        diff["changes"],
        json!({
            "findings": false, "supports": true, "conflicts": false, "refusal": false,
            "gaps": false, "alternatives": false, "choice_records": false, "conditional_supports": false, "relevant": true,
            "witnesses":true
        })
    );
    let before = &diff["before"]["outcomes"][0]["findings"][0];
    assert_eq!(before["text"], "?who = hospital");
    assert_eq!(before["grounds"], json!([["R3"], ["R3b"]]));
    assert_eq!(before["grounds_truncated"], false);
    assert_eq!(
        diff["after"]["outcomes"][0]["findings"][0]["grounds"],
        json!([["R3b"]])
    );
    let reverse = compare(&store, 2, 1, &editor, BUYER).unwrap();
    assert_eq!(reverse["before"], diff["after"]);
    assert_eq!(reverse["after"], diff["before"]);
    for (before, after) in [(1, 1), (1, 3)] {
        let open = compare(&store, before, after, &Open, BUYER).unwrap();
        assert!(
            open["changes"]
                .as_object()
                .unwrap()
                .values()
                .all(|v| v == false)
        );
    }
}

#[test]
fn a_refusal_is_distinct_from_silence_and_a_request_error() {
    let mut store = Store::in_memory();
    append(&mut store, SALE, 0).unwrap();
    assert!(compare(&store, 2, 1, &Open, BUYER).is_err());
    assert!(compare(&store, 0, 2, &Open, BUYER).is_err());
    assert!(compare(&store, 0, 1, &Open, "find ?who").is_err());
    let diff = compare(&store, 0, 1, &AdoptedBy("A".into()), BUYER).unwrap();
    assert_eq!(diff["before"]["refusal"]["text"], "no record mentions A");
    assert_eq!(diff["changes"]["refusal"], true);
    assert!(diff["changes"]["findings"].is_null());
    assert!(diff["after"]["refusal"].is_null());
}

#[test]
fn matching_prefixes_do_not_prove_all_grounds_unchanged() {
    let mut store = Store::in_memory();
    let claims = (0..34)
        .map(|id| format!("claim S{id:02} by A from t because \"Reading\"\n  a p b\n"))
        .collect::<String>();
    let script = format!(
        "on 2026-12-30\nagent A person \"Test\"\nsource S synthetic \"Page\"\n  t \"row\" wording \"a\"\n{claims}commit \"Readings\""
    );
    append(&mut store, &script, 0).unwrap();
    append(
        &mut store,
        "on 2026-12-30\nwithdraw S33 by A because \"Test\"\ncommit \"Change\"",
        1,
    )
    .unwrap();
    let diff = compare(&store, 1, 2, &Open, "whether a p b").unwrap();
    assert_eq!(diff["changes"]["findings"], false);
    assert_eq!(diff["changes"]["relevant"], true);
    assert!(diff["changes"]["supports"].is_null());
}

#[test]
fn alternatives_count_even_when_the_summary_says_always() {
    let mut store = Store::in_memory();
    append(&mut store, SALE, 0).unwrap();
    append(
        &mut store,
        r#"choice C by A one of R3, R3b because "Use a single witness"
commit "choice""#,
        1,
    )
    .unwrap();
    let diff = compare(&store, 1, 2, &Open, BUYER).unwrap();
    assert_eq!(diff["changes"]["findings"], false);
    assert_eq!(diff["changes"]["supports"], false);
    assert_eq!(diff["changes"]["conditional_supports"], true);
    assert_eq!(diff["changes"]["alternatives"], true);
    assert_eq!(
        diff["after"]["outcomes"][0]["combinations"],
        json!([[{"member":"R3"}], [{"member":"R3b"}]])
    );
    append(
        &mut store,
        r#"agent B person "Editor B"
release C by A because "Reconsider"
choice D by B one of R3, R3b because "Independent assessment"
commit "reassessment""#,
        2,
    )
    .unwrap();
    let updated = compare(&store, 2, 3, &Open, BUYER).unwrap();
    assert_eq!(updated["changes"]["alternatives"], false);
    assert_eq!(updated["changes"]["choice_records"], true);
}

#[test]
fn contradictory_interpretations_and_missing_dates_have_distinct_effects() {
    let mut store = Store::in_memory();
    append(&mut store, SALE, 0).unwrap();
    append(
        &mut store,
        r#"on 2026-12-28
context court "Style of the court"
claim Date by A assumed because "Court date"
  sale date 1412 @court
claim R4 by A assumed because "Bought on his own behalf"
  not sale buyer hospital
commit "challenge""#,
        1,
    )
    .unwrap();
    let diff = compare(&store, 1, 2, &Open, BUYER).unwrap();
    assert_eq!(diff["changes"]["findings"], true);
    assert_eq!(diff["changes"]["conflicts"], true);
    assert_eq!(diff["after"]["outcomes"], json!([]));
    append(
        &mut store,
        r#"on 2026-12-29
claim Style by A assumed because "Years begin on 1 January"
  court calendar "julian"
  court year_begins "01-01"
commit "calendar""#,
        2,
    )
    .unwrap();
    let dates = compare(&store, 2, 3, &Open, "find ?day where sale date ?day").unwrap();
    assert_eq!(dates["changes"]["gaps"], true);
    assert_eq!(dates["changes"]["conflicts"], false);
    assert_eq!(
        dates["before"]["outcomes"][0]["gaps"][0]["kind"],
        "style_of_dating"
    );
    assert_eq!(dates["after"]["outcomes"][0]["gaps"], json!([]));
}
