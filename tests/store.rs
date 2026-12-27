//! Durability: what was committed is there after reopening, what was not is not.

use std::fs;
use std::path::Path;

use ivory_kleio::record::Record;
use ivory_kleio::script;
use ivory_kleio::store::{Commit, Store, StoreError};
use rusqlite::Connection;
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
    assert_eq!(store.at(store.revision()).as_ref(), Some(store.state()));
    assert!(store.at(store.revision() + 1).is_none());
}

/// What a crash in the middle of a commit leaves behind: some new pages in the
/// file, and the old ones in the journal beside it.
#[test]
fn an_interrupted_commit_is_undone() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let commits = fill(&path);
    let before = fs::read(&path).unwrap();

    let mut file = Connection::open(&path).unwrap();
    // Without this the pages would stay in memory until the commit.
    file.pragma_update(None, "cache_size", 1).unwrap();
    let transaction = file.transaction().unwrap();
    transaction
        .execute("INSERT INTO revision VALUES (3, 'unfinished')", ())
        .unwrap();
    for _ in 0..500 {
        transaction
            .execute(
                "INSERT INTO record (revision, content) SELECT 3, content FROM record WHERE position = 1",
                (),
            )
            .unwrap();
    }
    let crashed = folder.path().join("crashed");
    fs::copy(&path, &crashed).unwrap();
    fs::copy(
        folder.path().join("db-journal"),
        folder.path().join("crashed-journal"),
    )
    .unwrap();
    drop(transaction);
    drop(file);

    assert_ne!(fs::read(&crashed).unwrap(), before, "nothing was written");
    let mut store = Store::open(&crashed).unwrap();
    assert_eq!(store.commits(), commits);
    store.commit("after", records("three")).unwrap();
    drop(store);
    assert_eq!(Store::open(&crashed).unwrap().revision(), 3);
}

#[test]
fn a_commit_that_fails_half_way_leaves_nothing() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let commits = fill(&path);
    change(
        &path,
        "CREATE TRIGGER full BEFORE INSERT ON record WHEN NEW.content LIKE '%second%'
         BEGIN SELECT RAISE(ABORT, 'disk full'); END",
    );
    let mut store = Store::open(&path).unwrap();
    let two = [records("first"), records("second")].concat();
    assert!(matches!(
        store.commit("", two),
        Err(StoreError::Database(_))
    ));
    assert_eq!(store.commits(), commits);
    assert!(!store.state().contains(&"first".into()));
    // The same record can be added afterwards, so no part of it was kept.
    assert_eq!(store.commit("", records("first")).unwrap(), 3);
    drop(store);
    assert_eq!(Store::open(&path).unwrap().revision(), 3);
}

/// Changes the file as another program could.
fn change(path: &Path, sql: &str) {
    let file = Connection::open(path).unwrap();
    file.execute_batch(sql).unwrap();
}

#[test]
fn damage_is_reported_and_not_repaired() {
    const UNLOCK: &str = "DROP TRIGGER revision_unchanged; DROP TRIGGER revision_kept;
        DROP TRIGGER record_unchanged; DROP TRIGGER record_kept;
        PRAGMA foreign_keys = OFF; PRAGMA ignore_check_constraints = ON;";
    let folder = tempdir().unwrap();
    for (number, (sql, reason)) in [
        (
            "UPDATE revision SET number = 7 WHERE number = 2;
             UPDATE record SET revision = 7 WHERE revision = 2",
            "revision 7: expected 2",
        ),
        (
            "DELETE FROM revision WHERE number = 2",
            "records without a revision",
        ),
        (
            "DELETE FROM record WHERE revision = 2",
            "revision 2: a commit needs at least one record",
        ),
        ("UPDATE record SET content = 'x' WHERE position = 3", "CHECK"),
        (
            "UPDATE record SET content = '{\"agent\":{}}' WHERE position = 3",
            "revision 1: missing field",
        ),
        (
            "UPDATE record SET content = replace(content, '\"source\":\"guild\"', '\"source\":\"nowhere\"')",
            "revision 1: record",
        ),
        ("DROP TABLE record", "no such table"),
    ]
    .into_iter()
    .enumerate()
    {
        let path = folder.path().join(format!("db{number}"));
        fill(&path);
        change(&path, &format!("{UNLOCK}{sql}"));
        let before = fs::read(&path).unwrap();
        let error = Store::open(&path).err().expect(sql).to_string();
        assert!(error.contains(reason), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    // SQLite keeps no checksums, so a changed letter in a wording is not noticed.
    // Whatever breaks the structure or the text is.
    let path = folder.path().join("overwritten");
    fill(&path);
    let intact = fs::read(&path).unwrap();
    for start in (0..intact.len()).step_by(4096) {
        let mut bytes = intact.clone();
        bytes[start..start + 4096].fill(0xAA);
        fs::write(&path, &bytes).unwrap();
        assert!(Store::open(&path).is_err(), "page at {start}");
        assert_eq!(fs::read(&path).unwrap(), bytes);
    }
    // The wording can also stand in space that is no longer used, so every copy changes.
    let mut bytes = intact;
    let wording = "zuletzt genannt".as_bytes();
    let copies: Vec<usize> = (0..bytes.len() - wording.len())
        .filter(|at| bytes[*at..].starts_with(wording))
        .collect();
    assert!(!copies.is_empty());
    copies.iter().for_each(|at| bytes[*at] = 0xFF);
    fs::write(&path, &bytes).unwrap();
    assert!(matches!(Store::open(&path), Err(StoreError::Damaged(_))));
}

#[test]
fn other_programs_can_read_but_not_change_the_past() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    fill(&path);
    let file = Connection::open(&path).unwrap();
    for sql in [
        "UPDATE record SET content = '{}'",
        "DELETE FROM record",
        "UPDATE revision SET note = ''",
        "DELETE FROM revision",
    ] {
        let error = file.execute(sql, ()).unwrap_err().to_string();
        assert!(error.contains("are never"), "{error}");
    }
    let grounds: String = file
        .query_row(
            "SELECT content ->> '$.interpretation.grounds' FROM record
             WHERE content ->> '$.interpretation.id' = 'Death1702'",
            (),
            |row| row.get(0),
        )
        .unwrap();
    assert!(grounds.contains("not mentioned after 1702"), "{grounds}");
}

#[test]
fn foreign_and_newer_files_are_left_alone() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    for content in [
        "",
        "hello\n",
        "{\"format\":\"ivory-history\",\"version\":2}\n",
    ] {
        fs::write(&path, content).unwrap();
        assert!(matches!(Store::open(&path), Err(StoreError::NotADatabase)));
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
    }
    assert!(matches!(Store::create(&path), Err(StoreError::Io(_))));
    assert!(Store::open(&folder.path().join("missing")).is_err());
    assert!(!folder.path().join("missing").exists());

    let other = folder.path().join("other");
    change(&other, "CREATE TABLE revision (number, note)");
    let before = fs::read(&other).unwrap();
    assert!(matches!(Store::open(&other), Err(StoreError::NotADatabase)));
    assert_eq!(fs::read(&other).unwrap(), before);

    let newer = folder.path().join("newer");
    fill(&newer);
    change(&newer, "PRAGMA user_version = 4");
    assert!(matches!(
        Store::open(&newer),
        Err(StoreError::UnsupportedVersion(4))
    ));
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
    let other = Connection::open(&path).unwrap();
    other.busy_timeout(std::time::Duration::ZERO).unwrap();
    assert!(
        other
            .execute("INSERT INTO revision VALUES (1, '')", ())
            .is_err()
    );
    drop(other);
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
