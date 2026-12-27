//! Command line of the database.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use ivory_kleio::answer::ask;
use ivory_kleio::record::Id;
use ivory_kleio::script;
use ivory_kleio::state::State;
use ivory_kleio::store::Store;
use ivory_kleio::text::{parse_question, show_answer};
use ivory_kleio::view::{Perspective, View};

const USAGE: &str = "Usage:
  ivory check SCRIPT...                      ask the questions of scripts and compare the answers
  ivory load SCRIPT DATABASE                 create a database from the records of a script
  ivory log DATABASE                         list the revisions
  ivory ask DATABASE QUESTION [--at N] [--as AGENT] [--without INTERPRETATION] [--effort]
  ivory verify DATABASE                      check every byte and every record of a database
  ivory export DATABASE                      write all records in the notation
  ivory why DATABASE INTERPRETATION          show who claims something, and on what grounds

A question reads: find ?who where sale buyer ?who
              or: whether sale buyer hospital";

type Failure = Box<dyn std::error::Error>;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();
    match run(&arguments) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

/// Returns whether everything checked was as expected.
fn run(arguments: &[&str]) -> Result<bool, Failure> {
    match arguments {
        ["check", files @ ..] if !files.is_empty() => {
            let mut passed = true;
            for file in files {
                passed &= check(file)?;
            }
            return Ok(passed);
        }
        ["load", file, database] => {
            let script = script::parse(&std::fs::read_to_string(file)?)?;
            // Checked in memory first, so that a faulty script leaves no file.
            script.store(&mut Store::in_memory())?;
            let mut store = Store::create(Path::new(database))?;
            script.store(&mut store)?;
            println!("{} revisions", store.revision());
        }
        ["log", database] => {
            for commit in open(database)?.commits() {
                println!(
                    "{}  {}  ({} records)",
                    commit.revision,
                    commit.note,
                    commit.records.len()
                );
            }
        }
        // Opening checks everything but the notation. Another program can have stored
        // what the notation cannot express.
        ["verify", database] => {
            let store = open(database)?;
            let read = script::parse(&script::write(store.commits()))?.commits;
            let stored = store.commits().iter();
            if !stored
                .map(|one| (&one.note, &one.records))
                .eq(read.iter().map(|(a, b)| (a, b)))
            {
                return Err("the records cannot be exported without a change".into());
            }
            let records: usize = store.commits().iter().map(|one| one.records.len()).sum();
            println!("intact: {} revisions, {records} records", store.revision());
        }
        ["export", database] => print!("{}", script::write(open(database)?.commits())),
        ["ask", database, question, options @ ..] => {
            let store = open(database)?;
            let (mut revision, mut perspective) = (store.revision(), Perspective::Open);
            let (mut without, mut effort) = (BTreeSet::new(), false);
            let mut options = options.iter();
            while let Some(option) = options.next() {
                let mut value = || options.next().ok_or(USAGE);
                match *option {
                    "--at" => revision = value()?.parse()?,
                    "--as" => perspective = Perspective::AdoptedBy(Id::from(*value()?)),
                    "--without" => {
                        without.insert(Id::from(*value()?));
                    }
                    "--effort" => effort = true,
                    _ => return Err(USAGE.into()),
                }
            }
            let state = store.at(revision).ok_or("there is no such revision")?;
            let view = View::without(&state, &perspective, &without);
            let answer = ask(&view, &parse_question(question)?)?;
            print!("{}", show_answer(&answer, true));
            if effort {
                let took = answer.effort;
                println!(
                    "effort: {} of {} interpretations matter, {} combinations, {} + {} steps",
                    took.relevant, took.usable, took.combinations, took.search, took.steps
                );
            }
        }
        ["why", database, id] => {
            let store = open(database)?;
            print!("{}", why(store.state(), &Id::from(*id))?);
        }
        _ => return Err(USAGE.into()),
    }
    Ok(true)
}

fn open(database: &str) -> Result<Store, Failure> {
    let store = Store::open(Path::new(database))?;
    if store.recovered() {
        eprintln!(
            "note: a header could not be read, as after a crash. Revision {} was found without it.",
            store.revision()
        );
    }
    Ok(store)
}

fn check(file: &str) -> Result<bool, Failure> {
    let text = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let results = script::parse(&text)
        .and_then(|script| script.check())
        .map_err(|error| format!("{file}: {error}"))?;
    let mut passed = true;
    for result in &results {
        let agrees = result.differences.is_empty();
        passed &= agrees;
        println!(
            "{} {file}:{} {}",
            if agrees { "ok  " } else { "FAIL" },
            result.line,
            result.title
        );
        if !agrees {
            result
                .differences
                .iter()
                .for_each(|line| println!("     {line}"));
            result
                .answer
                .lines()
                .for_each(|line| println!("     | {line}"));
        }
    }
    Ok(passed)
}

fn why(state: &State, id: &Id) -> Result<String, Failure> {
    let found = state
        .interpretation(id)
        .ok_or("there is no such interpretation")?;
    let agent = state
        .agent(&found.agent)
        .map_or(found.agent.as_str(), |agent| &agent.name);
    let mut text = format!("{id} by {agent}, {}: {}\n", found.made_on, found.grounds);
    if let Some(reason) = View::new(state, &Perspective::Open).unusable(id) {
        text += &format!("  no longer used: {reason:?}\n");
    }
    for trace in found.traces.iter().filter_map(|id| state.trace(id)) {
        let title = state
            .source(&trace.source)
            .map_or("", |source| &source.title);
        text += &format!("  from {title}, {}: {:?}\n", trace.locator, trace.content);
    }
    for premise in &found.premises {
        text += &format!("  given {premise}\n");
    }
    if found.assumed {
        text += "  assumed without evidence in the database\n";
    }
    if let Some(old) = &found.supersedes {
        text += &format!("  replaces {old}\n");
    }
    Ok(text)
}
