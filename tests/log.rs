//! What the file promises: a confirmed commit is never lost, no commit is there in
//! part, and damage is noticed. A simulated disk tries every way to fail.

mod disk;

use std::collections::BTreeSet;
use std::io;

use disk::{Drive, Fault, Platter};
use ivory_kleio::log::{Disk, Frame, Log, checksum};
use ivory_kleio::store::StoreError;

const BLOCK: usize = 4096;

/// Content that differs from commit to commit in every sector.
fn body(commit: u8, length: usize) -> Vec<u8> {
    let mut state = u32::from(commit) + 1;
    let next = |_| {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        (state >> 16) as u8
    };
    let mut bytes: Vec<u8> = (0..length).map(next).collect();
    bytes[0] = commit;
    bytes
}

fn append(log: &mut Log, body: &[u8]) -> Result<(), StoreError> {
    log.append(Frame {
        names: 1,
        records: 2,
        body,
    })
}

/// The commits of a file, and the log ready to take another.
fn read(drive: Drive) -> Result<(Vec<Vec<u8>>, Log), StoreError> {
    let mut found = Vec::new();
    let log = Log::open(Box::new(drive), |frame| {
        assert_eq!((frame.names, frame.records), (1, 2));
        found.push(frame.body.to_vec());
        Ok(())
    })?;
    assert_eq!(log.revision(), found.len() as u64);
    Ok((found, log))
}

fn open(platter: &Platter) -> Result<Vec<Vec<u8>>, StoreError> {
    Ok(read(Drive::new(platter.clone(), Fault::None))?.0)
}

fn file(bodies: &[Vec<u8>]) -> Platter {
    let drive = Drive::new(Platter::default(), Fault::None);
    let mut log = Log::create(Box::new(drive.clone())).unwrap();
    bodies
        .iter()
        .for_each(|body| append(&mut log, body).unwrap());
    drive.platter.take()
}

/// Numbers of the commits a file may contain.
type History = Vec<u8>;

/// Stands for a file that is no database, because creating it was interrupted.
const NO_DATABASE: [u8; 1] = [255];

/// A disk together with everything it may contain according to what was promised.
type World = (Platter, BTreeSet<History>);

/// Opens the file, adds a commit with each possible fault, and returns all disks that
/// can result. Without `faults`, the program only ends afterwards.
fn worlds_after(world: &World, commit: u8, length: usize, faults: bool) -> BTreeSet<World> {
    let (platter, allowed) = world;
    let mut found = BTreeSet::new();
    if let Err(StoreError::NotADatabase | StoreError::Unfinished) = open(platter) {
        assert!(allowed.contains(&NO_DATABASE[..]));
        return found;
    }
    let mut run = |fault: Fault| {
        let drive = Drive::new(platter.clone(), fault);
        let (stored, allowed) = match read(drive.clone()) {
            Ok((before, mut log)) => {
                let history: History = before.iter().map(|body| body[0]).collect();
                assert!(
                    allowed.contains(&history),
                    "{history:?} is not in {allowed:?}"
                );
                // What opening has shown must stay, whatever was possible before.
                let longer = [&history[..], &[commit]].concat();
                match append(&mut log, &body(commit, length)) {
                    Ok(()) => (true, [longer].into()),
                    Err(StoreError::Uncertain(_)) => {
                        assert!(matches!(append(&mut log, &[0]), Err(StoreError::Reopen)));
                        (false, [history, longer].into())
                    }
                    Err(other) => panic!("{other}"),
                }
            }
            Err(StoreError::Io(_)) if fault != Fault::None => (false, allowed.clone()),
            Err(error) => panic!("{error}, although only a crash happened"),
        };
        for platter in drive.outcomes() {
            found.insert((platter, allowed.clone()));
        }
        (stored, drive.done.get())
    };
    let (stored, steps) = run(Fault::None);
    assert!(stored);
    if faults {
        for step in 0..steps {
            assert!(!run(Fault::EndsBefore(step)).0);
            assert!(!run(Fault::Fails(step)).0);
        }
    }
    found
}

/// Adds commits of these lengths, some with every possible fault, and checks what is
/// left at the end. The last one has to succeed.
fn survives(mut worlds: BTreeSet<World>, rounds: &[(usize, bool)]) {
    let mut looked_at = 0;
    for (round, (length, faults)) in rounds.iter().enumerate() {
        let commit = 100 + round as u8;
        let next = worlds
            .iter()
            .flat_map(|world| worlds_after(world, commit, *length, *faults))
            .collect();
        worlds = next;
        looked_at += worlds.len();
    }
    for (platter, allowed) in &worlds {
        let history: History = open(platter).unwrap().iter().map(|body| body[0]).collect();
        assert!(allowed.contains(&history) && allowed.len() == 1);
    }
    // The number of different disks. Few would mean that the faults do not strike.
    assert!(looked_at > 300, "only {looked_at} disks");
}

fn holding(stored: u8) -> BTreeSet<World> {
    let bodies: Vec<Vec<u8>> = (0..stored).map(|at| body(at, 300)).collect();
    [(file(&bodies), [(0..stored).collect()].into())].into()
}

#[test]
fn a_confirmed_commit_survives_every_crash_in_a_new_file() {
    survives(holding(0), &[(700, true), (1300, true), (10, false)]);
}

#[test]
fn a_confirmed_commit_survives_every_crash_after_one() {
    survives(holding(1), &[(1300, true), (700, true), (10, false)]);
}

#[test]
fn a_confirmed_commit_survives_every_crash_after_two() {
    survives(holding(2), &[(10, true), (1300, true), (700, false)]);
}

/// The rest of a long commit that was never confirmed lies behind shorter ones.
#[test]
fn a_confirmed_commit_survives_the_rest_of_a_longer_one() {
    survives(holding(1), &[(4200, true), (300, false), (700, false)]);
}

/// A file whose creation was interrupted, but that can be opened nevertheless.
#[test]
fn a_confirmed_commit_survives_an_interrupted_creation() {
    let mut worlds = BTreeSet::new();
    for step in 0..=2 {
        for fault in [Fault::EndsBefore(step), Fault::Fails(step)] {
            let drive = Drive::new(Platter::default(), fault);
            let mut allowed = BTreeSet::from([vec![]]);
            if Log::create(Box::new(drive.clone())).is_err() {
                allowed.insert(NO_DATABASE.into());
            }
            let outcomes = drive.outcomes().into_iter();
            worlds.extend(outcomes.map(|platter| (platter, allowed.clone())));
        }
    }
    survives(worlds, &[(700, true), (300, true), (10, false)]);
}

/// Content is compared as a whole, not only by its first byte.
#[test]
fn a_commit_is_never_there_in_part() {
    let world = (file(&[body(0, 300)]), BTreeSet::from([vec![0]]));
    for (platter, _) in worlds_after(&world, 1, 4200, true) {
        for found in open(&platter).unwrap().iter().skip(1) {
            assert_eq!(*found, body(1, 4200));
        }
    }
}

#[test]
fn an_interrupted_creation_holds_nothing() {
    for step in 0..=2 {
        for fault in [Fault::EndsBefore(step), Fault::Fails(step)] {
            let drive = Drive::new(Platter::default(), fault);
            let created = Log::create(Box::new(drive.clone())).is_ok();
            assert_eq!(created, step == 2);
            for platter in drive.outcomes() {
                match open(&platter) {
                    Ok(found) => assert!(found.is_empty()),
                    Err(StoreError::NotADatabase | StoreError::Unfinished) if !created => {}
                    Err(other) => panic!("{other} after {fault:?}"),
                }
            }
        }
    }
}

fn sample() -> (Vec<Vec<u8>>, Vec<u8>) {
    let bodies = vec![body(1, 300), body(2, 4090), body(3, 20)];
    let bytes = file(&bodies).bytes().to_vec();
    assert_eq!(bytes.len(), 6 * BLOCK);
    (bodies, bytes)
}

/// Each byte in turn. A header can be replaced by what follows it, and then the
/// file opens completely and says so.
#[test]
fn every_changed_byte_is_noticed() {
    let (bodies, intact) = sample();
    let mut recovered = 0;
    for at in 0..intact.len() {
        for change in [0x01, 0xFF] {
            let mut bytes = intact.clone();
            bytes[at] ^= change;
            let drive = Drive::new(Platter::holding(bytes.clone()), Fault::None);
            match read(drive.clone()) {
                Ok((found, log)) => {
                    assert!(log.recovered() && found == bodies, "byte {at}");
                    assert_eq!(at / BLOCK, 1, "only the newest header can be replaced");
                    recovered += 1;
                }
                Err(StoreError::Io(error)) => panic!("byte {at}: {error}"),
                Err(_) => {}
            }
            // Damage is left as it is. Only a header that a commit explains is replaced.
            let left = drive.platter.borrow().bytes().to_vec();
            assert!(left == bytes || at / BLOCK == 1 && left == intact);
        }
    }
    assert!(recovered > 0);
}

#[test]
fn a_file_cut_off_anywhere_is_refused() {
    let (_, intact) = sample();
    for length in 0..intact.len() {
        let cut = Platter::holding(intact[..length].to_vec());
        assert!(open(&cut).is_err(), "cut off at {length}");
    }
    let longer = [&intact[..], &[7; 5000]].concat();
    assert_eq!(open(&Platter::holding(longer)).unwrap().len(), 3);
}

/// A length that is too large must neither end the program nor reserve memory, even
/// if its checksum is right.
#[test]
fn false_numbers_with_a_right_checksum_are_refused() {
    let (bodies, intact) = sample();
    let numbers = [
        0,
        1,
        55,
        56,
        57,
        4095,
        4096,
        1 << 32,
        1 << 62,
        u64::MAX - 1,
        u64::MAX,
    ];
    let changed = |start: usize, field: usize, sum: usize, number: u64| {
        let mut bytes = intact.clone();
        bytes[start + field..start + field + 8].copy_from_slice(&number.to_le_bytes());
        let right = checksum(&bytes[start..start + sum]).to_le_bytes();
        bytes[start + sum..start + sum + 8].copy_from_slice(&right);
        (bytes != intact).then(|| open(&Platter::holding(bytes)))
    };
    for number in numbers {
        for field in [8, 16, 24, 32] {
            for start in [2 * BLOCK, 3 * BLOCK, 5 * BLOCK] {
                assert!(changed(start, field, 40, number).is_none_or(|one| one.is_err()));
            }
            for start in [0, BLOCK] {
                // A header that belongs elsewhere counts as unreadable, and the commit it
                // should have named is still found.
                let opened = changed(start, field, BLOCK - 8, number);
                assert!(opened.is_none_or(|one| one.is_err() || one.unwrap() == bodies));
            }
        }
    }
    assert!(matches!(
        changed(0, 8, BLOCK - 8, 5),
        Some(Err(StoreError::UnsupportedVersion(5)))
    ));
}

/// A file can claim to be long without holding anything.
#[test]
fn a_commit_that_claims_to_be_huge_reserves_no_memory() {
    struct Sparse(Vec<u8>);
    impl Disk for Sparse {
        fn length(&self) -> io::Result<u64> {
            Ok(1 << 50)
        }
        fn read_at(&self, at: u64, into: &mut [u8]) -> io::Result<()> {
            let start = self.0.len().min(at as usize);
            let end = self.0.len().min(start + into.len());
            into[..end - start].copy_from_slice(&self.0[start..end]);
            Ok(())
        }
        fn write_at(&mut self, _: u64, _: &[u8]) -> io::Result<()> {
            unreachable!()
        }
        fn sync(&mut self) -> io::Result<()> {
            unreachable!()
        }
    }
    let (_, mut bytes) = sample();
    let head = 2 * BLOCK;
    bytes[head + 16..head + 24].copy_from_slice(&(1u64 << 49).to_le_bytes());
    let right = checksum(&bytes[head..head + 40]).to_le_bytes();
    bytes[head + 40..head + 48].copy_from_slice(&right);
    let opened = Log::open(Box::new(Sparse(bytes)), |_| Ok(()));
    assert!(matches!(opened, Err(StoreError::Damaged(reason)) if reason.contains("too long")));
}

/// The published value for this kind of checksum.
#[test]
fn the_checksum_is_the_one_named() {
    assert_eq!(checksum(b"123456789"), 0x995D_C9BB_DF19_39FA);
}
