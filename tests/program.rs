//! The built `ivory` program, run as a separate process.

use std::path::Path;
use std::process::{Command, Output};

use tempfile::tempdir;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ivory"))
        .args(args)
        .output()
        .unwrap()
}

fn text(args: &[&str]) -> String {
    let output = run(args);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn case() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases/basic-persons.ivory");
    path.to_str().unwrap().into()
}

#[test]
fn impact_distinguishes_lost_findings_from_surviving_evidence() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("study");
    let db = path.to_str().unwrap();
    let input = dir.path().join("study.ivory");
    std::fs::write(
        &input,
        r#"on 2026-12-30
agent A person "Reader"
claim Columns by A assumed because "Two keys"
  entry year 1167
  entry year 1177
claim Reading by A assumed because "Corrected key"
  entry year 1167
choice Index by A one of Columns, Reading because "Alternative indexes"
claim Other by A assumed because "Independent"
  item year 1180
commit "index"
withdraw Columns by A because "Use the corrected key"
commit "review""#,
    )
    .unwrap();
    text(&["load", input.to_str().unwrap(), db]);
    let bytes = std::fs::read(db).unwrap();
    let q = "find ?i, ?y where ?i year ?y";
    let preview = text(&["impact", db, q, "--at", "1", "--without", "Columns"]);
    let applied = text(&["impact", db, q, "--at", "1", "--to", "2"]);
    assert_eq!(
        preview.lines().skip(1).collect::<Vec<_>>(),
        applied.lines().skip(1).collect::<Vec<_>>()
    );
    assert!(preview.contains("revision 1 without Columns"));
    assert!(applied.contains("revision 1 to 2"));
    assert!(preview.contains("lost 1, gained 0, retained 2"));
    assert!(preview.contains(
        "retained ?i = entry, ?y = 1167\n  before: [\"Columns\"] or [\"Reading\"]\n  after: [\"Reading\"]\n"
    ));
    assert!(preview.contains("lost ?i = entry, ?y = 1177\n  before: [\"Columns\"]\n"));
    assert!(!preview.contains("1180"));
    let reverse = text(&["impact", db, q, "--to", "1"]);
    assert!(reverse.contains("gained ?i = entry, ?y = 1177\n  after: [\"Columns\"]\n"));
    for flags in [
        vec![],
        vec!["--without", "X"],
        vec!["--to", "9"],
        vec!["--to", "1", "--at", "1", "--at", "2"],
        vec!["--to", "1", "--as", "A", "--as", "A"],
        vec!["--to", "1", "--to", "2"],
        vec!["--to", "1", "--without", "Reading"],
        vec!["--to", "1", "--json"],
    ] {
        let mut args = vec!["impact", db, q];
        args.extend(flags);
        let invalid = run(&args);
        assert_eq!(invalid.status.code(), Some(2));
        assert!(invalid.stdout.is_empty());
    }
    assert_eq!(bytes, std::fs::read(db).unwrap());
}

#[test]
fn impact_checks_merged_alternatives_and_warns_about_hidden_grounds() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("study");
    let db = path.to_str().unwrap();
    let input = dir.path().join("study.ivory");
    let mut study = String::from("on 2026-12-30\nagent A person \"Reader\"\n");
    for i in 0..34 {
        study.push_str(&format!(
            "claim R{i:02} by A assumed because \"Key\"\n  entry year 1167\n"
        ));
    }
    study.push_str("commit \"index\"\n");
    std::fs::write(&input, study).unwrap();
    text(&["load", input.to_str().unwrap(), db]);
    let q = "find ?y where entry year ?y";
    let report = text(&["impact", db, q, "--without", "R33"]);
    assert!(report.contains("retained ?y = 1167"));
    assert_eq!(report.matches("[truncated]").count(), 2);
    assert!(report.contains("0 with different displayed grounds, 1 incomplete"));
    let report = text(&["impact", db, q, "--as", "A", "--without", "R33"]);
    assert!(report.contains("lost 0, gained 0, retained 0"));
    let report = text(&["impact", db, q, "--without", "R00", "--without", "R33"]);
    assert_eq!(report.matches("[truncated]").count(), 1);
    assert!(report.contains("1 with different displayed grounds, 1 incomplete"));

    // One surviving way per branch. The merged answer alone omits two ways.
    let members = (0..34)
        .map(|i| format!("R{i:02}"))
        .collect::<Vec<_>>()
        .join(", ");
    let choice = format!("choice All by A one of {members} because \"Alternatives\"");
    std::fs::write(
        &input,
        format!("on 2026-12-30\n{choice}\ncommit \"choices\"\n"),
    )
    .unwrap();
    text(&["append", db, input.to_str().unwrap(), "--at", "1"]);
    let report = text(&["impact", db, q, "--without", "R33"]);
    assert!(report.contains("34 surviving combinations"));
    assert!(report.contains("1 with different displayed grounds, 0 incomplete"));
    let before = report
        .lines()
        .find(|line| line.starts_with("  before:"))
        .unwrap();
    assert!(before.contains("\"R33\""));
    assert!(!report.contains("[truncated]"));
}

#[test]
fn impact_distinguishes_joint_grounds_from_alternatives_and_shows_conflicts() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("study");
    let db = path.to_str().unwrap();
    let input = dir.path().join("study.ivory");
    std::fs::write(
        &input,
        r#"on 2026-12-30
agent Reader person "Editor"
claim A by Reader assumed because "First"
  entry has key
claim or by Reader assumed because "Second"
  entry has label
claim z by Reader given A, or because "Both"
  entry year 1167
claim D by Reader assumed because "Dispute"
  not entry year 1167
commit "joint grounds""#,
    )
    .unwrap();
    text(&["load", input.to_str().unwrap(), db]);
    let report = text(&["impact", db, "whether entry year 1167", "--without", "D"]);
    assert!(report.contains("before: 0 surviving combinations, 1 excluded by contradiction"));
    assert!(report.contains("after: 1 surviving combination, 0 excluded by contradiction"));
    assert!(
        report.contains("gained yes\n  after: [\"A\", \"or\", \"z\"]\n"),
        "{report}"
    );
}

#[test]
fn a_loaded_database_answers_and_explains() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("db");
    let file = file.to_str().unwrap();
    text(&["load", &case(), file]);
    assert_eq!(text(&["log", file]).lines().count(), 2);

    let question = "find ?when where johann_meier died ?when";
    assert!(text(&["ask", file, question]).contains("DeathAfter1705"));
    assert!(text(&["ask", file, question, "--at", "1"]).contains("Death1702"));
    assert!(text(&["ask", file, question, "--as", "ScholarB"]).contains("always: nothing"));

    let why = text(&["why", file, "Death1702"]);
    for part in [
        "LLM agent",
        "not mentioned after 1702",
        "zuletzt genannt",
        "no longer used",
    ] {
        assert!(why.contains(part), "{part} is missing in {why}");
    }
    assert!(
        !run(&["load", &case(), file]).status.success(),
        "an existing file is not overwritten"
    );
}

#[test]
fn an_answer_can_be_checked_against_the_whole_database() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("db");
    let file = file.to_str().unwrap();
    text(&["load", &case(), file]);
    let question = "find ?when where johann_meier died ?when";
    let some = text(&["ask", file, question, "--effort"]);
    let all = text(&["ask", file, question, "--effort", "--everything"]);
    let split = |text: &str| {
        let (answer, effort) = text.split_once("effort:").unwrap();
        (answer.to_string(), effort.to_string())
    };
    assert_eq!(split(&some).0, split(&all).0);
    assert_ne!(split(&some).1, split(&all).1);
}

#[test]
fn statements_and_what_rests_on_a_record_are_found() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("db");
    let file = file.to_str().unwrap();
    text(&["load", &case(), file]);

    let died = [
        "claims",
        file,
        "--about",
        "johann_meier",
        "--property",
        "died",
    ];
    let found = text(&died);
    assert!(found.contains("Death1702: johann_meier died"), "{found}");
    assert!(found.contains("(no longer used)"), "{found}");
    assert_eq!(found.lines().count(), 2, "{found}");
    assert_eq!(text(&["claims", file, "--about", "nobody"]), "");
    assert!(!run(&["claims", file, "--value", "1702"]).status.success());

    let found = text(&["uses", file, "guild"]);
    let trace = found.find("t_hans is a trace of it").unwrap();
    assert!(
        found[trace..].contains("\n  OneWeber rests on it"),
        "{found}"
    );
    assert!(text(&["uses", file, "Death1702"]).contains("DeathAfter1705 replaces it"));
    assert!(!run(&["uses", file, "nobody"]).status.success());
}

#[test]
fn an_exported_database_can_be_loaded_again() {
    let folder = tempdir().unwrap();
    let path = |name: &str| folder.path().join(name).to_str().unwrap().to_string();
    let (first, script, second) = (path("first"), path("script"), path("second"));
    text(&["load", &case(), &first]);
    assert!(text(&["verify", &first]).starts_with("intact: 2 revisions"));
    let exported = text(&["export", &first]);
    std::fs::write(&script, &exported).unwrap();
    text(&["load", &script, &second]);
    assert_eq!(text(&["export", &second]), exported);
    let question = "find ?when where johann_meier died ?when";
    assert_eq!(
        text(&["ask", &first, question]),
        text(&["ask", &second, question])
    );
    let effort = text(&["ask", &first, question, "--effort", "--at", "1"]);
    assert!(effort.contains("interpretations matter"), "{effort}");

    let mut bytes = std::fs::read(&first).unwrap();
    let last = bytes.len() - 1;
    bytes[last] = 1;
    std::fs::write(&first, bytes).unwrap();
    let output = run(&["verify", &first]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("revision 2"));
}

#[test]
fn a_wrong_answer_fails_the_check() {
    let folder = tempdir().unwrap();
    let script = folder.path().join("wrong.ivory");
    let content = std::fs::read_to_string(case()).unwrap().replacen(
        "OneWeber: ?n = 1",
        "OneWeber: ?n = 3",
        1,
    );
    std::fs::write(&script, content).unwrap();
    assert_eq!(run(&["check", &case()]).status.code(), Some(0));
    let output = run(&["check", script.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1));
    let shown = String::from_utf8(output.stdout).unwrap();
    assert!(
        shown.contains("missing     OneWeber: ?n = 3")
            && shown.contains("unexpected  OneWeber: ?n = 1"),
        "{shown}"
    );
}

#[test]
fn rejected_targets_leave_the_original_occurrences_and_earlier_answers() {
    // Synthetic edge case based on the ambiguous register citation. Positions, not
    // the repeated citation or its present targets, distinguish the occurrences.
    let dir = tempdir().unwrap();
    let db = dir.path().join("corpus");
    let db = db.to_str().unwrap();
    let input = dir.path().join("records");
    let input = input.to_str().unwrap();
    std::fs::write(
        input,
        r#"on 2026-12-30
agent reader machine "Register reader"
agent editor person "Test editor"
source I synthetic "Index"
  I.1 "row 1" wording "1520a"
  I.2 "row 2" wording "1520a"
claim reading by reader from I.1 because "Transcribed number"
  I.1 citation "1520a"
claim first by reader given reading because "First possible match"
  I.1 candidate R1
claim second by reader given reading because "Second possible match"
  I.1 candidate R2
commit "readings"
"#,
    )
    .unwrap();
    text(&["load", input, db]);
    let traces = text(&["traces", db]);
    let rows: Vec<serde_json::Value> = traces
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[0]["id"], rows[1]["id"]);
    assert_eq!(rows[0]["position"], 3);
    assert_eq!(rows[1]["position"], 4);
    assert_eq!(rows[0]["content"], "1520a");
    assert_eq!(rows[0]["content"], rows[1]["content"]);
    let question = "find ?r where I.1 candidate ?r";
    let before = text(&["ask", db, question, "--json"]);
    let answer: serde_json::Value = serde_json::from_str(&before).unwrap();
    assert_eq!(answer["revision"], 1);
    assert_eq!(answer["traces"]["I.1"]["content"], "1520a");
    assert_eq!(
        answer["traces"]["I.1"]["recorded_at"]["position"],
        rows[0]["position"]
    );
    assert_eq!(
        answer["outcomes"][0]["findings"].as_array().unwrap().len(),
        2
    );
    std::fs::write(
        input,
        r#"on 2026-12-30
withdraw first by editor because "Unresolved"
withdraw second by editor because "Unresolved"
commit "No accepted assignment"
"#,
    )
    .unwrap();
    let append = ["append", db, input, "--at", "1"];
    text(&append);
    assert!(!run(&append).status.success());
    assert_eq!(text(&["traces", db]), traces);
    assert_eq!(text(&["ask", db, question, "--at", "1", "--json"]), before);
    assert!(text(&["ask", db, question]).contains("nothing"));
    let diff: serde_json::Value =
        serde_json::from_str(&text(&["compare", db, "1", "2", question])).unwrap();
    assert_eq!(diff["changes"]["findings"], true);
    assert!(text(&["ask", db, "find ?n where I.1 citation ?n"]).contains("1520a"));
    assert!(text(&["verify", db]).contains("intact"));
}

#[test]
fn agreement_retains_the_grounds_of_each_exclusive_reading() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("corpus");
    let db = db.to_str().unwrap();
    let input = dir.path().join("script");
    std::fs::write(
        &input,
        r#"on 2026-12-30
agent reader person "Editor"
source I synthetic "Index"
  t "entry" wording "ambiguous citation"
claim First by reader from t because "Candidate one"
  x points_to r1
  x mentioned yes
claim Second by reader from t because "Candidate two"
  x points_to r2
  x mentioned yes
choice Target by reader one of First, Second because "One target"
commit "readings"
"#,
    )
    .unwrap();
    text(&["load", input.to_str().unwrap(), db]);
    let answer: serde_json::Value =
        serde_json::from_str(&text(&["ask", db, "whether x mentioned yes", "--json"])).unwrap();
    let outcome = &answer["outcomes"][0];
    assert_eq!(outcome["combinations"].as_array().unwrap().len(), 2);
    for (index, id) in ["First", "Second"].iter().enumerate() {
        assert_eq!(outcome["combinations"][index][0]["member"], *id);
        assert_eq!(
            outcome["findings"][0]["by_combination"][index]["grounds"],
            serde_json::json!([[id]])
        );
    }
}

#[test]
fn json_refusal_preserves_the_request_and_is_not_an_empty_answer() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("db");
    let file = file.to_str().unwrap();
    text(&["load", &case(), file]);
    for (question, kind) in [
        ("whether nobody died ?x", "unknown_name"),
        ("find ?x", "syntax"),
    ] {
        let output = run(&["ask", file, question, "--json", "--at", "1"]);
        assert_eq!(output.status.code(), Some(2));
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(report["question"], question);
        assert_eq!(report["revision"], 1);
        assert_eq!(report["refusal"]["kind"], kind);
        assert!(report.get("outcomes").is_none());
    }
}

#[test]
fn repeats_the_actual_question_view_and_grounds_after_later_changes() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("db");
    let db = file.to_str().unwrap();
    text(&["load", &case(), db]);
    let path = dir.path().join("answer.json");
    let repeat = ["reproduce", db, path.to_str().unwrap()];
    let q = "find ?when where johann_meier died ?when";
    let response = text(&[
        "ask",
        db,
        q,
        "--at",
        "1",
        "--json",
        "--by",
        "ScholarA",
        "--everything",
    ]);
    let mut report: serde_json::Value = serde_json::from_str(&response).unwrap();
    assert_eq!(report["requested_by"], "ScholarA");
    assert_eq!(report["agents"]["ScholarA"]["kind"], "person");
    assert_eq!(report["view"]["kind"], "open");
    assert_eq!(report["engine"]["version"], env!("CARGO_PKG_VERSION"));
    std::fs::write(&path, &response).unwrap();
    assert!(text(&repeat).contains("reproduced"));
    report["interpretations"]["Death1702"]["grounds"] = "Other".into();
    std::fs::write(&path, report.to_string()).unwrap();
    assert!(!run(&repeat).status.success());
    assert!(
        !run(&["ask", db, q, "--by", "unknown", "--json"])
            .status
            .success()
    );
    for query in [q, "whether nobody died ?x"] {
        let output = run(&[
            "ask",
            db,
            query,
            "--json",
            "--as",
            "ScholarB",
            "--without",
            "Death1702",
        ]);
        std::fs::write(&path, output.stdout).unwrap();
        assert!(text(&repeat).contains("reproduced"));
    }
}

#[test]
fn replay_distinguishes_effort_from_changed_evidence() {
    let dir = tempdir().unwrap();
    let database = dir.path().join("db");
    let db = database.to_str().unwrap();
    text(&["load", &case(), db]);
    let path = dir.path().join("saved.json");
    let original = text(&[
        "ask",
        db,
        "find ?when where johann_meier died ?when",
        "--at",
        "1",
        "--json",
    ]);
    let mut saved: serde_json::Value = serde_json::from_str(&original).unwrap();
    let check = |report: &serde_json::Value| {
        let bytes = serde_json::to_vec(report).unwrap();
        std::fs::write(&path, &bytes).unwrap();
        let output = run(&["reproduce", db, path.to_str().unwrap()]);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        String::from_utf8(output.stderr).unwrap()
    };
    let steps = saved["effort"]["steps"].as_u64().unwrap();
    saved["effort"]["steps"] = (steps + 1).into();
    let diagnostic = check(&saved);
    assert!(diagnostic.contains(&format!(
        "/effort/steps (saved {}, recomputed {steps})",
        steps + 1
    )));
    assert!(!diagnostic.contains("/outcomes"));

    saved["outcomes"][0]["findings"][0]["witnesses"][0]["claims"][2][1] = 9.into();
    saved["interpretations"]["Death1702"]["grounds"] = "private reading".into();
    saved["traces"]["t_last"]["content"] = "private source".into();
    saved.as_object_mut().unwrap().remove("requested_by");
    saved["private\nkey"] = true.into();
    let diagnostic = check(&saved);
    for location in [
        "/effort/steps",
        "/outcomes/0/findings/0/witnesses/0/claims/2/1",
        "/interpretations/Death1702/grounds",
        "/traces/t_last/content",
        "/requested_by (missing in saved report)",
        "unexpected field in saved report",
    ] {
        assert!(diagnostic.contains(location), "{diagnostic}");
    }
    assert!(!diagnostic.contains("private"));
    let mut saved: serde_json::Value = serde_json::from_str(&original).unwrap();
    saved["outcomes"][0]["findings"][0]["grounds"][0]
        .as_array_mut()
        .unwrap()
        .pop();
    saved["engine"]["private"] = false.into();
    let diagnostic = check(&saved);
    assert!(diagnostic.contains("/outcomes/0/findings/0/grounds/0/1"));
    assert!(diagnostic.contains("/engine (unexpected field in saved report)"));
    assert!(!diagnostic.contains("private"));
    saved["outcomes"][0]["findings"][0]["grounds"][0]
        .as_array_mut()
        .unwrap()
        .extend([serde_json::json!("Death1702"), serde_json::Value::Null]);
    assert!(check(&saved).contains("/outcomes/0/findings/0/grounds/0/2 (unexpected element"));

    // The same request may now yield a refusal. Its former evidence sections
    // must be identifiable even though the new report has no such fields.
    let mut saved: serde_json::Value = serde_json::from_str(&original).unwrap();
    saved["question"] = "find ?x".into();
    let diagnostic = check(&saved);
    for location in ["/effort", "/outcomes", "/traces", "/refusal"] {
        assert!(diagnostic.contains(location), "{diagnostic}");
    }
    saved["requested_by"] = "private\nreader".into();
    let diagnostic = check(&saved);
    assert!(diagnostic.contains("/requested_by") && !diagnostic.contains("private"));
}

#[test]
fn replay_reports_the_escaped_location_on_a_refusal() {
    let dir = tempdir().unwrap();
    let file = dir.path().join("db");
    let db = file.to_str().unwrap();
    let records = dir.path().join("records.ivory");
    std::fs::write(
        &records,
        "on 2026-12-30\nagent A/B person \"Reader\"\ncommit \"reader\"\n",
    )
    .unwrap();
    text(&["load", records.to_str().unwrap(), db]);
    let response = run(&["ask", db, "find ?x", "--json", "--by", "A/B"]);
    assert_eq!(response.status.code(), Some(2));
    let mut saved: serde_json::Value = serde_json::from_slice(&response.stdout).unwrap();
    saved["agents"]["A/B"]["kind"] = "machine".into();
    saved["refusal"]["kind"] = "unknown_name".into();
    let path = dir.path().join("refusal.json");
    std::fs::write(&path, saved.to_string()).unwrap();
    let failure = run(&["reproduce", db, path.to_str().unwrap()]);
    assert_eq!(failure.status.code(), Some(2));
    let error = String::from_utf8(failure.stderr).unwrap();
    assert!(error.contains("/agents/A~1B/kind"), "{error}");
    assert!(error.contains("/refusal/kind"), "{error}");
}

#[test]
fn wrong_calls_fail_with_a_message() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("db");
    let file = file.to_str().unwrap();
    text(&["load", &case(), file]);
    let question = "whether johann_meier died ?x";
    for args in [
        &[][..],
        &["check"],
        &["check", "missing-file"],
        &["ask", file, "when did he die"],
        &["ask", file, "whether nobody died ?x"],
        &["ask", file, question, "--at"],
        &["ask", file, question, "--at", "99"],
        &["ask", file, question, "--as", "nobody"],
        &["why", file, "nothing"],
        &["why", "missing-file", "nothing"],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(
            !output.stderr.is_empty() && output.stdout.is_empty(),
            "{args:?}"
        );
    }
}
