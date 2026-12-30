//! The entries, their amounts and their proposed referents are three separate inputs.
use std::collections::BTreeSet;

use ivory_kleio::{evidence, revision, session::Session, store::Store, view::Perspective};
use serde_json::{Value, json};

const RAW: &str = "find ?n where ?n := sum ?x amount of (?x part_of ?column) once per records";
const CONVERTED: &str =
    "find ?n where ?n := sum ?x dollars of (?x part_of ?column) once per records";
const TOTAL: &str = "find ?n where ?n := sum ?i cost of (?i in page) once per denotes";

fn report(s: &Session, question: &str, excluded: &[&str]) -> Value {
    let without = excluded.iter().map(|name| (*name).into()).collect();
    let run = |whole| {
        evidence::query(
            s.store(),
            s.store().revision(),
            &Perspective::Open,
            &without,
            question,
            whole,
            Some(&"Author".into()),
        )
        .unwrap()
    };
    let a = run(false);
    assert!(a.get("refusal").is_none(), "{:?}", a["refusal"]);
    let b = run(true);
    for key in ["outcomes", "contradictions", "relevant"] {
        assert_eq!(a[key], b[key], "{key}");
    }
    evidence::reproduce(s.store(), &a).unwrap();
    a
}

fn page() -> Session {
    let mut s = Session::new(Store::in_memory());
    let first = include_str!("../cases/basic-money.ivory")
        .split_once("commit \"readings\"")
        .unwrap()
        .0;
    s.append(&format!("{first}commit \"readings\""), 0).unwrap();
    s
}

#[test]
fn the_four_pairs_are_proved_individually_before_and_after_conversion() {
    let s = page();
    for q in [RAW, CONVERTED] {
        let mut a = report(&s, q, &[]);
        let mut wrong_version = a.clone();
        wrong_version["version"] = json!(1);
        assert!(evidence::reproduce(s.store(), &wrong_version).is_err());
        assert_eq!(a["once_per"], "records");
        assert_eq!(a["outcomes"].as_array().unwrap().len(), 1);
        let o = &a["outcomes"][0];
        assert_eq!(o["findings"], json!([]));
        assert_eq!(o["refusal"]["kind"], "unsafe_sum");
        assert!(a["text"].as_str().unwrap().contains("sum refused"));
        let causes = o["refusal"]["causes"].as_array().unwrap();
        assert_eq!(causes.len(), if q == RAW { 5 } else { 4 });
        for (i, name) in ["haxall", "inglis", "dunlop", "caldwell"]
            .iter()
            .enumerate()
        {
            let cause = causes
                .iter()
                .find(|c| c["target"] == format!("purchase{}", i + 1))
                .unwrap();
            assert_eq!(cause["kind"], "repeated_target");
            assert_eq!(
                cause["items"],
                json!([format!("{name}_columns"), format!("{name}_described")])
            );
            assert_eq!(
                cause["grounds"],
                json!([["Described", "InColumns", "Pairings"]])
            );
            assert_eq!(
                cause["witnesses"][0]["claims"],
                json!([
                    ["Described", 4 + i],
                    ["InColumns", 4 + i],
                    ["Pairings", 2 * i],
                    ["Pairings", 2 * i + 1]
                ])
            );
        }
        if q == RAW {
            let unit = causes
                .iter()
                .find(|c| c["kind"] == "incompatible_units")
                .unwrap();
            assert_eq!(unit["units"], json!(["columns", "vcy"]));
            let operands = unit["operands"].as_object().unwrap();
            assert_eq!(operands.len(), 8);
            for name in ["haxall", "inglis", "dunlop", "caldwell"] {
                assert_eq!(operands[&format!("{name}_columns")], "columns");
                assert_eq!(operands[&format!("{name}_described")], "vcy");
            }
            assert!(
                unit["witnesses"][0]["claims"]
                    .as_array()
                    .unwrap()
                    .contains(&json!(["Ditto", 0]))
            );
        }
        a["outcomes"][0]["refusal"]["causes"][0]["grounds"] = json!([]);
        assert!(evidence::reproduce(s.store(), &a).is_err());
    }
}

#[test]
fn missing_links_and_missing_rates_never_filter_the_operands() {
    let s = page();
    let unpaired = report(&s, CONVERTED, &["Pairings"]);
    let o = &unpaired["outcomes"][0];
    assert!(o.get("refusal").is_none());
    assert_eq!(o["findings"], json!([]));
    assert_eq!(
        o["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|g| g["kind"] == "unresolved_reference")
            .count(),
        8
    );
    let no_rate = report(&s, CONVERTED, &["Ditto"]);
    let o = &no_rate["outcomes"][0];
    assert_eq!(o["refusal"]["causes"].as_array().unwrap().len(), 4);
    assert!(o["gaps"].as_array().unwrap().iter().any(|g| g["missing"]
        == json!(["caldwell_described", "dunlop_described", "inglis_described"])
        && g["sum"].is_null()));
    let uncertain = report(&s, CONVERTED, &["Purchases"]);
    let o = &uncertain["outcomes"][0];
    assert_eq!(o["refusal"]["causes"].as_array().unwrap().len(), 4);
    assert!(
        o["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["kind"] == "possibly_same")
    );
}

fn sample(extra: &str) -> Session {
    let mut s = Session::new(Store::in_memory());
    let script = format!(
        r#"on 2026-12-30
agent Author person "editor"
claim Items by Author assumed because "positions"
  a in page
  b in page
  a cost 5
  b cost 5
claim First by Author assumed because "reference"
  a denotes x
{extra}
commit "readings""#
    );
    s.append(&script, 0).unwrap();
    s
}

#[test]
fn variable_names_do_not_change_membership_or_references() {
    let s = sample(
        "claim Flags by Author assumed because \"membership\"\n  a flag absent destroyed\n  b flag yes\n  b denotes x",
    );
    for var in ["?total", "?n"] {
        let query =
            format!("find {var} where {var} := sum ?i cost of (?i flag ?n) once per denotes");
        let a = report(&s, &query, &[]);
        assert_eq!(
            a["outcomes"][0]["findings"][0]["values"][&var[1..]],
            "5",
            "{var}"
        );
    }
    let s = sample("claim Link by Author assumed because \"same\"\n  b denotes x");
    for var in ["?n", "?i", "?value", "?target"] {
        let a = report(&s, &TOTAL.replace("?n", var), &[]);
        assert_eq!(a["outcomes"][0]["refusal"]["kind"], "unsafe_sum", "{var}");
    }
    let s = sample(
        "claim Link by Author assumed because \"separate\"\n  a cost absent destroyed\n  b denotes y\n  distinct x, y",
    );
    for var in ["?n", "?value"] {
        let a = report(&s, &TOTAL.replace("?n", var), &[]);
        assert_eq!(
            a["outcomes"][0]["findings"][0]["values"][&var[1..]],
            "10",
            "{var}"
        );
    }
}

fn custom(body: &str) -> Session {
    let mut s = Session::new(Store::in_memory());
    s.append(
        &format!("on 2026-12-30\nagent Author person \"editor\"\n{body}\ncommit \"readings\""),
        0,
    )
    .unwrap();
    s
}

const SCOPES: &str = "context C \"one\"\ncontext D \"other\"\nclaim Scope by Author assumed because \"apart\"\n  disjoint C, D\nclaim Items by Author assumed because \"entries\"";

#[test]
fn disjoint_amounts_cannot_be_added() {
    let s = custom(&format!(
        "{SCOPES}\n  a in page\n  b in page\n  a cost 5 within C\n  b cost 5 within D\n  a denotes x\n  b denotes y\n  distinct x, y"
    ));
    assert_eq!(report(&s, TOTAL, &[])["outcomes"][0]["findings"], json!([]));
    assert_eq!(
        report(&s, TOTAL, &["Scope"])["outcomes"][0]["findings"][0]["values"]["n"],
        "10"
    );
}

#[test]
fn redundant_scoped_evidence_does_not_restrict_a_general_reading() {
    for item in ["a", "z"] {
        for extra in ["denotes x", "in page", "cost 5"] {
            let s = custom(&format!(
                "{SCOPES}\n  {item} in page\n  b in page\n  {item} cost 5\n  b cost 5\n  {item} denotes x\n  {item} {extra} within D\n  b denotes y within C\n  distinct x, y"
            ));
            let a = report(&s, TOTAL, &[]);
            let finding = &a["outcomes"][0]["findings"][0];
            assert_eq!(finding["values"]["n"], "10", "{item} {extra}");
            assert_eq!(finding["within"], json!(["C"]));
        }
    }
}

#[test]
fn a_link_excluded_by_context_cannot_justify_a_total() {
    let s = custom(
        r#"context C "one"
context D "other"
claim Scope by Author assumed because "separate"
  disjoint C, D
claim Items by Author assumed because "entry"
  a in page within C
  a cost 5
claim Link by Author assumed because "elsewhere"
  a denotes x within D"#,
    );
    let a = report(&s, TOTAL, &[]);
    let o = &a["outcomes"][0];
    assert_eq!(o["findings"], json!([]));
    assert_eq!(o["gaps"][0]["kind"], "unresolved_reference");
    assert_eq!(
        report(&s, TOTAL, &["Scope"])["outcomes"][0]["findings"][0]["values"]["n"],
        "5"
    );
}

#[test]
fn certain_membership_supersedes_a_possible_match() {
    let s = sample(
        "claim Rank by Author assumed because \"conditions\"\n  a rank 0..2\n  a rank 3\n  b rank 3\n  b denotes x",
    );
    let a = report(&s, &TOTAL.replace("?i in page", "?i rank ?r, ?r > 1"), &[]);
    let o = &a["outcomes"][0];
    assert_eq!(o["refusal"]["kind"], "unsafe_sum");
    assert_eq!(o["gaps"], json!([]));
}

#[test]
fn possible_membership_does_not_prove_a_unit_conflict() {
    let s = custom(
        r#"context u "first"
context v "second"
claim Reading by Author assumed because "amounts"
  a rank 0..2
  b rank 3
  a cost 2 [u]
  b cost 3 [v]
  a denotes x
  b denotes x"#,
    );
    let a = report(&s, &TOTAL.replace("?i in page", "?i rank ?r, ?r > 1"), &[]);
    let o = &a["outcomes"][0];
    assert!(o.get("refusal").is_none());
    assert_eq!(o["findings"], json!([]));
    assert_eq!(o["gaps"][0]["kind"], "possibly_included");
}

#[test]
fn zero_and_unknown_target_property_are_distinct() {
    let s = custom(
        "claim Entry by Author assumed because \"priced\"\n  a in page\n  a cost 0\n  a denotes x",
    );
    assert_eq!(
        report(&s, TOTAL, &[])["outcomes"][0]["findings"][0]["values"]["n"],
        "0"
    );
    for (q, kind) in [
        (TOTAL.replace("denotes", "mistyped"), "unknown_name"),
        (
            "whether a in page once per denotes".into(),
            "invalid_counting_unit",
        ),
    ] {
        let a = evidence::query(
            s.store(),
            1,
            &Perspective::Open,
            &BTreeSet::new(),
            &q,
            false,
            None,
        )
        .unwrap();
        assert_eq!(a["refusal"]["kind"], kind);
    }
}

#[test]
fn expected_grounds_for_a_refusal_are_checked() {
    let input = include_str!("../cases/basic-money.ivory").trim_end();
    for (grounds, valid) in [
        ("Described InColumns Pairings", true),
        ("Conversion", false),
    ] {
        let cases = ivory_kleio::script::parse(&format!("{input} because {grounds}"))
            .unwrap()
            .check()
            .unwrap();
        assert_eq!(cases.last().unwrap().differences.is_empty(), valid);
    }
}

#[test]
fn a_repeated_target_survives_the_display_limit_and_reordering() {
    for n in [31, 32, 33] {
        let mut links = (0..n)
            .map(|i| {
                format!("claim Link{i:02} by Author assumed because \"target\"\n  b denotes x\n")
            })
            .collect::<Vec<_>>();
        for _ in 0..2 {
            let s = sample(&links.concat());
            let a = report(&s, TOTAL, &[]);
            let cause = &a["outcomes"][0]["refusal"]["causes"][0];
            assert_eq!(cause["kind"], "repeated_target");
            assert_eq!(cause["grounds"].as_array().unwrap().len(), n.min(32));
            assert_eq!(cause["grounds_truncated"], n > 32);
            links.reverse();
        }
    }
}

#[test]
fn shortened_refusal_evidence_is_never_certified_unchanged() {
    let links = (0..33)
        .map(|i| format!("claim Link{i:02} by Author assumed because \"target\"\n  b denotes x\n"))
        .collect::<String>();
    let mut s = sample(&links);
    s.watch("q", TOTAL, Perspective::Open, BTreeSet::new(), None)
        .unwrap();
    assert_eq!(
        s.report("q").unwrap()["outcomes"][0]["refusal"]["causes"][0]["grounds_truncated"],
        true
    );
    let event=s.append("on 2026-12-30\nclaim Z by Author assumed because \"another reading\"\n  b denotes x\ncommit \"extra\"",1).unwrap();
    assert_eq!(event["uncertain_grounds"], json!(["q"]));
    let diff = revision::compare(s.store(), 1, 2, &Perspective::Open, TOTAL).unwrap();
    assert_eq!(diff["changes"]["supports"], Value::Null);
}

#[test]
fn a_new_proof_for_the_same_refusal_changes_its_evidence() {
    let mut s = sample("claim Same by Author assumed because \"same\"\n  b denotes x");
    s.append("on 2026-12-30\nclaim Later by Author assumed replaces Same because \"again\"\n  b denotes x\ncommit \"replace\"",1).unwrap();
    let diff = revision::compare(s.store(), 1, 2, &Perspective::Open, TOTAL).unwrap();
    assert_eq!(diff["changes"]["refusal"], false);
    assert_eq!(diff["changes"]["supports"], true);
    assert_eq!(diff["changes"]["witnesses"], true);
}

#[test]
fn refusal_belongs_to_a_reading_and_revises_with_its_grounds() {
    let mut s = sample(
        r#"claim Same by Author assumed because "same purchase"
  b denotes x
claim Other by Author assumed because "separate"
  b denotes y
  distinct x, y
choice C by Author one of Same, Other because "compare""#,
    );
    let a = report(&s, TOTAL, &[]);
    let outcomes = a["outcomes"].as_array().unwrap();
    assert_eq!(outcomes.len(), 2);
    let ok = outcomes.iter().find(|o| o["refusal"].is_null()).unwrap();
    assert_eq!(ok["findings"][0]["values"]["n"], "10");
    assert_eq!(
        ok["findings"][0]["grounds"],
        json!([["First", "Items", "Other"]])
    );
    assert_eq!(ok["under"], json!([[{"member":"Other"}]]));
    let refused = outcomes
        .iter()
        .find(|o| o["refusal"]["kind"] == "unsafe_sum")
        .unwrap();
    assert_eq!(refused["under"], json!([[{"member":"Same"}]]));
    s.watch(
        "sum",
        TOTAL,
        Perspective::Open,
        BTreeSet::new(),
        Some("Author".into()),
    )
    .unwrap();
    let event = s
        .append(
            "on 2026-12-30\nwithdraw Same by Author because \"discarded\"\ncommit \"revision\"",
            1,
        )
        .unwrap();
    assert_eq!(event["changed"], json!(["sum"]));
    let current = report(&s, TOTAL, &[]);
    assert_eq!(s.report("sum").unwrap(), current);
    assert_eq!(current["outcomes"][0]["findings"][0]["values"]["n"], "10");
    let diff = revision::compare(s.store(), 1, 2, &Perspective::Open, TOTAL).unwrap();
    assert_eq!(diff["changes"]["refusal"], true);
    evidence::reproduce(s.store(), &a).unwrap();
}

#[test]
fn uncertain_and_multiple_targets_are_gaps_and_aliases_count_once() {
    for targets in ["b denotes y", "b denotes y\n  b denotes x"] {
        let s = sample(&format!(
            "claim Link by Author assumed because \"review\"\n  {targets}"
        ));
        let a = report(&s, TOTAL, &[]);
        let o = &a["outcomes"][0];
        assert!(o.get("refusal").is_none());
        assert_eq!(o["findings"], json!([]));
        assert!(!o["gaps"].as_array().unwrap().is_empty());
    }
    let s = sample("claim Link by Author assumed because \"same target\"\n  b denotes y\n  x is y");
    let a = report(&s, TOTAL, &[]);
    assert_eq!(
        a["outcomes"][0]["refusal"]["causes"][0]["kind"],
        "repeated_target"
    );
    let s = sample("claim Alias by Author assumed because \"same entry\"\n  a is b");
    let a = report(&s, TOTAL, &[]);
    assert_eq!(a["outcomes"][0]["findings"][0]["values"]["n"], "5");
}
