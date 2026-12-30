//! The database: a log of commits and the state that follows from them.

use std::fmt;
use std::io;
use std::path::Path;

use crate::codec::Names;
use crate::log::{self, Disk, Frame, Log};
use crate::record::Record;
use crate::script;
use crate::state::{Invalid, RecordLocation, State};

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
    /// Another program has the file open.
    Locked,
    NotADatabase,
    /// Creating the file was interrupted before anything could be stored in it.
    Unfinished,
    UnsupportedVersion(u64),
    Damaged(String),
    /// The file could not be written, so the commit may or may not be stored.
    Uncertain(io::Error),
    /// An earlier commit ended with an uncertain outcome.
    Reopen,
    EmptyCommit,
    TooLarge,
    Rejected {
        position: usize,
        reason: Invalid,
    },
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "file access failed: {error}"),
            Self::Locked => write!(f, "the database is open elsewhere"),
            Self::NotADatabase => write!(f, "the file is not an Ivory KLEIO database"),
            Self::Unfinished => write!(
                f,
                "the file ends before its first commit. Either creating it was interrupted, or \
                 it was cut off"
            ),
            Self::UnsupportedVersion(version) => write!(
                f,
                "format version {version} is not supported, expected {}",
                log::VERSION
            ),
            Self::Damaged(reason) => write!(f, "the database is damaged: {reason}"),
            Self::Uncertain(error) => write!(
                f,
                "writing failed: {error}. The commit may or may not be stored. Open the \
                 database again and look at the last revision"
            ),
            Self::Reopen => write!(
                f,
                "an earlier commit had an uncertain outcome, so the database has to be opened \
                 again first"
            ),
            Self::EmptyCommit => write!(f, "a commit needs at least one record"),
            Self::TooLarge => write!(f, "the commit is too large"),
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

pub struct Store {
    log: Option<Log>,
    names: Names,
    commits: Vec<Commit>,
    state: State,
}

impl Store {
    pub fn in_memory() -> Self {
        Self {
            log: None,
            names: Names::default(),
            commits: Vec::new(),
            state: State::default(),
        }
    }

    /// Creates a new database. An existing file is left untouched.
    pub fn create(path: &Path) -> Result<Self, StoreError> {
        let store = Self::create_on(Box::new(log::locked(path, true)?))?;
        log::sync_folder(path)?;
        Ok(store)
    }

    pub fn open(path: &Path) -> Result<Self, StoreError> {
        let store = Self::open_on(Box::new(log::locked(path, false)?))?;
        // Creating it may have been interrupted before its name was durable.
        if store.revision() == 0 {
            log::sync_folder(path)?;
        }
        Ok(store)
    }

    pub fn create_on(disk: Box<dyn Disk>) -> Result<Self, StoreError> {
        Ok(Self {
            log: Some(Log::create(disk)?),
            ..Self::in_memory()
        })
    }

    pub fn open_on(disk: Box<dyn Disk>) -> Result<Self, StoreError> {
        let mut store = Self::in_memory();
        store.log = Some(Log::open(disk, |frame| store.take(frame))?);
        Ok(store)
    }

    fn take(&mut self, frame: Frame) -> Result<(), String> {
        let decoded = self.names.decode(frame.body, frame.names, frame.records);
        let (note, records, names) = decoded?;
        // If a record is refused, the whole store is given up, so no copy is needed.
        let revision = self.revision() + 1;
        apply(&mut self.state, revision, &records).map_err(|error| error.to_string())?;
        self.names.add(names);
        self.commits.push(Commit {
            revision,
            note,
            records,
        });
        Ok(())
    }

    /// Adds all records or none, and returns the new revision once it is stored.
    pub fn commit(&mut self, note: &str, records: Vec<Record>) -> Result<usize, StoreError> {
        let stored = self.store(note, &records);
        if stored.is_err() {
            // The state may contain some of the records. It is rare that a commit is
            // refused, so building it again costs less than copying it every time.
            self.state = built(&self.commits);
        } else {
            self.commits.push(Commit {
                revision: self.revision() + 1,
                note: note.into(),
                records,
            });
        }
        stored
    }

    fn store(&mut self, note: &str, records: &[Record]) -> Result<usize, StoreError> {
        let revision = self.revision() + 1;
        apply(&mut self.state, revision, records)?;
        script::check_notation(note, records)?;
        if let Some(log) = &mut self.log {
            let body = self.names.encode(note, records);
            log.append(Frame {
                names: count(body.names.len())?,
                records: count(records.len())?,
                body: &body.bytes,
            })?;
            self.names.add(body.names);
        }
        Ok(revision)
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

    /// Whether opening found the last commit although the header that names it could
    /// not be read. That is what a crash while a commit was being confirmed leaves.
    pub fn recovered(&self) -> bool {
        self.log.as_ref().is_some_and(Log::recovered)
    }

    /// The database as it was at an earlier revision, or `None` if there was none.
    pub fn at(&self, revision: usize) -> Option<State> {
        self.commits.get(..revision).map(built)
    }
}

fn built(commits: &[Commit]) -> State {
    let mut state = State::default();
    for commit in commits {
        commit.replay(&mut state);
    }
    state
}

impl Commit {
    pub(crate) fn replay(&self, state: &mut State) {
        apply(state, self.revision, &self.records).expect("committed records were checked");
    }
}

fn apply(state: &mut State, revision: usize, records: &[Record]) -> Result<(), StoreError> {
    if records.is_empty() {
        return Err(StoreError::EmptyCommit);
    }
    for (position, record) in records.iter().enumerate() {
        state
            .apply(record.clone(), RecordLocation { revision, position })
            .map_err(|reason| StoreError::Rejected { position, reason })?;
    }
    Ok(())
}

fn count(number: usize) -> Result<u32, StoreError> {
    u32::try_from(number).map_err(|_| StoreError::TooLarge)
}
