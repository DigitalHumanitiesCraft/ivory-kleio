//! Measures how the database behaves with large synthetic collections.
//!
//! Usage: `cargo run --release --example measure -- FOLDER [SHAPE…]`, where FOLDER
//! exists and receives one database for each shape. Without a shape all are measured.
//! The times depend on the computer, the effort does not.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use ivory_kleio::answer::ask;
use ivory_kleio::script;
use ivory_kleio::store::Store;
use ivory_kleio::text::parse_question;
use ivory_kleio::view::{Perspective, View};

type Shape = fn(usize) -> String;
type Failure = Box<dyn std::error::Error>;

const START: &str = "on 2026-12-27\nagent A machine \"Generator\"\ncontext s \"Julian\"\n\
    source R synthetic \"Register\"\n  t \"1\" wording \"entry\"\n\
    claim Cal by A assumed because \"Reckoning\"\n  s calendar \"julian\"\n  s year_begins \"01-01\"\n\
    claim G by A assumed because \"Rule\"\n  ?x grandfather ?z if ?x father ?y, ?y father ?z\n";

fn main() -> Result<(), Failure> {
    let mut arguments = std::env::args().skip(1);
    let folder = PathBuf::from(arguments.next().ok_or("name a folder")?);
    let wanted: Vec<String> = arguments.collect();
    let large = [100, 1_000, 10_000];
    let shapes: [(&str, [usize; 3], Shape, &[&str]); 6] = [
        (
            "families",
            large,
            families,
            &[
                "find ?z where a0 grandfather ?z",
                "find ?n where ?n := count ?x of (?x born ?y, ?y < 1601 @s)",
            ],
        ),
        (
            "register",
            large,
            register,
            &[
                "find ?y where p0 born ?y",
                "whether p0 adult_in y1625",
                "find ?x where ?x father p1",
            ],
        ),
        ("chain", [20, 40, 80], chain, &["whether p0 above last"]),
        (
            "choices",
            [4, 8, 12],
            choices,
            &["find ?t where c0 trade ?t", "find ?x where ?x trade miller"],
        ),
        ("names", large, names, &["find ?t where a0 trade ?t"]),
        (
            "commits",
            [10, 100, 1_000],
            commits,
            &["find ?t where a0 trade ?t"],
        ),
    ];
    let wants = |name: &str| wanted.is_empty() || wanted.iter().any(|one| one == name);
    for (name, counts, shape, questions) in shapes {
        for count in counts.into_iter().filter(|_| wants(name)) {
            measure(&folder, name, count, &shape(count), questions)?;
        }
    }
    if wants("cases") {
        shares()?;
    }
    Ok(())
}

/// How much of a small, closely connected collection is selected for a question.
fn shares() -> Result<(), Failure> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
    let (mut selected, mut relevant) = (Vec::new(), Vec::new());
    for file in std::fs::read_dir(folder)? {
        let file = file?.path();
        if file.extension().is_none_or(|end| end != "ivory") {
            continue;
        }
        let script = script::parse(&std::fs::read_to_string(&file)?)?;
        let mut store = Store::in_memory();
        script.store(&mut store)?;
        let view = View::new(store.state(), &Perspective::Open);
        let usable = view.usable().len().max(1);
        for asked in &script.questions {
            if let Ok(answer) = ask(&view, &asked.question) {
                selected.push(100 * answer.effort.selected / usable);
                relevant.push(100 * answer.relevant.len() / usable);
            }
        }
    }
    for (name, mut shares) in [("selected", selected), ("relevant", relevant)] {
        shares.sort_unstable();
        let at = |part: usize| shares[(shares.len() - 1) * part / 10];
        println!(
            "cases, {name}: a tenth of {} questions at most {} %, half {} %, nine tenths {} %",
            shares.len(),
            at(1),
            at(5),
            at(9)
        );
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

/// Persons with one birth each, on which two readings disagree, with a second name,
/// a denied father and a rule that depends on the birth.
fn register(count: usize) -> String {
    let mut text = START.to_string()
        + "context y1625 \"1625\"\nclaim One by A assumed because \"Meaning\"\n  single born\n  single father\n\
           claim Adult by A assumed because \"Custom\"\n  ?x adult_in y1625 if ?x born ?d, ?d <= 1605 @s\n";
    for at in 0..count {
        let year = 1600 + at % 9;
        write!(
            text,
            "claim X{at} by A from t because \"One reading\"\n  p{at} born {year} @s\n\
             claim Y{at} by A from t because \"Another reading\"\n  p{at} born {} @s\n\
             choice C{at} by A one of X{at}, Y{at} because \"One birth\"\n\
             claim N{at} by A from t because \"Same hand\"\n  p{at} is q{at}\n\
             claim F{at} by A from t because \"Named\"\n  q{at} father p{}\n\
             claim D{at} by A from t because \"Denied\"\n  not p{at} father p{}\n",
            year + 3,
            at + 1,
            at + 2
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
        let next = match at + 1 {
            last if last == count => "last".to_string(),
            next => format!("p{next}"),
        };
        writeln!(
            text,
            "claim L{at} by A from t because \"Listed\"\n  p{at} above {next}"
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
