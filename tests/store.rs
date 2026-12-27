//! What is stored comes back unchanged, from the file and from the notation.

mod random;

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

use ivory_kleio::codec::Names;
use ivory_kleio::log::{Disk, Frame, Log};
use ivory_kleio::record::{Id, Record};
use ivory_kleio::script;
use ivory_kleio::store::{Commit, Store, StoreError};
use random::Dice;
use tempfile::tempdir;

/// The largest of the basic cases contains every kind of record.
const CASE: &str = include_str!("../cases/basic-persons.ivory");

/// A file in memory that several logs can open one after the other.
#[derive(Clone, Default)]
struct Memory(Rc<RefCell<Vec<u8>>>);

impl Disk for Memory {
    fn length(&self) -> io::Result<u64> {
        Ok(self.0.borrow().len() as u64)
    }

    fn read_at(&self, at: u64, into: &mut [u8]) -> io::Result<()> {
        let at = at as usize;
        into.copy_from_slice(&self.0.borrow()[at..at + into.len()]);
        Ok(())
    }

    fn write_at(&mut self, at: u64, bytes: &[u8]) -> io::Result<()> {
        let (at, mut content) = (at as usize, self.0.borrow_mut());
        let length = content.len().max(at + bytes.len());
        content.resize(length, 0);
        content[at..at + bytes.len()].copy_from_slice(bytes);
        Ok(())
    }

    fn sync(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn commits(text: &str) -> Vec<Commit> {
    let mut store = Store::in_memory();
    script::parse(text).unwrap().store(&mut store).unwrap();
    store.commits().to_vec()
}

fn records(id: &str) -> Vec<Record> {
    commits(&format!("agent {id} person \"Ä\"\ncommit \"x\"\n"))[0]
        .records
        .clone()
}

fn fill(path: &Path) -> Vec<Commit> {
    let mut store = Store::create(path).unwrap();
    script::parse(CASE).unwrap().store(&mut store).unwrap();
    store.commits().to_vec()
}

/// The answers of a case follow from the state alone, so an equal state gives equal
/// answers.
#[test]
fn every_case_comes_back_from_the_file_and_from_the_notation() {
    let folder = tempdir().unwrap();
    let mut count = 0;
    for entry in fs::read_dir("cases").unwrap() {
        let case = entry.unwrap().path();
        let text = fs::read_to_string(&case).unwrap();
        let written = commits(&text);
        let path = folder.path().join(case.file_name().unwrap());
        let mut store = Store::create(&path).unwrap();
        script::parse(&text).unwrap().store(&mut store).unwrap();
        let state = store.state().clone();
        drop(store);
        let store = Store::open(&path).unwrap();
        assert_eq!(store.commits(), written, "{case:?}");
        assert!(*store.state() == state && !store.recovered());
        for revision in 0..=store.revision() {
            assert!(store.at(revision).is_some());
        }
        assert!(store.at(store.revision() + 1).is_none());
        assert_eq!(commits(&script::write(&written)), written, "{case:?}");
        count += 1;
    }
    assert!(count > 10);
}

#[test]
fn random_records_come_back_from_the_file_and_from_the_notation() {
    let mut dice = Dice(99);
    let mut names = Names::default();
    for round in 0..3000 {
        let commit = Commit {
            revision: 1,
            note: format!("{round} \"\\"),
            records: (0..1 + dice.roll(4)).map(|_| dice.record()).collect(),
        };
        let body = names.encode(&commit.note, &commit.records);
        let count = body.names.len() as u32;
        let (note, records, new) = names
            .decode(&body.bytes, count, commit.records.len() as u32)
            .unwrap();
        assert_eq!((&note, &records), (&commit.note, &commit.records));
        // A name that is known already is not defined again.
        if round % 10 == 0 {
            names.add(new);
        }
        let text = script::write(std::slice::from_ref(&commit));
        let read = script::parse(&text).unwrap_or_else(|error| panic!("{error}\n{text}"));
        assert_eq!(read.commits, [(commit.note, commit.records)], "{text}");
    }
}

/// The commits as they stand in a file, with the numbers of names and records.
fn bodies_of(commits: &[Commit]) -> Vec<(u32, u32, Vec<u8>)> {
    let mut names = Names::default();
    let body = |commit: &Commit| {
        let body = names.encode(&commit.note, &commit.records);
        let count = body.names.len() as u32;
        names.add(body.names);
        (count, commit.records.len() as u32, body.bytes)
    };
    commits.iter().map(body).collect()
}

/// Changed content with right checksums, as a faulty or hostile program could write
/// it. It is refused or means something, and never ends the program.
#[test]
fn no_content_of_a_commit_ends_the_program() {
    let commits = commits(CASE);
    let bodies = bodies_of(&commits);
    let mut dice = Dice(5);
    let (mut refused, mut opened) = (0, 0);
    let mut open = |changed: &[(u32, u32, Vec<u8>)]| {
        let file = Memory::default();
        let mut log = Log::create(Box::new(file.clone())).unwrap();
        for (names, records, body) in changed {
            let (names, records) = (*names, *records);
            log.append(Frame {
                names,
                records,
                body,
            })
            .unwrap();
        }
        match Store::open_on(Box::new(file)) {
            // There is one form for each content, so what is accepted is unchanged.
            Ok(store) => {
                assert_eq!(bodies_of(store.commits()), changed);
                opened += 1;
            }
            Err(StoreError::Damaged(_)) => refused += 1,
            Err(other) => panic!("{other}"),
        }
    };
    open(&bodies);
    for _ in 0..6000 {
        let mut changed = bodies.clone();
        let which = dice.roll(changed.len());
        let (names, records, body) = &mut changed[which];
        for _ in 0..1 + dice.roll(3) {
            let at = dice.roll(body.len());
            match dice.roll(6) {
                0 => body[at] = dice.roll(256) as u8,
                1 => body[at] ^= 1 << dice.roll(8),
                2 => body.truncate(at.max(1)),
                3 => body.splice(at..at, [0xFF; 9]).for_each(drop),
                4 => *names = dice.roll(1 << 31) as u32,
                _ => *records = dice.roll(1 << 31) as u32,
            }
        }
        open(&changed);
    }
    assert!(opened > 1 && refused > 1000, "{opened} {refused}");
}

#[test]
fn foreign_and_newer_files_are_left_alone() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    for content in ["", "hello\n", "SQLite format 3\0", &"text ".repeat(4000)] {
        fs::write(&path, content).unwrap();
        assert!(matches!(Store::open(&path), Err(StoreError::NotADatabase)));
        assert_eq!(fs::read_to_string(&path).unwrap(), content);
    }
    assert!(matches!(Store::create(&path), Err(StoreError::Io(_))));
    assert!(Store::open(&folder.path().join("missing")).is_err());
    assert!(!folder.path().join("missing").exists());
}

#[test]
fn the_state_is_what_the_commits_say_after_every_commit_and_refusal() {
    for entry in fs::read_dir("cases").unwrap() {
        let case = entry.unwrap().path();
        let mut store = Store::in_memory();
        for commit in commits(&fs::read_to_string(&case).unwrap()) {
            store.commit(&commit.note, commit.records.clone()).unwrap();
            assert!(store.at(store.revision()).as_ref() == Some(store.state()));
            let known = store.commits()[0].records.clone();
            let mixed = [records("fresh"), known].concat();
            assert!(store.commit("", mixed).is_err());
            assert!(store.at(store.revision()).as_ref() == Some(store.state()));
        }
    }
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
    let mut store = Store::open(&path).unwrap();
    assert_eq!(
        store.commit("", records("fresh")).unwrap(),
        commits.len() + 1
    );
    drop(store);
    assert_eq!(Store::open(&path).unwrap().revision(), commits.len() + 1);
}

/// Everything stored can be exported, so what the notation cannot say is refused.
#[test]
fn what_cannot_be_written_is_not_stored() {
    let mut store = Store::in_memory();
    for name in ["two words", "3rd", "a\"b", "a,b", "a#b", ""] {
        let mut wrong = records("A");
        let Record::Agent(agent) = &mut wrong[0] else {
            unreachable!()
        };
        agent.id = Id::from(name);
        let two = [records("first"), wrong].concat();
        let error = store.commit("", two).unwrap_err();
        assert!(
            matches!(error, StoreError::Rejected { position: 1, .. }),
            "{name:?}: {error}"
        );
    }
    store.commit("\"#\\\n", records("A")).unwrap();
}

#[test]
fn a_database_is_open_only_once() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("db");
    let first = Store::create(&path).unwrap();
    assert!(matches!(Store::open(&path), Err(StoreError::Locked)));
    // Another program is kept out in the same way.
    let other = Command::new(env!("CARGO_BIN_EXE_ivory"))
        .arg("verify")
        .arg(&path)
        .output()
        .unwrap();
    assert!(!other.status.success());
    assert!(String::from_utf8_lossy(&other.stderr).contains("open elsewhere"));
    drop(first);
    assert!(Store::open(&path).is_ok());
}

/// The reader of the file accepts only so many levels. Whatever a record may
/// contain has to stay within them, or a stored database could not be opened.
#[test]
fn the_most_deeply_nested_record_can_be_read_again() {
    let folder = tempdir().unwrap();
    let sum = |levels: usize| vec!["1"; levels + 1].join(" + ");
    let nested = |levels: usize, counts: usize| {
        let mut inner = format!("?x p 1, ?n := {}", sum(levels - counts));
        for level in 0..counts {
            inner = format!("?x p 1, ?c{level} := count ?x of ({inner})");
        }
        format!(
            "on 2026-12-27\nagent A person \"A\"\nclaim R by A assumed because \"g\"\n  \
             ?x q {} if {inner}\ncommit \"x\"\n",
            sum(levels)
        )
    };
    let store = |name: &str, levels: usize, counts: usize| {
        let path = folder.path().join(name);
        let mut store = Store::create(&path).unwrap();
        let text = nested(levels, counts);
        let stored = script::parse(&text).unwrap().store(&mut store);
        drop(store);
        (stored, Store::open(&path).unwrap().revision())
    };
    for counts in [0, 16, 32] {
        let (stored, revision) = store(&format!("deepest{counts}"), 32, counts);
        stored.unwrap();
        assert_eq!(revision, 1);
    }
    let (refused, revision) = store("too-deep", 33, 16);
    assert!(refused.unwrap_err().to_string().contains("too deeply"));
    assert_eq!(revision, 0);
}
