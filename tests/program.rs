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
