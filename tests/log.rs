//! What the file promises: a confirmed commit is never lost, no commit is there in
//! part, and damage is noticed. A simulated disk tries every way to fail.

mod disk;

use std::collections::BTreeSet;

use disk::{Drive, Fault, Platter};
use ivory_kleio::log::{Frame, Log, checksum};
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

/// A disk together with everything it may contain according to what was promised.
type World = (Platter, BTreeSet<History>);

/// Opens the file, adds a commit with each possible fault, and returns all disks that
/// can result. Without `faults`, only the power is cut afterwards.
fn worlds_after(world: &World, commit: u8, length: usize, faults: bool) -> BTreeSet<World> {
    let (platter, allowed) = world;
    let mut found = BTreeSet::new();
    let mut run = |fault: Fault| {
        let drive = Drive::new(platter.clone(), fault);
        let opened = read(drive.clone());
        let (before, mut log) =
            opened.unwrap_or_else(|error| panic!("{error}, although only a crash happened"));
        let mut history: History = before.iter().map(|body| body[0]).collect();
        assert!(
            allowed.contains(&history),
            "{history:?} is not in {allowed:?}"
        );
        let result = append(&mut log, &body(commit, length));
        history.push(commit);
        let allowed = match &result {
            Ok(()) => [history].into(),
            Err(StoreError::Uncertain(_)) => {
                assert!(matches!(append(&mut log, &[0]), Err(StoreError::Reopen)));
                let mut allowed = allowed.clone();
                allowed.insert(history);
                allowed
            }
            Err(other) => panic!("{other}"),
        };
        drop(log);
        for platter in drive.outcomes() {
            found.insert((platter, allowed.clone()));
        }
        (result.is_ok(), drive.done.get())
    };
    let (stored, steps) = run(Fault::None);
    assert!(stored);
    assert!(run(Fault::PowerCutBefore(steps)).0);
    if faults {
        for step in 0..steps {
            assert!(!run(Fault::PowerCutBefore(step)).0);
            assert!(!run(Fault::Fails(step)).0);
        }
    }
    found
}

/// Two faults in a row at every possible step, and then a commit that succeeds.
fn survives(stored: u8, lengths: [usize; 3]) {
    let bodies: Vec<Vec<u8>> = (0..stored).map(|at| body(at, 300)).collect();
    let mut worlds = BTreeSet::from([(file(&bodies), [(0..stored).collect()].into())]);
    let mut looked_at = 0;
    for (round, length) in lengths.into_iter().enumerate() {
        let commit = stored + round as u8;
        let next = worlds
            .iter()
            .flat_map(|world| worlds_after(world, commit, length, round < 2))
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

#[test]
fn a_confirmed_commit_survives_every_crash_in_a_new_file() {
    survives(0, [700, 1300, 10]);
}

#[test]
fn a_confirmed_commit_survives_every_crash_after_one() {
    survives(1, [1300, 700, 10]);
}

#[test]
fn a_confirmed_commit_survives_every_crash_after_two() {
    survives(2, [10, 1300, 700]);
}

#[test]
fn a_confirmed_commit_survives_every_crash_with_a_longer_one() {
    survives(1, [2300, 300, 700]);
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
        for fault in [Fault::PowerCutBefore(step), Fault::Fails(step)] {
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
            assert_eq!(drive.platter.borrow().bytes(), bytes);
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

/// The published value for this kind of checksum.
#[test]
fn the_checksum_is_the_one_named() {
    assert_eq!(checksum(b"123456789"), 0x995D_C9BB_DF19_39FA);
}
