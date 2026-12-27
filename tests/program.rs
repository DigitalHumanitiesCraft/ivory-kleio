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
