//! A simulated disk that forgets what was not synchronised.
//!
//! A crash keeps any subset of the sectors written since the last synchronisation.
//! If synchronising fails, the programs go on reading the new content although it
//! never became durable, and a later synchronisation does not write it either. That
//! is how operating systems behave.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::io;
use std::rc::Rc;

use ivory_kleio::log::Disk;

const SECTOR: usize = 512;

#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Platter {
    durable: Vec<u8>,
    /// What programs read.
    seen: Vec<u8>,
    /// Sectors that the next synchronisation writes.
    waiting: BTreeSet<usize>,
}

/// What goes wrong at one of the writes and synchronisations, counted from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    PowerCutBefore(usize),
    Fails(usize),
}

/// A write that failed. Any of its sectors may have been written.
type Failed = Rc<RefCell<Option<Vec<(usize, Vec<u8>)>>>>;

#[derive(Clone)]
pub struct Drive {
    pub platter: Rc<RefCell<Platter>>,
    pub done: Rc<Cell<usize>>,
    failed: Failed,
    synchronising_failed: Rc<Cell<bool>>,
    fault: Fault,
}

impl Platter {
    pub fn holding(bytes: Vec<u8>) -> Self {
        Self {
            durable: bytes.clone(),
            seen: bytes,
            waiting: BTreeSet::new(),
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.seen
    }

    fn write_sector(into: &mut Vec<u8>, sector: usize, bytes: &[u8]) {
        let start = sector * SECTOR;
        into.resize(into.len().max(start + bytes.len()), 0);
        into[start..start + bytes.len()].copy_from_slice(bytes);
    }

    fn sector(&self, sector: usize) -> &[u8] {
        &self.seen[sector * SECTOR..self.seen.len().min((sector + 1) * SECTOR)]
    }

    /// The durable content after any subset of the waiting sectors was written.
    fn kept(&self) -> Vec<Vec<u8>> {
        let mut same = self.durable.clone();
        same.resize(self.seen.len().max(same.len()), 0);
        let changed: Vec<usize> = self
            .waiting
            .iter()
            .copied()
            .filter(|sector| !same[sector * SECTOR..].starts_with(self.sector(*sector)))
            .collect();
        assert!(changed.len() <= 12, "too many sectors to try every subset");
        let mut found = Vec::new();
        for chosen in 0..1usize << changed.len() {
            let mut kept = self.durable.clone();
            for (at, sector) in changed.iter().enumerate() {
                if chosen >> at & 1 == 1 {
                    Self::write_sector(&mut kept, *sector, self.sector(*sector));
                }
            }
            // The new length can be durable without the content.
            let mut longer = kept.clone();
            longer.resize(self.seen.len().max(kept.len()), 0);
            if longer != kept {
                found.push(longer);
            }
            found.push(kept);
        }
        found
    }

    /// Everything the disk can contain after the power was cut.
    pub fn after_power_cut(&self) -> Vec<Self> {
        self.kept().into_iter().map(Self::holding).collect()
    }

    fn after_failed_sync(&self) -> Vec<Self> {
        let kept = self.kept().into_iter();
        kept.map(|durable| Self {
            durable,
            seen: self.seen.clone(),
            waiting: BTreeSet::new(),
        })
        .collect()
    }
}

impl Drive {
    pub fn new(platter: Platter, fault: Fault) -> Self {
        Self {
            platter: Rc::new(RefCell::new(platter)),
            done: Rc::default(),
            failed: Rc::default(),
            synchronising_failed: Rc::default(),
            fault,
        }
    }

    /// Everything the disk can contain after the program ended, with the power still
    /// on or cut afterwards.
    pub fn outcomes(&self) -> Vec<Platter> {
        let platter = self.platter.borrow().clone();
        if matches!(self.fault, Fault::PowerCutBefore(_)) {
            return platter.after_power_cut();
        }
        let running = if self.synchronising_failed.get() {
            platter.after_failed_sync()
        } else if let Some(sectors) = &*self.failed.borrow() {
            let subsets = (0..1usize << sectors.len()).map(|chosen| {
                let mut platter = platter.clone();
                for (at, (sector, bytes)) in sectors.iter().enumerate() {
                    if chosen >> at & 1 == 1 {
                        Platter::write_sector(&mut platter.seen, *sector, bytes);
                        platter.waiting.insert(*sector);
                    }
                }
                platter
            });
            subsets.collect()
        } else {
            vec![platter]
        };
        let cut: Vec<Platter> = running.iter().flat_map(Platter::after_power_cut).collect();
        [running, cut].concat()
    }

    /// Whether this write or synchronisation fails.
    fn fails(&self) -> io::Result<bool> {
        let at = self.done.get();
        self.done.set(at + 1);
        match self.fault {
            Fault::PowerCutBefore(limit) if at >= limit => {
                Err(io::Error::other("the power was cut"))
            }
            Fault::Fails(one) if at > one => panic!("the log went on after a failure"),
            Fault::Fails(one) => Ok(at == one),
            _ => Ok(false),
        }
    }
}

impl Disk for Drive {
    fn length(&self) -> io::Result<u64> {
        Ok(self.platter.borrow().seen.len() as u64)
    }

    fn read_at(&self, at: u64, into: &mut [u8]) -> io::Result<()> {
        let platter = self.platter.borrow();
        let wanted = platter.seen.get(at as usize..at as usize + into.len());
        into.copy_from_slice(wanted.ok_or(io::ErrorKind::UnexpectedEof)?);
        Ok(())
    }

    fn write_at(&mut self, at: u64, bytes: &[u8]) -> io::Result<()> {
        assert_eq!(at as usize % SECTOR, 0, "writes begin with a sector");
        let sectors = bytes.chunks(SECTOR).enumerate();
        let sectors = sectors.map(|(add, bytes)| (at as usize / SECTOR + add, bytes));
        if self.fails()? {
            // Sectors that stay the same make no difference.
            let platter = self.platter.borrow();
            let start = |sector: usize| (sector * SECTOR).min(platter.seen.len());
            let changed = sectors
                .filter(|(sector, bytes)| !platter.seen[start(*sector)..].starts_with(bytes));
            let changed: Vec<_> = changed.map(|(one, bytes)| (one, bytes.to_vec())).collect();
            // Of a long write, the first and the last sectors stand for all.
            let ends = [0, 1, 2, changed.len().saturating_sub(1)];
            let some = changed.into_iter().enumerate();
            let some = some.filter(|(at, _)| ends.contains(at)).map(|(_, one)| one);
            *self.failed.borrow_mut() = Some(some.collect());
            return Err(io::Error::other("the disk is full"));
        }
        let mut platter = self.platter.borrow_mut();
        for (sector, bytes) in sectors {
            Platter::write_sector(&mut platter.seen, sector, bytes);
            platter.waiting.insert(sector);
        }
        Ok(())
    }

    fn sync(&mut self) -> io::Result<()> {
        if self.fails()? {
            self.synchronising_failed.set(true);
            return Err(io::Error::other("the disk did not answer"));
        }
        let mut platter = self.platter.borrow_mut();
        for sector in std::mem::take(&mut platter.waiting) {
            let bytes = platter.sector(sector).to_vec();
            Platter::write_sector(&mut platter.durable, sector, &bytes);
        }
        Ok(())
    }
}
