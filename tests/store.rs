//! Durability: what was committed is there after reopening, what was not is not.

use std::fs;
use std::path::Path;

use ivory_kleio::record::Record;
use ivory_kleio::script;
use ivory_kleio::store::{Commit, Store, StoreError};
use tempfile::tempdir;

/// The largest of the basic cases contains every kind of record.
const CASE: &str = include_str!("../cases/basic-persons.ivory");

fn records(id: &str) -> Vec<Record> {
    let text = format!("agent {id} person \"Ä\"\ncommit \"x\"\n");
    let mut store = Store::in_memory();
    script::parse(&text).unwrap().store(&mut store).unwrap();
    store.commits()[0].records.clone()
}

fn fill(path: &Path) -> Vec<Commit> {
    let mut store = Store::create(path).unwrap();
    script::parse(CASE).unwrap().store(&mut store).unwrap();
    store.commits().to_vec()
}

#[test]
fn everything_survives_closing_and_opening() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let commits = fill(&path);
    let store = Store::open(&path).unwrap();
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
    let mut store = Store::create(&path).unwrap();
    let mut ends = vec![fs::metadata(&path).unwrap().len() as usize];
    for id in ["one", "two"] {
        store.commit("ü", records(id)).unwrap();
        ends.push(fs::metadata(&path).unwrap().len() as usize);
    }
    drop(store);
    let bytes = fs::read(&path).unwrap();
    for length in ends[0]..=bytes.len() {
        fs::write(&path, &bytes[..length]).unwrap();
        let mut store = Store::open(&path).unwrap();
        let complete = ends.iter().filter(|end| **end <= length).count() - 1;
        assert_eq!(store.revision(), complete, "length {length}");
        assert_eq!(store.dropped_incomplete_commit(), !ends.contains(&length));
        store.commit("after", records("three")).unwrap();
        drop(store);
        assert_eq!(Store::open(&path).unwrap().revision(), complete + 1);
    }
}

#[test]
fn damage_is_reported_and_not_repaired() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    fill(&path);
    let text = fs::read_to_string(&path).unwrap();
    let lines: Vec<_> = text.split_inclusive('\n').collect();
    let without_first = [&lines[..1], &lines[2..]].concat().concat();
    let broken = text.replacen("\"revision\":2", "\"revision\":x", 1);
    let dangling = text.replacen("\"source\":\"guild\"", "\"source\":\"nowhere\"", 1);
    let blank = format!("{}\n{}", lines[0], lines[1..].concat());
    for (content, line) in [(without_first, 2), (broken, 3), (dangling, 2), (blank, 2)] {
        assert_ne!(content, text);
        fs::write(&path, &content).unwrap();
        match Store::open(&path) {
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
    for content in ["", "hello\n", "{\"format\":\"other\",\"version\":2}\n"] {
        fs::write(&path, content).unwrap();
        assert!(matches!(Store::open(&path), Err(StoreError::NotADatabase)));
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
    }
    for version in [1, 3] {
        fs::write(
            &path,
            format!("{{\"format\":\"ivory-history\",\"version\":{version}}}\n"),
        )
        .unwrap();
        assert!(
            matches!(Store::open(&path), Err(StoreError::UnsupportedVersion(found)) if found == version)
        );
    }
    assert!(matches!(Store::create(&path), Err(StoreError::Io(_))));
}

#[test]
fn a_rejected_commit_leaves_the_file_unchanged() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let commits = fill(&path);
    let before = fs::read(&path).unwrap();
    let mut store = Store::open(&path).unwrap();
    // The first record is new and valid, the second exists already.
    let mixed = [records("fresh"), commits[0].records.clone()].concat();
    assert!(matches!(
        store.commit("", mixed),
        Err(StoreError::Rejected {
            position: 1 | 2,
            ..
        })
    ));
    assert!(matches!(
        store.commit("", vec![]),
        Err(StoreError::EmptyCommit)
    ));
    assert!(!store.state().contains(&"fresh".into()));
    drop(store);
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn a_database_is_open_only_once() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let first = Store::create(&path).unwrap();
    assert!(matches!(Store::open(&path), Err(StoreError::Locked)));
    drop(first);
    assert!(Store::open(&path).is_ok());
}

/// The reader of the file accepts only so many levels. Whatever a record may
/// contain has to stay within them, or a stored database could not be opened.
#[test]
fn the_most_deeply_nested_record_can_be_read_again() {
    let folder = tempdir().unwrap();
    let sum = |levels: usize| vec!["1"; levels + 1].join(" + ");
    let nested = |levels: usize| {
        let mut inner = format!("?x p 1, ?n := {}", sum(levels - levels / 2));
        for level in 0..levels / 2 {
            inner = format!("?x p 1, ?c{level} := count ?x of ({inner})");
        }
        format!(
            "on 2026-12-27\nagent A person \"A\"\nclaim R by A assumed because \"g\"\n  \
             ?x q {} if {inner}\ncommit \"x\"\n",
            sum(levels)
        )
    };
    let store = |name: &str, levels: usize| {
        let path = folder.path().join(name);
        let mut store = Store::create(&path).unwrap();
        let stored = script::parse(&nested(levels)).unwrap().store(&mut store);
        drop(store);
        (stored, Store::open(&path).unwrap().revision())
    };
    let (stored, revision) = store("deepest", 32);
    stored.unwrap();
    assert_eq!(revision, 1);
    let (refused, revision) = store("too-deep", 33);
    assert!(refused.unwrap_err().to_string().contains("too deeply"));
    assert_eq!(revision, 0);
}
