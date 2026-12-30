//! Exercise the live database through the same stream a caller would use.

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const IVORY: &str = env!("CARGO_BIN_EXE_ivory");
const QUESTION: &str = "find ?when where workshop closed ?when";
const EDIT: &str = r#"on 2026-12-30
withdraw DeathAfter1705 by ScholarA because "Reconsider the letter"
commit "review""#;

#[test]
fn one_session_revises_a_chain_and_recovers_from_bad_requests() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("people");
    let db = path.to_str().unwrap();
    assert!(
        Command::new(IVORY)
            .args(["load", "cases/basic-persons.ivory", db])
            .output()
            .unwrap()
            .status
            .success()
    );
    let mut child = Command::new(IVORY)
        .args(["session", db])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let mut input = child.stdin.take().unwrap();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        // Require a reply before the next request or EOF.
        let mut send = |request: &str| -> Value {
            writeln!(input, "{request}").unwrap();
            let mut line = String::new();
            assert!(output.read_line(&mut line).unwrap() > 0, "{request}");
            serde_json::from_str(&line).unwrap()
        };
        let watch = json!({"op":"watch","name":"closure","question":QUESTION});
        assert_eq!(
            send(&watch.to_string()),
            json!({"ok":true,"revision":2,"name":"closure"})
        );
        let report = r#"{"op":"report","name":"closure"}"#;
        let before = send(report);
        assert!(
            before["report"]["text"]
                .as_str()
                .unwrap()
                .contains("1705-01-01..1724-12-31")
        );
        let private = json!({"op":"watch","name":"guild","as":"ScholarA","by":"ScholarB",
            "without":["TwoWebers"],"question":"find ?n where ?n := count ?x of (?x member weavers)"});
        assert_eq!(send(&private.to_string())["ok"], true);
        let guild = r#"{"op":"report","name":"guild"}"#;
        let view = send(guild);
        assert_eq!(view["report"]["requested_by"], "ScholarB");
        assert_eq!(
            view["report"]["view"],
            json!({"agent":"ScholarA","kind":"adopted_by","without":["TwoWebers"]})
        );
        let append = json!({"op":"append","at":2,"script":EDIT});
        for invalid in [
            "{".to_owned(),
            r#"{"op":"append","at":2,"file":"cases/basic-persons.ivory"}"#.to_owned(),
            json!({"op":"append","at":2,"script":EDIT,"extra":false}).to_string(),
            json!({"op":"append","at":1,"script":EDIT}).to_string(),
            json!({"op":"append","at":2,"script":"not a script"}).to_string(),
            json!({"op":"watch","name":"unknown","question":"find"}).to_string(),
        ] {
            let error = send(&invalid);
            assert_eq!(error["ok"], false, "{invalid}");
            assert_eq!(error["revision"], 2);
            assert!(error["error"].is_string());
        }
        assert_eq!(send(report), before);
        let change = send(&append.to_string());
        assert_eq!(change["ok"], true);
        assert_eq!(change["revision"], 3);
        assert_eq!(change["changed"], json!(["closure"]));
        assert_eq!(change["recomputed"], json!(["closure"]));
        assert_eq!(send(guild)["report"]["revision"], 3);
        let after = send(report);
        assert!(
            after["report"]["text"]
                .as_str()
                .unwrap()
                .contains("1702-01-01..1704-12-31")
        );
        assert_eq!(send(r#"{"op":"forget","name":"closure"}"#)["ok"], true);
        assert_eq!(send(report)["ok"], false);
        assert_eq!(
            send(r#"{"op":"watch","name":"other","question":"whether nobody died ?x"}"#)["ok"],
            true
        );
        assert_eq!(
            send(r#"{"op":"report","name":"other"}"#)["report"]["refusal"]["kind"],
            "unknown_name"
        );
    }
    assert!(child.wait().unwrap().success());
    let saved = Command::new(IVORY)
        .args(["ask", db, QUESTION, "--json"])
        .output()
        .unwrap();
    assert!(saved.status.success());
    let saved: Value = serde_json::from_slice(&saved.stdout).unwrap();
    assert_eq!(saved["revision"], 3);
    assert_eq!(
        saved["outcomes"][0]["findings"][0]["grounds"],
        json!([["Calendar", "Death1702", "Workshop"]])
    );
}
