//! Durable storage as an append-only log.
//!
//! The first line names the format. Every further line is one commit, so a
//! commit is stored completely or not at all. A last line without its line break
//! is a write that was interrupted before it was acknowledged, and is dropped on
//! opening. Damage anywhere else is an error.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::record::Record;
use crate::state::{Invalid, State};

const FORMAT: &str = "ivory-history";
const VERSION: u32 = 2;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    format: String,
    version: u32,
}

/// Records added together. Revisions count from 1; revision 0 is empty.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    pub revision: usize,
    pub note: String,
    pub records: Vec<Record>,
}

#[derive(Debug)]
pub enum StoreError {
    Io(io::Error),
    /// Another process has the file open.
    Locked,
    NotADatabase,
    UnsupportedVersion(u32),
    Damaged {
        line: usize,
        reason: String,
    },
    EmptyCommit,
    Rejected {
        position: usize,
        reason: Invalid,
    },
    /// An earlier write failed and could not be undone. Reopen the file.
    Unwritable,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "file access failed: {error}"),
            Self::Locked => write!(f, "the database is open elsewhere"),
            Self::NotADatabase => write!(f, "the file is not an {FORMAT} database"),
            Self::UnsupportedVersion(version) => {
                write!(
                    f,
                    "format version {version} is not supported, expected {VERSION}"
                )
            }
            Self::Damaged { line, reason } => write!(f, "line {line} is damaged: {reason}"),
            Self::EmptyCommit => write!(f, "a commit needs at least one record"),
            Self::Rejected { position, reason } => write!(f, "record {position}: {reason}"),
            Self::Unwritable => write!(f, "an earlier write failed, reopen the database"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

pub struct Store {
    file: Option<File>,
    commits: Vec<Commit>,
    state: State,
    unwritable: bool,
    dropped_incomplete_commit: bool,
}

impl Store {
    pub fn in_memory() -> Self {
        Self {
            file: None,
            commits: Vec::new(),
            state: State::default(),
            unwritable: false,
            dropped_incomplete_commit: false,
        }
    }

    /// Creates a new database. An existing file is left untouched.
    pub fn create(path: &Path) -> Result<Self, StoreError> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;
        lock(&file)?;
        let header = Header {
            format: FORMAT.into(),
            version: VERSION,
        };
        file.write_all(line(&header)?.as_bytes())?;
        file.sync_all()?;
        Ok(Self {
            file: Some(file),
            ..Self::in_memory()
        })
    }

    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        lock(&file)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let complete = bytes
            .iter()
            .rposition(|byte| *byte == b'\n')
            .map_or(0, |at| at + 1);

        let mut lines = bytes[..complete].split_inclusive(|byte| *byte == b'\n');
        let header: Header = lines
            .next()
            .and_then(|first| serde_json::from_slice(first).ok())
            .ok_or(StoreError::NotADatabase)?;
        if header.format != FORMAT {
            return Err(StoreError::NotADatabase);
        }
        if header.version != VERSION {
            return Err(StoreError::UnsupportedVersion(header.version));
        }
        let mut store = Self::in_memory();
        for (index, bytes) in lines.enumerate() {
            let damaged = |reason: String| StoreError::Damaged {
                line: index + 2,
                reason,
            };
            let commit: Commit =
                serde_json::from_slice(bytes).map_err(|error| damaged(error.to_string()))?;
            if commit.revision != store.revision() + 1 {
                return Err(damaged(format!("unexpected revision {}", commit.revision)));
            }
            store.state = store
                .checked(&commit.records)
                .map_err(|e| damaged(e.to_string()))?;
            store.commits.push(commit);
        }
        if complete < bytes.len() {
            file.set_len(complete as u64)?;
            file.sync_all()?;
            store.dropped_incomplete_commit = true;
        }
        file.seek(SeekFrom::End(0))?;
        store.file = Some(file);
        Ok(store)
    }

    /// Adds all records or none, and returns the new revision once it is stored.
    pub fn commit(&mut self, note: &str, records: Vec<Record>) -> Result<usize, StoreError> {
        if self.unwritable {
            return Err(StoreError::Unwritable);
        }
        let state = self.checked(&records)?;
        let commit = Commit {
            revision: self.revision() + 1,
            note: note.into(),
            records,
        };
        if let Some(file) = &mut self.file {
            let text = line(&commit)?;
            // What cannot be read back must not count as stored.
            serde_json::from_str::<Commit>(&text).map_err(io::Error::from)?;
            let start = file.stream_position()?;
            if let Err(error) = file
                .write_all(text.as_bytes())
                .and_then(|()| file.sync_all())
            {
                let undone = file
                    .set_len(start)
                    .and_then(|()| file.seek(SeekFrom::Start(start)));
                self.unwritable = undone.is_err();
                return Err(error.into());
            }
        }
        self.state = state;
        self.commits.push(commit);
        Ok(self.revision())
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

    /// Whether opening found and removed a commit that was never acknowledged.
    pub fn dropped_incomplete_commit(&self) -> bool {
        self.dropped_incomplete_commit
    }
}

fn lock(file: &File) -> Result<(), StoreError> {
    file.try_lock().map_err(|error| match error {
        std::fs::TryLockError::WouldBlock => StoreError::Locked,
        std::fs::TryLockError::Error(error) => StoreError::Io(error),
    })
}

fn line<T: Serialize>(value: &T) -> Result<String, StoreError> {
    let mut text = serde_json::to_string(value).map_err(io::Error::from)?;
    text.push('\n');
    Ok(text)
}
