//! Durable storage in an SQLite file.
//!
//! Every commit is one transaction, so it is stored completely or not at all,
//! also if the program or the computer stops in between. SQLite takes care of
//! that and of keeping other programs out. This module keeps the order of the
//! revisions, and checks everything again on opening, because other programs can
//! write to the file too.

use std::fmt;
use std::fs::OpenOptions;
use std::io;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OpenFlags, Transaction, TransactionBehavior};

use crate::record::Record;
use crate::state::{Invalid, State};

const SCHEMA: &str = include_str!("schema.sql");
/// Marks the file as ours. The letters are "IVRY".
const APPLICATION: i32 = 0x4956_5259;
/// Versions 1 and 2 were text files.
const VERSION: i32 = 3;

/// Records added together. Revisions count from 1; revision 0 is empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Commit {
    pub revision: usize,
    pub note: String,
    pub records: Vec<Record>,
}

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    Database(rusqlite::Error),
    /// Another program has the file open.
    Locked,
    NotADatabase,
    UnsupportedVersion(i32),
    Damaged(String),
    EmptyCommit,
    Rejected {
        position: usize,
        reason: Invalid,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "file access failed: {error}"),
            Self::Database(error) => write!(f, "database access failed: {error}"),
            Self::Locked => write!(f, "the database is open elsewhere"),
            Self::NotADatabase => write!(f, "the file is not an Ivory KLEIO database"),
            Self::UnsupportedVersion(version) => {
                write!(
                    f,
                    "format version {version} is not supported, expected {VERSION}"
                )
            }
            Self::Damaged(reason) => write!(f, "the database is damaged: {reason}"),
            Self::EmptyCommit => write!(f, "a commit needs at least one record"),
            Self::Rejected { position, reason } => write!(f, "record {position}: {reason}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        use rusqlite::Error::{IntegralValueOutOfRange, Utf8Error};
        if matches!(error, Utf8Error(..) | IntegralValueOutOfRange(..)) {
            return Self::Damaged(error.to_string());
        }
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::Locked,
            Some(ErrorCode::NotADatabase) => Self::NotADatabase,
            Some(ErrorCode::DatabaseCorrupt) => Self::Damaged(error.to_string()),
            _ => Self::Database(error),
        }
    }
}

pub struct Store {
    file: Option<Connection>,
    commits: Vec<Commit>,
    state: State,
}

impl Store {
    pub fn in_memory() -> Self {
        Self {
            file: None,
            commits: Vec::new(),
            state: State::default(),
        }
    }

    /// Creates a new database. An existing file is left untouched.
    pub fn create(path: &Path) -> Result<Self, StoreError> {
        // SQLite would open an existing file instead of refusing it.
        OpenOptions::new().write(true).create_new(true).open(path)?;
        let mut file = connect(path)?;
        let transaction = exclusive(&mut file)?;
        transaction.pragma_update(None, "application_id", APPLICATION)?;
        transaction.pragma_update(None, "user_version", VERSION)?;
        transaction.execute_batch(SCHEMA)?;
        transaction.commit()?;
        Ok(Self {
            file: Some(file),
            ..Self::in_memory()
        })
    }

    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let mut file = connect(path)?;
        let mut store = Self::in_memory();
        let transaction = exclusive(&mut file)?;
        let number = |name| transaction.pragma_query_value(None, name, |row| row.get::<_, i32>(0));
        if number("application_id")? != APPLICATION {
            return Err(StoreError::NotADatabase);
        }
        let version = number("user_version")?;
        if version != VERSION {
            return Err(StoreError::UnsupportedVersion(version));
        }
        intact(&transaction)?;
        for (revision, note) in revisions(&transaction)? {
            let damaged =
                |reason: String| StoreError::Damaged(format!("revision {revision}: {reason}"));
            if revision != store.revision() + 1 {
                return Err(damaged(format!("expected {}", store.revision() + 1)));
            }
            let records = records(&transaction, revision)?
                .iter()
                .map(|content| serde_json::from_str(content))
                .collect::<Result<Vec<Record>, _>>()
                .map_err(|error| damaged(error.to_string()))?;
            store.state = store
                .checked(&records)
                .map_err(|error| damaged(error.to_string()))?;
            store.commits.push(Commit {
                revision,
                note,
                records,
            });
        }
        transaction.commit()?;
        store.file = Some(file);
        Ok(store)
    }

    /// Adds all records or none, and returns the new revision once it is stored.
    pub fn commit(&mut self, note: &str, records: Vec<Record>) -> Result<usize, StoreError> {
        let state = self.checked(&records)?;
        let revision = self.revision() + 1;
        if let Some(file) = &mut self.file {
            // Dropped without `commit`, the transaction is undone.
            let transaction = file.transaction()?;
            transaction.execute(
                "INSERT INTO revision (number, note) VALUES (?1, ?2)",
                (revision, note),
            )?;
            for record in &records {
                let content = serde_json::to_string(record).map_err(io::Error::from)?;
                // What cannot be read back must not count as stored.
                serde_json::from_str::<Record>(&content).map_err(io::Error::from)?;
                transaction.execute(
                    "INSERT INTO record (revision, content) VALUES (?1, ?2)",
                    (revision, content),
                )?;
            }
            transaction.commit()?;
        }
        self.state = state;
        self.commits.push(Commit {
            revision,
            note: note.into(),
            records,
        });
        Ok(revision)
    }

    // Copies the state for every commit. That keeps a rejected commit from
    // leaving traces and is fast enough for a prototype. Large collections need
    // an undo list or a persistent map here.
    fn checked(&self, records: &[Record]) -> Result<State, StoreError> {
        if records.is_empty() {
            return Err(StoreError::EmptyCommit);
        }
        let mut state = self.state.clone();
        for (position, record) in records.iter().enumerate() {
            state
                .apply(record.clone())
                .map_err(|reason| StoreError::Rejected { position, reason })?;
        }
        Ok(state)
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    pub fn revision(&self) -> usize {
        self.commits.len()
    }

    pub fn commits(&self) -> &[Commit] {
        &self.commits
    }

    /// The database as it was at an earlier revision, or `None` if there was none.
    pub fn at(&self, revision: usize) -> Option<State> {
        let mut state = State::default();
        for record in self
            .commits
            .get(..revision)?
            .iter()
            .flat_map(|commit| &commit.records)
        {
            state
                .apply(record.clone())
                .expect("committed records were checked");
        }
        Some(state)
    }
}

fn connect(path: &Path) -> Result<Connection, StoreError> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let file = Connection::open_with_flags(path, flags)?;
    file.busy_timeout(Duration::ZERO)?;
    // The records are also held in memory. If another program could add some in the
    // meantime, the two would no longer agree, so the lock is kept until closing.
    file.pragma_update(None, "locking_mode", "EXCLUSIVE")?;
    file.pragma_update(None, "synchronous", "EXTRA")?;
    file.pragma_update(None, "foreign_keys", true)?;
    // Nothing that a prepared file brings along may run with side effects.
    file.pragma_update(None, "trusted_schema", false)?;
    Ok(file)
}

fn exclusive(file: &mut Connection) -> Result<Transaction<'_>, StoreError> {
    Ok(file.transaction_with_behavior(TransactionBehavior::Exclusive)?)
}

fn intact(file: &Connection) -> Result<(), StoreError> {
    let found: String = file.pragma_query_value(None, "integrity_check", |row| row.get(0))?;
    if found != "ok" {
        return Err(StoreError::Damaged(found));
    }
    let lost = file.prepare("PRAGMA foreign_key_check")?.exists(())?;
    if lost {
        return Err(StoreError::Damaged("records without a revision".into()));
    }
    Ok(())
}

fn revisions(file: &Connection) -> rusqlite::Result<Vec<(usize, String)>> {
    file.prepare("SELECT number, note FROM revision ORDER BY number")?
        .query_map((), |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect()
}

fn records(file: &Connection, revision: usize) -> rusqlite::Result<Vec<String>> {
    file.prepare("SELECT content FROM record WHERE revision = ?1 ORDER BY position")?
        .query_map([revision], |row| row.get(0))?
        .collect()
}
