//! Durability: what was committed is there after reopening, what was not is not.

use std::fs;
use std::path::Path;

use ivory_kleio::cases;
use ivory_kleio::kernel::{Commit, Store, StoreError};
use ivory_kleio::values::Value;
use tempfile::tempdir;

fn fill(path: &Path) -> Vec<Commit<Value>> {
    let mut store = Store::create(path).unwrap();
    for case in cases::all() {
        store.commit(case.title, case.records).unwrap();
    }
    store.commits().to_vec()
}

fn open(path: &Path) -> Result<Store<Value>, StoreError> {
    Store::open(path)
}

#[test]
fn everything_survives_closing_and_opening() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let commits = fill(&path);
    let store = open(&path).unwrap();
    assert_eq!(store.commits(), commits);
    assert!(!store.dropped_incomplete_commit());
    assert_eq!(store.at(store.revision()).as_ref(), Some(store.state()));
    assert!(store.at(store.revision() + 1).is_none());
}

/// Cuts the file after every single byte of the last two commits. Whatever the
/// length, exactly the complete commits are there, and work can go on.
#[test]
fn an_interrupted_write_loses_only_the_unfinished_commit() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let mut store = Store::<Value>::create(&path).unwrap();
    let mut ends = vec![fs::metadata(&path).unwrap().len() as usize];
    let agent = |id: &str| {
        vec![cases::agent(
            id,
            ivory_kleio::kernel::AgentKind::Person,
            "Ä",
        )]
    };
    for id in ["one", "two"] {
        store.commit("ü", agent(id)).unwrap();
        ends.push(fs::metadata(&path).unwrap().len() as usize);
    }
    drop(store);
    let bytes = fs::read(&path).unwrap();
    for length in ends[0]..=bytes.len() {
        fs::write(&path, &bytes[..length]).unwrap();
        let mut store = open(&path).unwrap();
        let complete = ends.iter().filter(|end| **end <= length).count() - 1;
        assert_eq!(store.revision(), complete, "length {length}");
        assert_eq!(store.dropped_incomplete_commit(), !ends.contains(&length));
        store.commit("after", agent("three")).unwrap();
        drop(store);
        assert_eq!(open(&path).unwrap().revision(), complete + 1);
    }
}

#[test]
fn damage_is_reported_and_not_repaired() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    fill(&path);
    let text = fs::read_to_string(&path).unwrap();
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    let without_second = [&lines[..2], &lines[3..]].concat().concat();
    let broken = text.replacen("\"revision\":3", "\"revision\":x", 1);
    let dangling = text.replacen("\"source\":\"ledger\"", "\"source\":\"nowhere\"", 1);
    for (content, line) in [(without_second, 3), (broken, 4), (dangling, 3)] {
        fs::write(&path, &content).unwrap();
        match open(&path) {
            Err(StoreError::Damaged { line: found, .. }) => assert_eq!(found, line),
            Err(other) => panic!("unexpected error {other}"),
            Ok(_) => panic!("damage in line {line} went unnoticed"),
        }
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
    }
}

#[test]
fn foreign_and_newer_files_are_left_alone() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    for content in ["", "hello\n", "{\"format\":\"other\",\"version\":1}\n"] {
        fs::write(&path, content).unwrap();
        assert!(matches!(open(&path), Err(StoreError::NotADatabase)));
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
    }
    fs::write(&path, "{\"format\":\"ivory-history\",\"version\":2}\n").unwrap();
    assert!(matches!(
        open(&path),
        Err(StoreError::UnsupportedVersion(2))
    ));
    assert!(matches!(
        Store::<Value>::create(&path),
        Err(StoreError::Io(_))
    ));
}

#[test]
fn a_rejected_commit_leaves_the_file_unchanged() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    fill(&path);
    let before = fs::read(&path).unwrap();
    let mut store = open(&path).unwrap();
    let again = cases::all().remove(0).records;
    assert!(matches!(
        store.commit("", again),
        Err(StoreError::Rejected { position: 0, .. })
    ));
    assert!(matches!(
        store.commit("", vec![]),
        Err(StoreError::EmptyCommit)
    ));
    drop(store);
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn a_database_is_open_only_once() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let first = Store::<Value>::create(&path).unwrap();
    assert!(matches!(open(&path), Err(StoreError::Locked)));
    drop(first);
    assert!(open(&path).is_ok());
}
