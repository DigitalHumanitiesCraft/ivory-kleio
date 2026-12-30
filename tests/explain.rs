//! Follow a saved answer through the command line after reopening the database.

use std::{fs, path::Path, process::Command};

use serde_json::{Value, json};
use tempfile::tempdir;

const RECORDS: &str = r#"on 2026-12-30
agent M machine "Reader"
agent A person "Editor"
agent H person "Reviewer"
context wider "Region"
context local "District" in wider
source S synthetic "Register"
  t "line 2" wording "1167"
  u "margin" wording "unused passage"
claim Read by M from t because "Extract"
  entry original 1167
  entry other 3
claim First by M given Read because "Index as written"
  entry year ?n if entry original ?n
claim Second by A from t because "Independent"
  entry year 1167
choice Index by A one of First, Second because "Compare"
adopt Read by H because "Check extraction"
adopt Read by H because "Check again"
claim Other by M from u because "Other line"
  item year 1177
claim C by A assumed because "Full list"
  complete a p ?x
claim F by M from t because "Range"
  a p 1..3
reported Q a p b
reported Speech b says Q within local
claim Hear by A from t because "Quotation"
  item quotes Speech
claim Quoted by A from t because "Second quotation"
  item quotes Speech
choice Quote by A one of Hear, Quoted because "Readings"
release Quote by A because "Allow both readings"
claim List by M from t because "Items"
  a in page
  b in page
  distinct a, b
  a cost 5
claim D by A assumed because "Dispute"
  not entry original 1167
commit "first"
withdraw D by A because "Corrected"
commit "second""#;

fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_ivory"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn setup(dir: &Path) -> (String, String) {
    let input = dir.join("records");
    let db = dir.join("db").to_str().unwrap().to_string();
    fs::write(&input, RECORDS).unwrap();
    run(&["load", input.to_str().unwrap(), &db]);
    (db, dir.join("answer.json").to_str().unwrap().to_string())
}

#[test]
fn match_preserves_separate_proofs_and_checks_the_entire_report() {
    let dir = tempdir().unwrap();
    let (db, path) = setup(dir.path());
    let saved = run(&[
        "ask",
        &db,
        "find ?i, ?y where ?i year ?y",
        "--by",
        "A",
        "--json",
    ]);
    fs::write(&path, &saved).unwrap();
    let mut report: Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(
        report["outcomes"][0]["combinations"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let args = [
        "explain", &db, &path, "--match", "i", "entry", "--match", "y", "1167",
    ];
    let result = run(&args);
    let (first, second) = result.split_once("Outcome 0, combination 1").unwrap();
    assert_eq!(first.matches("    Grounds ").count(), 1);
    assert_eq!(second.matches("    Grounds ").count(), 1);
    assert!(!first.contains("Claim [\"Second\""));
    assert!(!second.contains("Claim [\"First\""));
    assert!(
        first.contains("Grounds [\"First\",\"Read\"]") && !first.contains("Independent"),
        "{first}"
    );
    assert!(first.contains("Claim [\"Read\",0] entry original 1167"));
    assert!(first.contains("Claim [\"First\",0] entry year ?n if entry original ?n"));
    assert!(first.contains("\"bindings\":{\"n\":\"1167\"}"));
    assert!(
        second.contains("Grounds [\"Second\"]")
            && second.contains("Claim [\"Second\",0] entry year 1167")
    );
    for expected in [
        "Revision 2",
        "Requested by \"A\"",
        "\"person\"",
        "\"machine\"",
        "\"line 2\"",
        "\"Register\"",
        "\"Extract\"",
        "\"Independent\"",
        "\"Compare\"",
        "\"Reviewer\"",
        "\"Check extraction\"",
        "\"Check again\"",
        "\"position\":",
        "\"revision\":1",
    ] {
        assert!(result.contains(expected), "{expected} missing in {result}");
    }
    assert_eq!(result.matches("Trace \"t\"").count(), 1);
    for unused in ["unused passage", "entry other 3", "Other line", "1177"] {
        assert!(!result.contains(unused), "{result}");
    }
    let reject = |args: &[&str]| {
        let error = Command::new(env!("CARGO_BIN_EXE_ivory"))
            .args(args)
            .output()
            .unwrap();
        assert_eq!(error.status.code(), Some(2));
        assert!(error.stdout.is_empty());
        String::from_utf8(error.stderr).unwrap()
    };
    assert!(
        reject(&["explain", &db, &path, "--match", "i", "missing"]).contains("no matching finding")
    );
    reject(&[
        "explain", &db, &path, "--match", "i", "entry", "--match", "i", "entry",
    ]);
    report["traces"]["u"]["content"] = json!("untrusted change");
    fs::write(&path, report.to_string()).unwrap();
    let error = reject(&args);
    assert!(error.contains("/traces/u/content") && !error.contains("untrusted change"));

    // The correction removes First from the combinations but is still
    // needed to explain why Second is the only remaining reading.
    let edit = dir.path().join("withdraw");
    fs::write(
        &edit,
        "on 2026-12-30\nwithdraw First by H because \"Revisit index\"\ncommit \"check\"\n",
    )
    .unwrap();
    run(&["append", &db, edit.to_str().unwrap(), "--at", "2"]);
    fs::write(&path, &saved).unwrap();
    assert_eq!(run(&args), result);
    fs::write(
        &path,
        run(&["ask", &db, "find ?i, ?y where ?i year ?y", "--json"]),
    )
    .unwrap();
    let later = run(&args);
    assert!(
        later.contains("Revisit index")
            && later.contains("Reviewer")
            && !later.contains("Claim [\"First\""),
        "{later}"
    );
}

#[test]
fn a_refusal_has_no_finding_and_shortened_grounds_remain_visible() {
    let dir = tempdir().unwrap();
    let (db, path) = setup(dir.path());
    let denied = Command::new(env!("CARGO_BIN_EXE_ivory"))
        .args(["ask", &db, "find ?i", "--json"])
        .output()
        .unwrap();
    assert_eq!(denied.status.code(), Some(2));
    fs::write(&path, denied.stdout).unwrap();
    let reason = run(&["explain", &db, &path]);
    assert!(reason.contains("Question refused") && !reason.contains("No finding"));
    let filtered = Command::new(env!("CARGO_BIN_EXE_ivory"))
        .args(["explain", &db, &path, "--match", "i", "entry"])
        .output()
        .unwrap();
    assert_eq!(filtered.status.code(), Some(2));
    assert!(
        filtered.stdout.is_empty() && String::from_utf8_lossy(&filtered.stderr).contains("refused")
    );
    let mut study = String::from("on 2026-12-30\n");
    for i in 0..33 {
        study.push_str(&format!(
            "claim W{i} by A assumed because \"Key\"\n  entry tag found\n"
        ));
    }
    let edit = dir.path().join("add");
    fs::write(&edit, study + "commit \"many readings\"\n").unwrap();
    run(&["append", &db, edit.to_str().unwrap(), "--at", "2"]);
    fs::write(
        &path,
        run(&["ask", &db, "whether entry tag found", "--json"]),
    )
    .unwrap();
    let all = run(&["explain", &db, &path]);
    assert!(all.contains("[truncated]"));
    assert_eq!(all.matches("    Grounds ").count(), 32);
}

#[test]
fn the_conditions_can_rule_out_every_combination_or_follow_a_replacement() {
    let dir = tempdir().unwrap();
    let input = dir.path().join("index.ivory");
    let file = dir.path().join("index.db");
    let db = file.to_str().unwrap();
    let saved = dir.path().join("saved");
    let path = saved.to_str().unwrap();
    fs::write(
        &input,
        r#"on 2026-12-30
agent M machine "Reader"
agent H person "Curator"
claim A by M assumed because "One"
  x p 1
claim B by M assumed because "Two"
  x p 2
claim C by M assumed because "Three"
  x p 3
choice AB by H one of A, B because "First choice"
choice BC by H one of B, C because "Second choice"
choice AC by H one of A, C because "Third choice"
commit "Impossible"
release BC by H because "Allow both"
release AC by H because "Allow both"
claim D by M assumed replaces A because "Review"
  x p 4
commit "Review""#,
    )
    .unwrap();
    run(&["load", input.to_str().unwrap(), db]);
    let ask = |rev: &str| run(&["ask", db, "find ?n where x p ?n", "--at", rev, "--json"]);
    let second = ask("2");
    fs::write(path, &second).unwrap();
    let corrected = run(&["explain", db, path, "--match", "n", "4"]);
    assert!(
        corrected.contains("Choice \"AB\"")
            && corrected.contains("First choice")
            && corrected.contains("Curator"),
        "{corrected}"
    );
    let first = ask("1");
    fs::write(path, &first).unwrap();
    let excluded = run(&["explain", db, path]);
    assert!(
        excluded.contains("No compatible combination") && !excluded.contains("Contradiction"),
        "{excluded}"
    );
    for name in ["AB", "BC", "AC"] {
        assert!(excluded.contains(&format!("Choice {name:?}")), "{excluded}");
    }
}

#[test]
fn qualifications_reports_conflicts_and_subtotals_keep_their_roles() {
    let dir = tempdir().unwrap();
    let (db, path) = setup(dir.path());
    let explain = |question: &str, revision: &str| {
        let saved = run(&["ask", &db, question, "--at", revision, "--json"]);
        fs::write(&path, &saved).unwrap();
        run(&["explain", &db, &path])
    };
    let denial = explain("whether a p 2", "2");
    assert!(
        denial.contains("Qualification\n      Claim [\"F\",0] a p 1..3"),
        "{denial}"
    );
    assert!(denial.contains("Assumed") && denial.contains("Claim [\"C\",0] complete a p ?x"));
    let said = explain("find ?v where Q reports_value ?v", "2");
    assert!(said.contains("Reported \"Q\"") && said.contains("a p b"));
    assert!(!said.contains("Interpretation "));
    let nested = explain("find ?v where item quotes ?v", "2");
    for expected in [
        "Reported \"Speech\"",
        "Reported \"Q\"",
        "\"District\"",
        "\"Region\"",
        "Release ",
        "Allow both readings",
    ] {
        assert!(nested.contains(expected), "{expected} missing in {nested}");
    }
    let conflict = explain("whether entry original 1167", "1");
    assert!(
        conflict.contains("Contradiction \"denial\"")
            && conflict.contains("Claim [\"D\",0]")
            && conflict.contains("Claim [\"Read\",0]"),
        "{conflict}"
    );
    let gap = explain("find ?n where ?n := sum ?i cost of (?i in page)", "2");
    assert!(
        gap.contains("Subtotal")
            && gap.contains("\"operation\":\"subtotal\"")
            && gap.contains("\"missing\":[\"b\"]"),
        "{gap}"
    );
    assert!(!gap.contains("Finding "));
}
