#![forbid(unsafe_code)]

//! Command line access to a database file.
//!
//! `demo` writes the acceptance cases into a new file, `claims` shows what is
//! recorded about a property, and `why` explains one interpretation.

use std::collections::BTreeSet;
use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use ivory_kleio::cases;
use ivory_kleio::kernel::{
    Content, ContextId, InterpretationId, Perspective, State, Store, Subject, View,
};
use ivory_kleio::values::Value;

const USAGE: &str = "usage:
  ivory demo NEW_FILE
  ivory claims FILE SUBJECT PROPERTY [--at REVISION] [--as AGENT]
  ivory why FILE INTERPRETATION
SUBJECT is entity:ID, source:ID or context:ID";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["demo", file] => demo(Path::new(file)),
        ["claims", file, subject, property, options @ ..] => {
            claims(Path::new(file), subject, property, options)
        }
        ["why", file, id] => why(Path::new(file), &InterpretationId::from(*id)),
        _ => Err(USAGE.into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn demo(file: &Path) -> Result<(), Box<dyn Error>> {
    let mut store = Store::<Value>::create(file)?;
    for case in cases::all().into_iter().chain([cases::new_find()]) {
        let revision = store.commit(case.title, case.records)?;
        println!("{revision:>2}  {}", case.title);
    }
    Ok(())
}

fn open(file: &Path) -> Result<Store<Value>, Box<dyn Error>> {
    let store = Store::open(file)?;
    if store.dropped_incomplete_commit() {
        eprintln!("note: an incomplete last commit was removed");
    }
    Ok(store)
}

fn claims(
    file: &Path,
    subject: &str,
    property: &str,
    mut options: &[&str],
) -> Result<(), Box<dyn Error>> {
    let subject = match subject.split_once(':') {
        Some(("entity", id)) => Subject::entity(id),
        Some(("source", id)) => Subject::source(id),
        Some(("context", id)) => Subject::context(id),
        _ => return Err(USAGE.into()),
    };
    let store = open(file)?;
    let mut revision = store.revision();
    let mut perspective = Perspective::Open;
    while let [name, value, rest @ ..] = options {
        match *name {
            "--at" => revision = value.parse()?,
            "--as" => {
                if store.state().agent(&(*value).into()).is_none() {
                    return Err(format!("agent {value:?} does not exist").into());
                }
                perspective = Perspective::AdoptedBy((*value).into());
            }
            _ => return Err(USAGE.into()),
        }
        options = rest;
    }
    if !options.is_empty() {
        return Err(USAGE.into());
    }
    let state = store.at(revision).ok_or("there is no such revision")?;
    let view = View::new(&state, &perspective);
    let findings = view.claims(&subject, property);
    if findings.is_empty() {
        println!("Nothing usable is recorded in this view. This says nothing about the past.");
    }
    for finding in findings {
        let not = if finding.value.denied { "not " } else { "" };
        println!("{not}{}", serde_json::to_string(&finding.value.value)?);
        print_limits(&finding.value.within);
        for support in &finding.supports {
            let ids: Vec<_> = support.iter().map(InterpretationId::as_str).collect();
            println!("  rests on {}", ids.join(", "));
        }
    }
    Ok(())
}

fn print_limits(within: &BTreeSet<ContextId>) {
    if !within.is_empty() {
        let ids: Vec<_> = within.iter().map(ContextId::as_str).collect();
        println!("  only within {}", ids.join(", "));
    }
}

fn why(file: &Path, id: &InterpretationId) -> Result<(), Box<dyn Error>> {
    let store = open(file)?;
    let state: &State<Value> = store.state();
    let view = View::new(state, &Perspective::Open);
    let found = state
        .interpretation(id)
        .ok_or("there is no such interpretation")?;
    let statement = state
        .statement(&found.statement)
        .ok_or("statement is missing")?;
    let not = if statement.denied { "not " } else { "" };
    let value = serde_json::to_string(&statement.value)?;
    println!(
        "{}, {}: {not}{value}",
        statement.subject, statement.property
    );
    print_limits(&statement.within);
    let agent = state.agent(&found.agent).ok_or("agent is missing")?;
    println!("  by {} ({:?}), {}", agent.name, agent.kind, found.made_on);
    println!("  grounds: {}", found.grounds);
    match view.unusable(id) {
        None => println!("  in use"),
        Some(reason) => println!("  not in use: {reason:?}"),
    }
    for trace in view.evidence(&state.closure(id)) {
        let trace = state.trace(&trace).ok_or("trace is missing")?;
        let source = state.source(&trace.source).ok_or("source is missing")?;
        let (Content::Wording(content) | Content::Feature(content)) = &trace.content;
        println!(
            "  trace: {} ({:?}), {}: {content}",
            source.title, source.origin, trace.locator
        );
    }
    for premise in &found.premises {
        println!("  presupposes {premise}");
    }
    for dependent in state.dependents(id) {
        println!("  presupposed by {dependent}");
    }
    Ok(())
}
