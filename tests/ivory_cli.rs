//! The built `ivory` program, run as a separate process.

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

#[test]
fn the_demo_database_answers_and_explains() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("demo");
    let file = file.to_str().unwrap();
    text(&["demo", file]);

    let died = ["claims", file, "entity:johann-meier", "died"];
    assert!(text(&died).contains("rests on death-after-1705"));
    let earlier = [&died[..], &["--at", "11"]].concat();
    assert!(text(&earlier).contains("rests on death-1702"));
    assert!(
        text(&[&died[..], &["--as", "scholar-a"]].concat()).contains("Nothing usable is recorded")
    );

    let why = text(&["why", file, "workshop-closed"]);
    for part in [
        "not in use",
        "presupposes death-1702",
        "zuletzt genannt",
        "Synthetic",
    ] {
        assert!(why.contains(part), "{part} is missing in {why}");
    }
    assert!(
        !run(&["demo", file]).status.success(),
        "an existing file is not overwritten"
    );
}

#[test]
fn wrong_calls_fail_with_a_message() {
    let folder = tempdir().unwrap();
    let file = folder.path().join("demo");
    let file = file.to_str().unwrap();
    text(&["demo", file]);
    for args in [
        &[][..],
        &["claims", file, "johann-meier", "died"],
        &["claims", file, "entity:x", "died", "--at"],
        &["claims", file, "entity:x", "died", "--at", "99"],
        &["claims", file, "entity:x", "died", "--as", "nobody"],
        &["why", file, "nothing"],
        &["why", "missing-file", "nothing"],
    ] {
        let output = run(args);
        assert!(
            !output.status.success() && !output.stderr.is_empty(),
            "{args:?}"
        );
        assert!(output.stdout.is_empty(), "{args:?}");
    }
}
