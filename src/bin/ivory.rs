//! Command line of the database.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::ExitCode;

use ivory_kleio::answer::{ask, ask_everything};
use ivory_kleio::index::{Pattern, Use};
use ivory_kleio::record::{Claim, Id, Statement, Verdict};
use ivory_kleio::script;
use ivory_kleio::state::State;
use ivory_kleio::store::Store;
use ivory_kleio::text::{parse_claim, parse_question, show_answer, show_claim};
use ivory_kleio::value::Value;
use ivory_kleio::view::{Perspective, View};

const USAGE: &str = "Usage:
  ivory check SCRIPT...                      ask the questions of scripts and compare the answers
  ivory load SCRIPT DATABASE                 create a database from the records of a script
  ivory log DATABASE                         list the revisions
  ivory ask DATABASE QUESTION [--at N] [--as AGENT] [--without INTERPRETATION] [--effort]
      --everything                           evaluate the whole database, to check an answer
  ivory verify DATABASE                      check every byte and every record of a database
  ivory export DATABASE                      write all records in the notation
  ivory why DATABASE INTERPRETATION          show who claims something, and on what grounds
  ivory claims DATABASE [--about NAME] [--property NAME] [--value VALUE]
                                             find statements, also those no longer used
  ivory uses DATABASE RECORD                 show everything that rests on a record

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
            let (mut without, mut effort, mut everything) = (BTreeSet::new(), false, false);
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
                    "--everything" => everything = true,
                    _ => return Err(USAGE.into()),
                }
            }
            let earlier;
            let state = if revision == store.revision() {
                store.state()
            } else {
                earlier = store.at(revision).ok_or("there is no such revision")?;
                &earlier
            };
            let view = View::without(state, &perspective, &without);
            let question = parse_question(question)?;
            let answer = if everything {
                ask_everything(&view, &question)?
            } else {
                ask(&view, &question)?
            };
            print!("{}", show_answer(&answer, true));
            if effort {
                let took = answer.effort;
                println!(
                    "effort: {} of {} selected interpretations matter, {} combinations, {} + {} steps",
                    answer.relevant.len(),
                    took.selected,
                    took.combinations,
                    took.search,
                    took.steps
                );
            }
        }
        ["claims", database, options @ ..] => {
            let mut wanted = Pattern::default();
            for option in options.chunks(2) {
                match *option {
                    ["--about", name] => wanted.subject = Some(name.into()),
                    ["--property", name] => wanted.property = Some(name.into()),
                    ["--value", text] => wanted.value = Some(value(text)?),
                    _ => return Err(USAGE.into()),
                }
            }
            print!("{}", claims(open(database)?.state(), &wanted));
        }
        ["uses", database, id] => {
            let (store, id) = (open(database)?, Id::from(*id));
            if !store.state().contains(&id) {
                return Err("there is no such record".into());
            }
            let state = store.state();
            // An empty list would look as if nothing mentioned it.
            if state.agent(&id).is_some()
                || state.has_context(&id)
                || state.reported().contains_key(&id)
            {
                return Err(
                    "only the uses of sources, traces, interpretations and choices are known"
                        .into(),
                );
            }
            print!("{}", uses(state, &id));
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

/// A name or a text in quotation marks. Numbers and dates can be uncertain or written
/// in another way, so no statement is found by one.
fn value(text: &str) -> Result<Value, Failure> {
    let statement = parse_claim(&format!("x property {text}"));
    match statement {
        Ok(Claim::Statement(Statement {
            value: value @ (Value::Thing(_) | Value::Text(_)),
            within,
            ..
        })) if within.is_empty() => Ok(value),
        _ => Err("a value is a name or a text in quotation marks".into()),
    }
}

fn claims(state: &State, wanted: &Pattern) -> String {
    let view = View::new(state, &Perspective::Open);
    let mut text = String::new();
    for place in state.statements(wanted) {
        let claim = state.claim(&place).map(show_claim).unwrap_or_default();
        let note = match view.unusable(&place.0) {
            Some(_) => " (no longer used)",
            None => "",
        };
        text += &format!("{}: {claim}{note}\n", place.0);
    }
    text
}

/// Lists what uses a record, and below it whatever rests on that in turn.
fn uses(state: &State, id: &Id) -> String {
    let below = |id: &Id, depth: usize| -> Vec<(Id, Use, usize)> {
        let uses = state.uses(id).iter().rev();
        uses.map(|one| (id.clone(), one.clone(), depth)).collect()
    };
    let mut text = String::new();
    let mut seen = BTreeSet::new();
    let mut open = below(id, 0);
    while let Some((id, one, depth)) = open.pop() {
        let mut next = None;
        let line = match one {
            Use::Trace(by) => {
                let line = format!("{by} is a trace of it");
                next = Some(by);
                line
            }
            Use::Interpretation(by) => {
                let new = state.interpretation(&by);
                if new.is_some_and(|new| new.supersedes.as_ref() == Some(&id)) {
                    format!("{by} replaces it")
                } else {
                    let line = format!("{by} rests on it");
                    next = Some(by);
                    line
                }
            }
            Use::Alternatives(by) => format!("{by} is a choice with it"),
            Use::Release(at) => format!("{} released it", state.releases()[at].agent),
            Use::Decision(at) => {
                let decision = &state.decisions()[at];
                let verdict = match decision.verdict {
                    Verdict::Adopt => "adopted",
                    Verdict::Reject => "rejected",
                    Verdict::Withdraw => "withdrew",
                };
                format!("{} {verdict} it", decision.agent)
            }
        };
        text += &format!("{}{line}\n", "  ".repeat(depth));
        // What rests on a record in several ways is followed once.
        if let Some(next) = next
            && seen.insert(next.clone())
        {
            open.extend(below(&next, depth + 1));
        }
    }
    text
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
