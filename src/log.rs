//! The file in which every commit lives, and how it survives a crash.
//!
//! The file consists of blocks. The first two hold one header each, and every
//! commit follows as one frame that fills whole blocks, so that a new commit never
//! touches what is already confirmed. A frame is synchronised before the header
//! that names it is written. `knowledge/engine-architecture.md` gives the reasons.
//!
//! This module knows nothing about records. A frame contains bytes.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::store::StoreError;

/// The place where a log is kept. The tests put a simulated disk here, which loses
/// what was not synchronised.
pub trait Disk {
    fn length(&self) -> io::Result<u64>;
    fn read_at(&self, at: u64, into: &mut [u8]) -> io::Result<()>;
    fn write_at(&mut self, at: u64, bytes: &[u8]) -> io::Result<()>;
    /// Returns once everything written is durable.
    fn sync(&mut self) -> io::Result<()>;
}

impl Disk for File {
    fn length(&self) -> io::Result<u64> {
        Ok(self.metadata()?.len())
    }

    fn read_at(&self, at: u64, into: &mut [u8]) -> io::Result<()> {
        let mut file = self;
        file.seek(SeekFrom::Start(at))?;
        file.read_exact(into)
    }

    fn write_at(&mut self, at: u64, bytes: &[u8]) -> io::Result<()> {
        self.seek(SeekFrom::Start(at))?;
        self.write_all(bytes)
    }

    fn sync(&mut self) -> io::Result<()> {
        self.sync_all()
    }
}

pub const VERSION: u32 = 4;
const BLOCK: u64 = 4096;
/// Where the first frame begins.
const START: u64 = 2 * BLOCK;
const HEADER_MARK: &[u8; 8] = b"IVORYKLE";
const FRAME_MARK: &[u8; 8] = b"IVRYFRAM";
const FRAME_HEAD: usize = 48;
const CHECKSUM: usize = 8;
/// The longest frame. A file can claim any length without having the content, so a
/// limit keeps opening it from filling the memory.
const LONGEST: u64 = 1 << 30;

/// One commit as it is stored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    pub names: u32,
    pub records: u32,
    pub body: &'a [u8],
}

/// The end of the log at one revision.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Mark {
    revision: u64,
    end: u64,
    /// The checksum of the last frame. Each frame repeats that of the one before.
    last: u64,
}

pub struct Log {
    disk: Box<dyn Disk>,
    newest: Mark,
    /// A write failed, so nobody knows what the file contains.
    uncertain: bool,
    recovered: bool,
}

/// Opens a file that no other program has open, and keeps others out until it is
/// closed.
pub fn locked(path: &Path, new: bool) -> Result<File, StoreError> {
    let mut options = OpenOptions::new();
    let file = options.read(true).write(true).create_new(new).open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => Err(StoreError::Locked),
        Err(TryLockError::Error(error)) => Err(error.into()),
    }
}

/// Makes the name of a new file durable. Windows offers no way to synchronise a
/// folder, so there the name is taken to become durable together with the file.
pub fn sync_folder(path: &Path) -> io::Result<()> {
    if cfg!(unix) {
        let folder = path.parent().filter(|one| !one.as_os_str().is_empty());
        File::open(folder.unwrap_or(Path::new(".")))?.sync_all()?;
    }
    Ok(())
}

impl Log {
    /// Writes an empty log. Before this has succeeded, the file is no database.
    pub fn create(mut disk: Box<dyn Disk>) -> Result<Self, StoreError> {
        let empty = Mark {
            end: START,
            ..Mark::default()
        };
        disk.write_at(0, &[empty.header(), empty.header()].concat())?;
        disk.sync()?;
        Ok(Self {
            disk,
            newest: empty,
            uncertain: false,
            recovered: false,
        })
    }

    /// Reads all frames in order. Whatever contradicts the order of writing cannot
    /// come from a crash and is reported as damage, and the file stays as it is.
    ///
    /// After a failed synchronisation, a system can show a header that never reached
    /// the disk. The newest header is therefore written again before the log says
    /// which commits there are, so that none of them can disappear afterwards.
    pub fn open(
        mut disk: Box<dyn Disk>,
        mut take: impl FnMut(Frame) -> Result<(), String>,
    ) -> Result<Self, StoreError> {
        let [first, second] = [read_header(&*disk, 0)?, read_header(&*disk, 1)?];
        let damaged = |reason: String| Err(StoreError::Damaged(reason));
        let (newest, older) = match (first, second) {
            (Slot::Other(version), _) | (_, Slot::Other(version)) => {
                return Err(StoreError::UnsupportedVersion(version));
            }
            (Slot::Foreign, Slot::Foreign) => return Err(StoreError::NotADatabase),
            (Slot::Valid(a), Slot::Valid(b)) if a.revision > b.revision => (a, Some(b)),
            (Slot::Valid(a), Slot::Valid(b)) => (b, Some(a)),
            (Slot::Valid(one), _) | (_, Slot::Valid(one)) => (one, None),
            _ if disk.length()? <= START => return Err(StoreError::Unfinished),
            _ => return damaged("neither header can be read".into()),
        };
        let mut at = Mark {
            end: START,
            ..Mark::default()
        };
        let mut before = at;
        while at.revision < newest.revision {
            before = at;
            at = match read_frame(&*disk, at, &mut take) {
                Ok(next) => next,
                Err(Unread::Io(error)) => return Err(error.into()),
                Err(Unread::Invalid(reason)) => {
                    return damaged(format!("revision {}: {reason}", at.revision + 1));
                }
            };
        }
        if at != newest || older.is_some_and(|older| older != before) {
            return damaged("a header does not fit the commits".into());
        }
        // Its frame was synchronised before a header was overwritten. So if one
        // cannot be read, there has to be a frame that it was going to name.
        if older.is_none() {
            at = match read_frame(&*disk, at, &mut take) {
                Ok(next) => next,
                Err(Unread::Io(error)) => return Err(error.into()),
                Err(_) if disk.length()? <= START => return Err(StoreError::Unfinished),
                Err(Unread::Invalid(reason)) => {
                    return damaged(format!(
                        "a header cannot be read, and no commit explains it: {reason}"
                    ));
                }
            };
        }
        if at.revision == 0 {
            // Creating the file may have been interrupted, so neither is certain.
            disk.write_at(0, &[at.header(), at.header()].concat())?;
        } else {
            disk.write_at(at.slot() * BLOCK, &at.header())?;
        }
        disk.sync()?;
        Ok(Self {
            disk,
            newest: at,
            uncertain: false,
            recovered: older.is_none(),
        })
    }

    /// Adds a commit and returns once it is durable. If this fails, the commit may
    /// or may not have been stored, and the log has to be opened again.
    pub fn append(&mut self, frame: Frame) -> Result<(), StoreError> {
        if self.uncertain {
            return Err(StoreError::Reopen);
        }
        if (frame.body.len() + FRAME_HEAD + CHECKSUM) as u64 > LONGEST {
            return Err(StoreError::TooLarge);
        }
        self.uncertain = true;
        self.write(frame).map_err(StoreError::Uncertain)?;
        self.uncertain = false;
        Ok(())
    }

    fn write(&mut self, frame: Frame) -> io::Result<()> {
        let (bytes, last) = self.newest.frame(frame);
        self.disk.write_at(self.newest.end, &bytes)?;
        self.disk.sync()?;
        let next = Mark {
            revision: self.newest.revision + 1,
            end: self.newest.end + bytes.len() as u64,
            last,
        };
        self.disk.write_at(next.slot() * BLOCK, &next.header())?;
        self.disk.sync()?;
        self.newest = next;
        Ok(())
    }

    pub fn revision(&self) -> u64 {
        self.newest.revision
    }

    /// Whether opening found the last commit although its header could not be read.
    pub fn recovered(&self) -> bool {
        self.recovered
    }
}

impl Mark {
    /// Headers alternate, so that the one before the newest is never touched.
    fn slot(&self) -> u64 {
        self.revision % 2
    }

    fn header(&self) -> Vec<u8> {
        let mut block = Vec::with_capacity(BLOCK as usize);
        block.extend(HEADER_MARK);
        block.extend(u64::from(VERSION).to_le_bytes());
        for number in [self.revision, self.end, self.last] {
            block.extend(number.to_le_bytes());
        }
        block.resize(BLOCK as usize - CHECKSUM, 0);
        block.extend(checksum(&block).to_le_bytes());
        block
    }

    /// The frame that follows, filled up to whole blocks, and its checksum.
    fn frame(&self, frame: Frame) -> (Vec<u8>, u64) {
        let length = FRAME_HEAD + frame.body.len() + CHECKSUM;
        let mut bytes = Vec::with_capacity(length.next_multiple_of(BLOCK as usize));
        bytes.extend(FRAME_MARK);
        bytes.extend((self.revision + 1).to_le_bytes());
        bytes.extend((length as u64).to_le_bytes());
        bytes.extend(frame.names.to_le_bytes());
        bytes.extend(frame.records.to_le_bytes());
        bytes.extend(self.last.to_le_bytes());
        // The second checksum leaves out the first. A checksum that covers another one
        // together with what it was made from no longer depends on either.
        let last = checksum_of(&[&bytes, frame.body]);
        bytes.extend(checksum(&bytes).to_le_bytes());
        bytes.extend(frame.body);
        bytes.extend(last.to_le_bytes());
        bytes.resize(length.next_multiple_of(BLOCK as usize), 0);
        (bytes, last)
    }
}

enum Slot {
    Valid(Mark),
    /// A valid header of a format that this program does not know.
    Other(u64),
    /// It carries our mark and cannot be read.
    Broken,
    /// Nothing says that this was ever a database.
    Foreign,
}

fn read_header(disk: &dyn Disk, slot: u64) -> io::Result<Slot> {
    let mut block = [0; BLOCK as usize];
    if disk.length()? < (slot + 1) * BLOCK {
        let mut mark = [0; HEADER_MARK.len()];
        let ours = disk.length()? >= slot * BLOCK + mark.len() as u64 && {
            disk.read_at(slot * BLOCK, &mut mark)?;
            mark == *HEADER_MARK
        };
        return Ok(if ours { Slot::Broken } else { Slot::Foreign });
    }
    disk.read_at(slot * BLOCK, &mut block)?;
    if block[..8] != *HEADER_MARK {
        return Ok(Slot::Foreign);
    }
    let (content, sum) = block.split_at(block.len() - CHECKSUM);
    if number(sum, 0) != checksum(content) {
        return Ok(Slot::Broken);
    }
    let version = number(&block, 8);
    if version != u64::from(VERSION) {
        return Ok(Slot::Other(version));
    }
    let mark = Mark {
        revision: number(&block, 16),
        end: number(&block, 24),
        last: number(&block, 32),
    };
    // Both headers of a new file say the same. Later each has its own slot.
    let fits = mark.revision == 0 || mark.slot() == slot;
    Ok(if fits && mark.header() == block {
        Slot::Valid(mark)
    } else {
        Slot::Broken
    })
}

enum Unread {
    Io(io::Error),
    Invalid(String),
}

impl From<io::Error> for Unread {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Reads the frame that follows, hands it over and returns the end of the log after
/// it.
fn read_frame(
    disk: &dyn Disk,
    before: Mark,
    take: &mut impl FnMut(Frame) -> Result<(), String>,
) -> Result<Mark, Unread> {
    let invalid = |reason: &str| Err(Unread::Invalid(reason.into()));
    let left = disk.length()?.saturating_sub(before.end);
    let mut head = [0; FRAME_HEAD];
    if left < FRAME_HEAD as u64 {
        return invalid("the file ends too early");
    }
    disk.read_at(before.end, &mut head)?;
    if head[..8] != *FRAME_MARK || number(&head, 40) != checksum(&head[..40]) {
        return invalid("no commit begins here");
    }
    // The length is checked before memory is reserved for it.
    let length = number(&head, 16);
    let filled = length.checked_next_multiple_of(BLOCK);
    let Some(filled) = filled.filter(|filled| *filled <= left) else {
        return invalid("the file ends too early");
    };
    if length < (FRAME_HEAD + CHECKSUM) as u64 {
        return invalid("the commit is too short");
    }
    if length > LONGEST {
        return invalid("the commit is too long");
    }
    let size = usize::try_from(filled).map_err(|_| Unread::Invalid("it is too large".into()))?;
    let mut bytes = vec![0; size];
    disk.read_at(before.end, &mut bytes)?;
    let frame = Frame {
        names: number(&head, 24) as u32,
        records: (number(&head, 24) >> 32) as u32,
        body: &bytes[FRAME_HEAD..length as usize - CHECKSUM],
    };
    // Writing the same frame again covers every byte, also those that only fill up.
    let (expected, last) = before.frame(frame);
    if expected != bytes {
        return invalid("the content was changed");
    }
    take(frame).map_err(Unread::Invalid)?;
    Ok(Mark {
        revision: before.revision + 1,
        end: before.end + filled,
        last,
    })
}

fn number(bytes: &[u8], at: usize) -> u64 {
    let mut eight = [0; 8];
    eight.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(eight)
}

/// CRC-64/XZ. It notices accidental changes and protects against nobody who means to
/// deceive.
pub fn checksum(bytes: &[u8]) -> u64 {
    checksum_of(&[bytes])
}

fn checksum_of(parts: &[&[u8]]) -> u64 {
    const TABLE: [u64; 256] = {
        let mut table = [0; 256];
        let mut at = 0;
        while at < 256 {
            let mut rest = at as u64;
            let mut bit = 0;
            while bit < 8 {
                rest = (rest >> 1)
                    ^ (if rest & 1 == 1 {
                        0xC96C_5795_D787_0F42
                    } else {
                        0
                    });
                bit += 1;
            }
            table[at] = rest;
            at += 1;
        }
        table
    };
    !parts.iter().copied().flatten().fold(!0, |sum, byte| {
        TABLE[usize::from(sum as u8 ^ byte)] ^ (sum >> 8)
    })
}
