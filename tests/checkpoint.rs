//! Restore definitions in another process, including the view under which
//! a change of grounds can matter even when the value stays the same.
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

const IVORY: &str = env!("CARGO_BIN_EXE_ivory");
const SALE: &str = r#"on 2026-12-30
agent A person "Editor"
agent B machine "Reader"
source S synthetic "Mill sale"
  t "charter" wording "on behalf of the hospital"
  u "letter" wording "with the hospital's money"
claim Charter by A from t because "Representation"
  sale buyer hospital
claim Letter by B from u because "Funds"
  sale buyer hospital
adopt Charter by A because "Reviewed"
adopt Letter by A because "Reviewed"
commit "sale""#;
const BUYER: &str = "find ?who where sale buyer ?who";

fn create(dir: &Path, file: &str, text: &str) -> std::path::PathBuf {
    let source = dir.join("input");
    std::fs::write(&source, text).unwrap();
    let db = dir.join(file);
    let status = Command::new(IVORY)
        .arg("load")
        .arg(source)
        .arg(&db)
        .output()
        .unwrap();
    assert!(status.status.success(), "{:?}", status.stderr);
    db
}

fn run(db: &Path, requests: &[Value]) -> Vec<Value> {
    let mut child = Command::new(IVORY)
        .arg("session")
        .arg(db)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    for request in requests {
        writeln!(input, "{request}").unwrap();
    }
    drop(input);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let replies: Vec<_> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(replies.len(), requests.len());
    replies
}

fn edit(at: usize, change: &str) -> Value {
    json!({"op":"append","at":at,"script":format!("on 2026-12-30\n{change}\ncommit \"review\"")})
}

#[test]
fn a_reopened_watch_observes_each_change_even_if_the_endpoints_agree() {
    let dir = tempfile::tempdir().unwrap();
    let db = create(dir.path(), "sale", SALE);
    let initial = run(
        &db,
        &[
            json!({"op":"watch","name":"open","question":BUYER}),
            json!({"op":"watch","name":"editor","question":BUYER,"as":"A","by":"B"}),
            json!({"op":"watch","name":"letter","question":BUYER,"without":["Charter"]}),
            json!({"op":"watch","name":"later","question":"whether sale seller abbey"}),
            json!({"op":"watch","name":"dropped","question":BUYER}),
            json!({"op":"forget","name":"dropped"}),
            json!({"op":"report","name":"editor"}),
            json!({"op":"checkpoint"}),
        ],
    );
    assert!(
        initial.iter().all(|r| r["ok"] == true),
        "{:?}",
        initial.last()
    );
    let checkpoint = &initial[7]["checkpoint"];
    assert_eq!(checkpoint["questions"].as_array().unwrap().len(), 4);
    assert!(!checkpoint.to_string().contains("on behalf"));
    let live = run(
        &db,
        &[
            json!({"op":"resume","checkpoint":checkpoint}),
            edit(1, "reject Charter by A because \"Uncertain\""),
            edit(2, "adopt Charter by A because \"Reviewed again\""),
            edit(
                3,
                "claim Seller by A from t because \"Hypothesis\"\n  sale seller abbey",
            ),
            json!({"op":"report","name":"editor"}),
            json!({"op":"report","name":"later"}),
        ],
    );
    assert_eq!(live[0]["events"], json!([]));
    let before = std::fs::read(&db).unwrap();
    let after = run(
        &db,
        &[
            json!({"op":"resume","checkpoint":checkpoint}),
            json!({"op":"report","name":"editor","at":1}),
            json!({"op":"report","name":"editor","at":2}),
            json!({"op":"report","name":"editor"}),
            json!({"op":"report","name":"letter"}),
            json!({"op":"report","name":"later","at":1}),
            json!({"op":"report","name":"later"}),
            json!({"op":"report","name":"dropped"}),
            json!({"op":"report","name":"editor","at":5}),
        ],
    );
    assert_eq!(std::fs::read(&db).unwrap(), before);
    let events = after[0]["events"].as_array().unwrap();
    assert_eq!(events.len(), 3);
    for (i, name) in ["editor", "editor", "later"].iter().enumerate() {
        let mut expected = live[i + 1].clone();
        expected.as_object_mut().unwrap().remove("ok");
        assert_eq!(events[i], expected);
        assert_eq!(events[i]["revision"], i + 2);
        assert_eq!(events[i]["changed"], json!([name]));
    }
    assert_eq!(after[1]["report"], initial[6]["report"]);
    assert_eq!(after[1]["revision"], 4);
    assert_eq!(after[2]["report"]["revision"], 2);
    assert_eq!(after[2]["report"]["requested_by"], "B");
    let finding = &after[2]["report"]["outcomes"][0]["findings"][0];
    assert_eq!(finding["values"]["who"], "hospital");
    assert_eq!(finding["grounds"], json!([["Letter"]]));
    assert_eq!(after[3], live[4]);
    assert_eq!(
        after[3]["report"]["outcomes"][0]["findings"][0]["grounds"],
        json!([["Charter"], ["Letter"]])
    );
    assert_eq!(after[4]["report"]["view"]["without"], json!(["Charter"]));
    assert_eq!(after[5]["report"]["refusal"]["kind"], "unknown_name");
    assert_eq!(after[6], live[5]);
    assert_eq!(after[7]["ok"], false);
    assert_eq!(after[8]["ok"], false);
    let next = run(
        &db,
        &[
            json!({"op":"resume","checkpoint":checkpoint}),
            edit(4, "reject Charter by A because \"New evidence\""),
        ],
    );
    assert_eq!(next[1]["changed"], json!(["editor"]));
}

#[test]
fn read_and_write_the_fixed_sale_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let db = create(dir.path(), "sale", SALE);
    let saved: Value = serde_json::from_str(include_str!("fixtures/checkpoint-v1.json")).unwrap();
    let mut future = saved.clone();
    // Independent CRC over the same fields with version 9. Only the version is unsupported.
    future["version"] = json!(9);
    future["checksum"] = json!("e9d6379cfcbf8f12");
    let before = run(
        &db,
        &[
            json!({"op":"resume","checkpoint":future}),
            json!({"op":"watch","name":"editor","question":BUYER,"as":"A","by":"B","without":["Charter"]}),
            json!({"op":"checkpoint"}),
            edit(1, "reject Letter by A because \"Review\""),
        ],
    );
    assert_eq!(before[0]["ok"], false);
    assert_eq!(before[1]["ok"], true);
    assert_eq!(before[2]["checkpoint"], saved);
    assert_eq!(before[3]["changed"], json!(["editor"]));
    let restored = run(
        &db,
        &[
            json!({"op":"resume","checkpoint":saved}),
            json!({"op":"report","name":"editor","at":1}),
            json!({"op":"report","name":"editor"}),
        ],
    );
    assert_eq!(restored[0]["events"][0]["changed"], json!(["editor"]));
    let previous = &restored[1]["report"];
    assert_eq!(previous["view"]["without"], json!(["Charter"]));
    assert_eq!(previous["requested_by"], "B");
    assert_eq!(
        previous["outcomes"][0]["findings"][0]["grounds"],
        json!([["Letter"]])
    );
    assert_eq!(restored[2]["report"]["outcomes"][0]["findings"], json!([]));
}

#[test]
fn a_bad_second_definition_leaves_no_first_registration() {
    let dir = tempfile::tempdir().unwrap();
    let db = create(dir.path(), "sale", SALE);
    let saved: Value = serde_json::from_str(include_str!("fixtures/checkpoint-v1.json")).unwrap();
    // As in the fixed example, the checksum covers the definitions supplied.
    // Each second question fails a different registration check after decoding.
    for (name, query, by, checksum) in [
        ("editor", BUYER, "B", "8c16435a1bb106c4"),
        ("", BUYER, "B", "9ebe7609d3501e78"),
        ("new", "find", "B", "18b078ccaf33c941"),
        ("new", BUYER, "Unknown", "a235bd8d5b8c772f"),
    ] {
        let mut invalid = saved.clone();
        invalid["questions"].as_array_mut().unwrap().push(json!({
            "name":name, "question":query, "as":"A", "without":["Charter"], "by":by
        }));
        invalid["checksum"] = json!(checksum);
        let replies = run(
            &db,
            &[
                json!({"op":"resume","checkpoint":invalid}),
                json!({"op":"report","name":"editor"}),
                json!({"op":"resume","checkpoint":saved}),
            ],
        );
        assert_eq!(replies[0]["ok"], false);
        assert!(!replies[0]["error"].as_str().unwrap().contains("damaged"));
        assert_eq!(replies[1]["ok"], false);
        assert_eq!(replies[2]["ok"], true);
    }
}

#[test]
fn shared_last_commit_cannot_hide_a_different_history_or_a_late_requester() {
    let dir = tempfile::tempdir().unwrap();
    let original = create(dir.path(), "sale", SALE);
    let other = create(dir.path(), "other", &SALE.replace("hospital", "monastery"));
    let add = edit(1, "agent C person \"Later reader\"");
    let watch = json!({"op":"watch","name":"buyer","question":BUYER,"by":"C"});
    let baseline = run(
        &original,
        &[add.clone(), watch.clone(), json!({"op":"checkpoint"})],
    );
    let resume = json!({"op":"resume","checkpoint":baseline[2]["checkpoint"]});
    let different = run(&other, &[add, resume.clone(), watch]);
    assert_eq!(different[0]["revision"], 2);
    assert_eq!(different[1]["ok"], false);
    assert_eq!(different[2]["ok"], true);
    let replies = run(
        &original,
        &[
            resume,
            json!({"op":"report","name":"buyer","at":1}),
            json!({"op":"report","name":"buyer"}),
        ],
    );
    assert_eq!(replies[0]["events"], json!([]));
    assert_eq!(replies[1]["ok"], false);
    assert!(
        replies[1]["error"]
            .as_str()
            .unwrap()
            .contains("no requesting agent C at revision 1")
    );
    assert_eq!(replies[2]["report"]["requested_by"], "C");
}

#[test]
fn checkpoints_reject_corruption_wrong_histories_and_live_registrations() {
    let dir = tempfile::tempdir().unwrap();
    let db = create(dir.path(), "sale", SALE);
    let other = create(
        dir.path(),
        "unrelated",
        &SALE.replace("hospital", "monastery"),
    );
    let watch = json!({"op":"watch","name":"one","question":BUYER});
    let save = json!({"op":"checkpoint"});
    let first = run(
        &db,
        &[
            watch.clone(),
            save.clone(),
            edit(1, "reject Charter by A because \"Uncertain\""),
            save,
        ],
    );
    assert_eq!(first[1]["ok"], true);
    let saved = &first[1]["checkpoint"];
    let resume = json!({"op":"resume","checkpoint":saved});
    let mut damaged = resume.clone();
    damaged["checkpoint"]["questions"][0]["question"] = json!("whether sale buyer hospital");
    let mut version = resume.clone();
    version["checkpoint"]["version"] = json!(9);
    let mut injected = resume.clone();
    injected["checkpoint"]["script"] = json!("commit \"bad\"");
    let other_replies = run(
        &other,
        &[
            resume.clone(),
            json!({"op":"resume","checkpoint":first[3]["checkpoint"]}),
            watch,
        ],
    );
    assert_eq!(other_replies[0]["ok"], false);
    assert_eq!(other_replies[1]["ok"], false);
    assert_eq!(other_replies[2]["ok"], true);
    let replies = run(
        &db,
        &[
            damaged,
            version,
            injected,
            resume.clone(),
            resume,
            json!({"op":"report","name":"one"}),
        ],
    );
    assert_eq!(
        replies
            .iter()
            .map(|r| r["ok"].as_bool().unwrap())
            .collect::<Vec<_>>(),
        [false, false, false, true, false, true]
    );
    assert_eq!(replies[5]["report"]["question"], BUYER);
}
