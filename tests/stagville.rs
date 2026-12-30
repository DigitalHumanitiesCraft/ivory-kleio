//! CASE-STAG-001, page 75. These checks assume the proposed readings.
//! The separate Fraction calculation in research-artefacts/cases checks
//! the arithmetic against the ledger notation in the case contract.
use std::collections::{BTreeMap, BTreeSet};

use ivory_kleio::evidence::reproduce;
use ivory_kleio::script;
use ivory_kleio::session::Session;
use ivory_kleio::store::{Commit, Store};
use ivory_kleio::view::Perspective;
use serde_json::{Value, json};

const PAGE: &str = include_str!("../cases/basic-money.ivory");
const LINES: [&str; 4] = ["haxall", "inglis", "dunlop", "caldwell"];
const QUESTIONS: &[(&str, &str)] = &[
    (
        "columns",
        "find ?p, ?d where ?p := sum ?x amount of (?x part_of columns_of_page), ?d := sum ?y dollars of (?y part_of columns_of_page)",
    ),
    (
        "descriptions",
        "find ?d where ?d := sum ?x dollars of (?x part_of descriptions)",
    ),
    (
        "raw",
        "find ?n where ?n := sum ?x amount of (?x part_of ?column)",
    ),
    (
        "converted",
        "find ?d where ?d := sum ?x dollars of (?x dollars ?any [dollar], ?x part_of ?column)",
    ),
    (
        "purchases",
        "find ?n where ?n := count ?purchase of (?entry records ?purchase)",
    ),
    (
        "balance",
        "find ?d, ?e where settlement dollars ?d, settlement equivalent ?e",
    ),
    (
        "pairings",
        "find ?entry, ?purchase where ?entry records ?purchase",
    ),
    ("recorded", "find ?p where settlement amount ?p [columns]"),
    ("tobacco", "find ?d where tobacco_described dollars ?d"),
    ("alternatives", "find ?d where tobacco_columns dollars ?d"),
    (
        "first",
        "find ?written, ?computed, ?difference where haxall_described written ?written, haxall_described dollars ?computed, ?difference := ?computed - ?written",
    ),
];

type Reports = BTreeMap<&'static str, Value>;

fn reports(s: &Session) -> Reports {
    QUESTIONS
        .iter()
        .map(|&(name, _)| {
            let report = s.report(name).unwrap();
            reproduce(s.store(), &report).unwrap();
            assert!(report.get("refusal").is_none());
            assert_eq!(report["contradictions"], json!([]));
            assert_eq!(
                report["outcomes"].as_array().unwrap().len(),
                if name == "alternatives" { 2 } else { 1 }
            );
            (name, report)
        })
        .collect()
}

fn finding(outcome: &Value, values: Value, grounds: &[&str]) {
    assert_eq!(outcome["gaps"], json!([]));
    let found = &outcome["findings"];
    assert_eq!(found.as_array().unwrap().len(), 1);
    assert_eq!(found[0]["values"], values);
    assert_eq!(found[0]["grounds"], json!([grounds]));
    assert_eq!(found[0]["holds"], "certain");
    assert_eq!(found[0]["denied"], false);
}

fn check(reports: &Reports, changed_rate: bool, withdrawn: bool) {
    let outcome = |name: &str| &reports[name]["outcomes"][0];
    let rate = if changed_rate { "VcyRate8" } else { "VcyRate" };
    finding(
        outcome("columns"),
        json!({"p":"77091 [columns]","d":"642.425 [dollar]"}),
        &["ColumnsRate", "Conversion", "Entries", "InColumns"],
    );
    let total = outcome("descriptions");
    if withdrawn {
        assert_eq!(total["findings"], json!([]));
        let gaps = total["gaps"].as_array().unwrap();
        assert_eq!(gaps.len(), 1);
        assert_eq!(gaps[0]["kind"], "incomplete");
        assert_eq!(gaps[0]["sum"], "3613/16 [dollar]");
        assert_eq!(
            gaps[0]["missing"],
            json!(["caldwell_described", "dunlop_described", "inglis_described"])
        );
    } else {
        // S1 to S4 total 92509 halfpence at 72 or 96 pence per dollar.
        let d = if changed_rate {
            "92509/192 [dollar]"
        } else {
            "92509/144 [dollar]"
        };
        finding(
            total,
            json!({"d":d}),
            &["Conversion", "Described", "Ditto", "Entries", rate],
        );
    }
    // Ordinary sums report gaps. See reference_sums.rs for the purchase check.
    for name in ["raw", "converted"] {
        assert_eq!(outcome(name)["findings"], json!([]));
        let gaps = outcome(name)["gaps"].as_array().unwrap();
        let raw = name == "raw";
        let described = if !raw && withdrawn {
            &LINES[..1]
        } else {
            &LINES[..]
        };
        assert_eq!(
            gaps.len(),
            LINES.len() * described.len() + usize::from(raw) + usize::from(raw && withdrawn)
        );
        for column in LINES {
            for entry in described {
                let a = format!("{column}_columns");
                let b = format!("{entry}_described");
                assert!(gaps.iter().any(|g| g["kind"] == "possibly_same"
                    && (g["items"] == json!([a, b]) || g["items"] == json!([b, a]))));
            }
        }
        if raw {
            assert!(
                gaps.iter().any(|g| g["kind"] == "incompatible_units"
                    && g["units"] == json!(["columns", "vcy"]))
            );
            if withdrawn {
                assert!(
                    gaps.iter().any(|g| g["kind"] == "incomplete"
                        && g["missing"] == total["gaps"][0]["missing"])
                );
            }
        }
    }
    let pairs = outcome("pairings")["findings"].as_array().unwrap();
    assert_eq!(pairs.len(), 8);
    for (i, line) in LINES.iter().enumerate() {
        for representation in ["described", "columns"] {
            let values = json!({"entry":format!("{line}_{representation}"), "purchase":format!("purchase{}",i+1)});
            assert!(
                pairs
                    .iter()
                    .any(|f| f["values"] == values && f["grounds"] == json!([["Pairings"]]))
            );
        }
    }
    finding(
        outcome("purchases"),
        json!({"n":"4"}),
        &["Pairings", "Purchases"],
    );
    let balance = if changed_rate {
        json!({"d":"3851/32 [dollar]","e":"14441.25 [columns]"})
    } else {
        json!({"d":"3851/24 [dollar]","e":"19255 [columns]"})
    };
    finding(
        outcome("balance"),
        balance,
        &["Balance", "ColumnsRate", "Conversion", "Equivalent", rate],
    );
    assert_eq!(outcome("recorded")["findings"], json!([]));
    assert_eq!(outcome("recorded")["gaps"], json!([]));
    let tobacco = if changed_rate {
        "7153/24 [dollar]"
    } else {
        "7153/18 [dollar]"
    };
    finding(
        outcome("tobacco"),
        json!({"d":tobacco}),
        &["Conversion", "TobaccoDescription", rate],
    );
    for (reading, value) in [
        ("AsSlip", "397.4 [dollar]"),
        ("AsWritten", "396.4 [dollar]"),
    ] {
        let branch = reports["alternatives"]["outcomes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["findings"][0]["grounds"][0][0] == reading)
            .unwrap();
        finding(
            branch,
            json!({"d":value}),
            &[reading, "ColumnsRate", "Conversion"],
        );
    }
    // The written price has cent precision. Compare both values without
    // treating a rounded transcription as exact equality with the conversion.
    let computed = if changed_rate {
        "10839/64 [dollar]"
    } else {
        "3613/16 [dollar]"
    };
    let difference = if changed_rate {
        "-90321/1600 [dollar]"
    } else {
        "1/400 [dollar]"
    };
    finding(
        outcome("first"),
        json!({"written":"225.81 [dollar]","computed":computed,"difference":difference}),
        &["Conversion", "Described", "Price", rate],
    );
}

#[test]
fn separate_revisions_preserve_the_original_evidence() {
    let (page, _) = PAGE.split_once("commit \"readings\"").unwrap();
    assert!(page.lines().any(
        |line| line.trim_start().starts_with("t_mark ") && line.contains("wording \"$225.81 ")
    ));
    // Expose the figure already in t_mark as a separate reading in this test.
    let initial = format!(
        "{page}claim Price by Author from t_mark because \"Dollar figure in S1\"\n  haxall_described written 225.81 [dollar]\ncommit \"readings\""
    );
    let commits = script::parse(PAGE).unwrap().commits;
    assert_eq!(
        commits
            .iter()
            .map(|(note, _)| note.as_str())
            .collect::<Vec<_>>(),
        ["readings", "another rate", "double mark open"]
    );
    for (note, records) in commits.into_iter().skip(1) {
        let changed_rate = match note.as_str() {
            "another rate" => true,
            "double mark open" => false,
            _ => panic!("unexpected revision {note}"),
        };
        let mut s = Session::new(Store::in_memory());
        s.append(&initial, 0).unwrap();
        for &(name, q) in QUESTIONS {
            s.watch(name, q, Perspective::Open, BTreeSet::new(), None)
                .unwrap();
        }
        let before = reports(&s);
        check(&before, false, false);
        let edit = script::write(&[Commit {
            revision: 2,
            note,
            records,
        }]);
        let event = s.append(&edit, 1).unwrap();
        let after = reports(&s);
        check(&after, changed_rate, !changed_rate);
        let expected = if changed_rate {
            // Conversion still leaves possible overlap. The relevant rate
            // changes even though this query has no numerical result.
            let query = QUESTIONS
                .iter()
                .find(|(name, _)| *name == "converted")
                .unwrap()
                .1;
            let diff =
                ivory_kleio::revision::compare(s.store(), 1, 2, &Perspective::Open, query).unwrap();
            assert_eq!(diff["changes"]["gaps"], false);
            assert_eq!(diff["changes"]["relevant"], true);
            assert_eq!(diff["changes"]["findings"], false);
            for (record, rate) in [(&before, "VcyRate"), (&after, "VcyRate8")] {
                assert_eq!(
                    record["converted"]["relevant"],
                    json!([
                        "ColumnsRate",
                        "Conversion",
                        "Described",
                        "Ditto",
                        "Entries",
                        "InColumns",
                        rate
                    ])
                );
            }
            json!(["balance", "converted", "descriptions", "first", "tobacco"])
        } else {
            for name in ["converted", "raw"] {
                assert_ne!(before[name]["outcomes"], after[name]["outcomes"]);
            }
            json!(["converted", "descriptions", "raw"])
        };
        assert_eq!(event["changed"], expected);
        for (&name, original) in &before {
            reproduce(s.store(), original).unwrap();
            if !expected.as_array().unwrap().iter().any(|q| q == name) {
                assert_eq!(original["outcomes"], after[name]["outcomes"], "{name}");
            }
        }
    }
}
