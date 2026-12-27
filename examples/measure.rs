//! Measures how the database behaves with large synthetic collections.
//!
//! Usage: `cargo run --release --example measure -- FOLDER`, where FOLDER exists and
//! receives one database for each shape. The times depend on the computer, the
//! effort does not.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use ivory_kleio::answer::ask;
use ivory_kleio::script;
use ivory_kleio::store::Store;
use ivory_kleio::text::parse_question;
use ivory_kleio::view::{Perspective, View};

type Failure = Box<dyn std::error::Error>;

const START: &str = "on 2026-12-27\nagent A machine \"Generator\"\ncontext s \"Julian\"\n\
    source R synthetic \"Register\"\n  t \"1\" wording \"entry\"\n\
    claim Cal by A assumed because \"Reckoning\"\n  s calendar \"julian\"\n  s year_begins \"01-01\"\n\
    claim G by A assumed because \"Rule\"\n  ?x grandfather ?z if ?x father ?y, ?y father ?z\n";

fn main() -> Result<(), Failure> {
    let folder = PathBuf::from(std::env::args().nth(1).ok_or("name a folder")?);
    for count in [100, 1_000, 10_000] {
        let one = "find ?z where a0 grandfather ?z";
        let all = "find ?n where ?n := count ?x of (?x born ?y, ?y < 1601 @s)";
        measure(&folder, "families", count, &families(count), &[one, all])?;
    }
    for count in [20, 40, 80] {
        let last = format!("whether p0 above p{count}");
        measure(&folder, "chain", count, &chain(count), &[&last])?;
    }
    for count in [4, 8, 12] {
        let all = "find ?x where ?x trade miller";
        measure(
            &folder,
            "choices",
            count,
            &choices(count),
            &["find ?t where c0 trade ?t", all],
        )?;
    }
    for count in [100, 1_000, 10_000] {
        measure(
            &folder,
            "names",
            count,
            &names(count),
            &["find ?t where a0 trade ?t"],
        )?;
    }
    for count in [10, 100, 1_000] {
        measure(
            &folder,
            "commits",
            count,
            &commits(count),
            &["find ?t where a0 trade ?t"],
        )?;
    }
    Ok(())
}

fn measure(
    folder: &Path,
    shape: &str,
    count: usize,
    text: &str,
    questions: &[&str],
) -> Result<(), Failure> {
    let path = folder.join(format!("{shape}-{count}.ivorydb"));
    let script = script::parse(text)?;
    let mut store = Store::create(&path)?;
    let start = Instant::now();
    script.store(&mut store)?;
    let stored = start.elapsed();
    drop(store);
    let start = Instant::now();
    let store = Store::open(&path)?;
    println!(
        "{shape} {count}: stored in {stored:.1?}, opened in {:.1?}, {} KiB",
        start.elapsed(),
        std::fs::metadata(&path)?.len() / 1024
    );
    for question in questions {
        let start = Instant::now();
        let view = View::new(store.state(), &Perspective::Open);
        let result = ask(&view, &parse_question(question)?);
        let time = start.elapsed();
        match result {
            Ok(answer) => println!("  {question}\n    {time:.1?}, {:?}", answer.effort),
            Err(refusal) => println!("  {question}\n    {time:.1?}, refused: {refusal}"),
        }
    }
    Ok(())
}

/// Independent families, each with a rule to apply and an uncertain date.
fn families(count: usize) -> String {
    let mut text = START.to_string();
    for at in 0..count {
        let year = 1600 + at % 90;
        write!(
            text,
            "claim F{at} by A from t because \"Named as son\"\n  a{at} father b{at}\n  b{at} father c{at}\n\
             claim B{at} by A from t because \"Age given\"\n  a{at} born {year}..{} @s\n",
            year + 5
        )
        .unwrap();
    }
    text + "commit \"all\"\n"
}

/// One line in which everyone stands above everyone further down.
fn chain(count: usize) -> String {
    let mut text = START.to_string()
        + "claim T by A assumed because \"Rule\"\n  ?x above ?z if ?x above ?y, ?y above ?z\n";
    for at in 0..count {
        writeln!(
            text,
            "claim L{at} by A from t because \"Listed\"\n  p{at} above p{}",
            at + 1
        )
        .unwrap();
    }
    text + "commit \"all\"\n"
}

/// Open choices that have nothing to do with each other.
fn choices(count: usize) -> String {
    let mut text = START.to_string();
    for at in 0..count {
        writeln!(
            text,
            "claim X{at} by A from t because \"One reading\"\n  c{at} trade miller\n\
             claim Y{at} by A from t because \"Another reading\"\n  c{at} trade smith\n\
             choice C{at} by A one of X{at}, Y{at} because \"One trade\""
        )
        .unwrap();
    }
    text + "commit \"all\"\n"
}

/// Many pairs of names that belong to one person each.
fn names(count: usize) -> String {
    let mut text = START.to_string();
    for at in 0..count {
        writeln!(
            text,
            "claim N{at} by A from t because \"Same hand\"\n  a{at} is b{at}\n  b{at} trade miller"
        )
        .unwrap();
    }
    text + "commit \"all\"\n"
}

/// Many small commits, as they arise from daily work.
fn commits(count: usize) -> String {
    let mut text = START.to_string();
    for at in 0..count {
        writeln!(
            text,
            "claim K{at} by A from t because \"Read\"\n  a{at} trade miller\ncommit \"entry {at}\""
        )
        .unwrap();
    }
    text
}
