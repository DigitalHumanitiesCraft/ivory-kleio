//! Files that hold records, questions and the answers expected for them.
//!
//! A line that begins at the margin opens an entry, and indented lines belong to
//! it. The notation is described in `knowledge/notation.md`.

use std::collections::BTreeSet;
use std::fmt;

use crate::answer::{Answer, Outcome, Pick, Question, Refusal, ask};
use crate::record::*;
use crate::store::{Store, StoreError};
use crate::text::{
    Reader, number, show_answer, show_findings, show_found, show_number, show_outcome, show_pick,
};
use crate::view::{Perspective, View};

#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    pub commits: Vec<(String, Vec<Record>)>,
    pub questions: Vec<Asked>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub line: usize,
    pub title: String,
    /// The note of the commit after which the question is asked.
    pub at: String,
    pub perspective: Perspective,
    /// Interpretations the question sets aside.
    pub without: BTreeSet<Id>,
    pub question: Question,
    pub expected: Vec<String>,
}

#[derive(Debug)]
pub enum ScriptError {
    Line { number: usize, reason: String },
    Store { commit: String, reason: StoreError },
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Line { number, reason } => write!(f, "line {number}: {reason}"),
            Self::Store { commit, reason } => write!(f, "commit {commit:?}: {reason}"),
        }
    }
}

impl std::error::Error for ScriptError {}

/// The outcome of asking one question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Checked {
    pub line: usize,
    pub title: String,
    pub answer: String,
    /// Expected lines that are missing and given ones that were not expected.
    pub differences: Vec<String>,
}

struct Line<'a> {
    number: usize,
    indented: bool,
    text: std::borrow::Cow<'a, str>,
}

/// Joins a line with the next if it ends in a comma, an opening bracket, `if` or
/// `where`.
fn lines(text: &str) -> Vec<Line<'_>> {
    let mut found: Vec<Line> = Vec::new();
    let mut open = false;
    for (at, line) in text.lines().enumerate() {
        let content = line.trim();
        if content.is_empty() || content.starts_with('#') {
            continue;
        }
        match found.last_mut() {
            Some(last) if open => {
                let joined = last.text.to_mut();
                joined.push(' ');
                joined.push_str(content);
            }
            _ => found.push(Line {
                number: at + 1,
                indented: line.starts_with([' ', '\t']),
                text: content.into(),
            }),
        }
        open = [",", "(", " if", " where"]
            .iter()
            .any(|end| content.ends_with(end));
    }
    found
}

pub fn parse(text: &str) -> Result<Script, ScriptError> {
    let mut script = Script {
        commits: Vec::new(),
        questions: Vec::new(),
    };
    let mut records: Vec<Record> = Vec::new();
    let mut today: Option<String> = None;
    let mut entry: Option<Entry> = None;
    for line in lines(text) {
        let failed = |reason: String| ScriptError::Line {
            number: line.number,
            reason,
        };
        if line.indented {
            let entry = entry
                .as_mut()
                .ok_or_else(|| failed("nothing is open here".into()))?;
            entry.add(&line.text).map_err(failed)?;
            continue;
        }
        if let Some(done) = entry.take() {
            done.close(&mut records, &mut script.questions)?;
        }
        let mut reader = Reader::new(&line.text).map_err(failed)?;
        let mut open = || -> Result<Option<Entry>, String> {
            if reader.keyword("on") {
                today = Some(reader.word()?);
            } else if reader.keyword("commit") {
                script
                    .commits
                    .push((reader.text()?, std::mem::take(&mut records)));
            } else {
                return header(&mut reader, line.number, today.as_deref()).map(Some);
            }
            Ok(None)
        };
        entry = open().map_err(failed)?;
        reader.end().map_err(failed)?;
    }
    if let Some(done) = entry.take() {
        done.close(&mut records, &mut script.questions)?;
    }
    if !records.is_empty() {
        let reason = "the last records are not followed by a commit".into();
        return Err(ScriptError::Line {
            number: text.lines().count(),
            reason,
        });
    }
    for asked in &script.questions {
        if !script.commits.iter().any(|(note, _)| *note == asked.at) {
            let reason = format!("there is no commit {:?}", asked.at);
            return Err(ScriptError::Line {
                number: asked.line,
                reason,
            });
        }
    }
    Ok(script)
}

/// An entry whose indented lines are still being read.
enum Entry {
    Records(Vec<Record>),
    Claims(usize, Interpretation),
    Question {
        line: usize,
        title: String,
        at: String,
        perspective: Perspective,
        without: BTreeSet<Id>,
        question: Option<Question>,
        expected: Vec<String>,
    },
}

impl Entry {
    fn add(&mut self, text: &str) -> Result<(), String> {
        match self {
            Self::Records(records) => {
                let Some(Record::Source(source)) = records.first() else {
                    return Err("only a source has further lines here".into());
                };
                let source = source.id.clone();
                let mut reader = Reader::new(text)?;
                let id = reader.name()?;
                let locator = reader.text()?;
                let kind = if reader.keyword("feature") {
                    TraceKind::Feature
                } else {
                    reader.need_keyword("wording")?;
                    TraceKind::Wording
                };
                let content = reader.text()?;
                records.push(Record::Trace(Trace {
                    id,
                    source,
                    locator,
                    kind,
                    content,
                }));
                reader.end()
            }
            Self::Claims(_, interpretation) => {
                let mut reader = Reader::new(text)?;
                interpretation.claims.push(reader.claim()?);
                reader.end()
            }
            Self::Question {
                question, expected, ..
            } => {
                if let Some(answer) = text.strip_prefix("->") {
                    expected.push(answer.trim().into());
                    return Ok(());
                }
                if question.is_some() {
                    return Err("an expected answer begins with ->".into());
                }
                let mut reader = Reader::new(text)?;
                *question = Some(reader.question()?);
                reader.end()
            }
        }
    }

    fn close(
        self,
        records: &mut Vec<Record>,
        questions: &mut Vec<Asked>,
    ) -> Result<(), ScriptError> {
        match self {
            Self::Records(found) => records.extend(found),
            Self::Claims(number, interpretation) if interpretation.claims.is_empty() => {
                return Err(ScriptError::Line {
                    number,
                    reason: "nothing is claimed".into(),
                });
            }
            Self::Claims(_, interpretation) => records.push(Record::Interpretation(interpretation)),
            Self::Question {
                line,
                title,
                at,
                perspective,
                without,
                question,
                expected,
            } => {
                let missing = |reason: &str| ScriptError::Line {
                    number: line,
                    reason: reason.into(),
                };
                let question = question.ok_or_else(|| missing("the question is missing"))?;
                if expected.is_empty() {
                    return Err(missing("no answer is expected"));
                }
                questions.push(Asked {
                    line,
                    title,
                    at,
                    perspective,
                    without,
                    question,
                    expected,
                });
            }
        }
        Ok(())
    }
}

fn header(reader: &mut Reader, line: usize, today: Option<&str>) -> Result<Entry, String> {
    let date = || {
        today
            .map(String::from)
            .ok_or("no date is set, begin with: on YYYY-MM-DD")
    };
    let one = |record| Ok(Entry::Records(vec![record]));
    match reader.word()?.as_str() {
        "source" => {
            let id = reader.name()?;
            let origin = if reader.keyword("synthetic") {
                Origin::Synthetic
            } else {
                reader.need_keyword("historical")?;
                Origin::Historical
            };
            one(Record::Source(Source {
                id,
                title: reader.text()?,
                origin,
            }))
        }
        "agent" => {
            let id = reader.name()?;
            let kind = if reader.keyword("machine") {
                AgentKind::Machine
            } else {
                reader.need_keyword("person")?;
                AgentKind::Person
            };
            one(Record::Agent(Agent {
                id,
                kind,
                name: reader.text()?,
            }))
        }
        "context" => {
            let id = reader.name()?;
            let label = reader.text()?;
            let part_of = if reader.keyword("in") {
                Some(reader.name()?)
            } else {
                None
            };
            one(Record::Context(Context { id, label, part_of }))
        }
        "reported" => {
            let id = reader.name()?;
            match reader.claim()? {
                Claim::Statement(statement) => one(Record::Reported { id, statement }),
                _ => Err("only a statement can be reported".into()),
            }
        }
        "claim" => {
            let id = reader.name()?;
            reader.need_keyword("by")?;
            let agent = reader.name()?;
            let traces = if reader.keyword("from") {
                reader.names()?
            } else {
                BTreeSet::new()
            };
            let premises = if reader.keyword("given") {
                reader.names()?
            } else {
                BTreeSet::new()
            };
            let assumed = reader.keyword("assumed");
            let supersedes = if reader.keyword("replaces") {
                Some(reader.name()?)
            } else {
                None
            };
            reader.need_keyword("because")?;
            Ok(Entry::Claims(
                line,
                Interpretation {
                    id,
                    claims: Vec::new(),
                    traces,
                    premises,
                    assumed,
                    agent,
                    made_on: date()?,
                    grounds: reader.text()?,
                    supersedes,
                },
            ))
        }
        "choice" => {
            let id = reader.name()?;
            reader.need_keyword("by")?;
            let agent = reader.name()?;
            let exhaustive = !reader.keyword("at");
            if !exhaustive {
                reader.need_keyword("most")?;
            }
            reader.need_keyword("one")?;
            reader.need_keyword("of")?;
            let members = reader.names()?;
            reader.need_keyword("because")?;
            let grounds = reader.text()?;
            one(Record::Alternatives(Alternatives {
                id,
                members,
                exhaustive,
                agent,
                grounds,
            }))
        }
        "release" => {
            let alternatives = reader.name()?;
            reader.need_keyword("by")?;
            let agent = reader.name()?;
            reader.need_keyword("because")?;
            one(Record::Release(Release {
                alternatives,
                agent,
                grounds: reader.text()?,
            }))
        }
        verb @ ("adopt" | "reject" | "withdraw") => {
            let verdict = match verb {
                "adopt" => Verdict::Adopt,
                "reject" => Verdict::Reject,
                _ => Verdict::Withdraw,
            };
            let interpretation = reader.name()?;
            reader.need_keyword("by")?;
            let agent = reader.name()?;
            reader.need_keyword("because")?;
            let (decided_on, grounds) = (date()?, reader.text()?);
            one(Record::Decision(Decision {
                interpretation,
                verdict,
                agent,
                decided_on,
                grounds,
            }))
        }
        "ask" => {
            let title = reader.text()?;
            reader.need_keyword("at")?;
            let at = reader.text()?;
            let perspective = if reader.keyword("as") {
                Perspective::AdoptedBy(reader.name()?)
            } else {
                Perspective::Open
            };
            let without = if reader.keyword("without") {
                reader.names()?
            } else {
                BTreeSet::new()
            };
            let (question, expected) = (None, Vec::new());
            Ok(Entry::Question {
                line,
                title,
                at,
                perspective,
                without,
                question,
                expected,
            })
        }
        other => Err(format!("an entry cannot begin with {other:?}")),
    }
}

impl Script {
    /// Adds the records commit by commit.
    pub fn store(&self, store: &mut Store) -> Result<(), ScriptError> {
        for (note, records) in &self.commits {
            store
                .commit(note, records.clone())
                .map_err(|reason| ScriptError::Store {
                    commit: note.clone(),
                    reason,
                })?;
        }
        Ok(())
    }

    /// Stores the records in memory, asks every question and compares the answers.
    pub fn check(&self) -> Result<Vec<Checked>, ScriptError> {
        let mut store = Store::in_memory();
        self.store(&mut store)?;
        let mut results = Vec::new();
        for asked in &self.questions {
            let revision = store
                .commits()
                .iter()
                .rposition(|commit| commit.note == asked.at);
            let state = revision.and_then(|at| store.at(at + 1)).unwrap_or_default();
            let unknown = asked
                .without
                .iter()
                .find(|id| state.interpretation(id).is_none());
            let answer = match unknown {
                Some(id) => Err(Refusal::UnknownName(id.to_string())),
                None => {
                    let view = View::without(&state, &asked.perspective, &asked.without);
                    ask(&view, &asked.question)
                }
            };
            let (answer, differences) = match answer {
                Ok(answer) => (
                    show_answer(&answer, true),
                    differences(&answer, &asked.expected),
                ),
                Err(refusal) => {
                    let given = format!("refused: {refusal}");
                    let differences = match asked.expected.as_slice() {
                        [expected] if *expected == given => Vec::new(),
                        _ => vec![format!("unexpected  {given}")],
                    };
                    (given, differences)
                }
            };
            let title = asked.title.clone();
            results.push(Checked {
                line: asked.line,
                title,
                answer,
                differences,
            });
        }
        Ok(results)
    }
}

/// Outcomes must agree completely. Contradictions, gaps and reasons are compared
/// where the file names them.
fn differences(answer: &Answer, expected: &[String]) -> Vec<String> {
    let shown = show_answer(answer, false);
    let mut found = Vec::new();
    let mut open: Vec<_> = answer.outcomes.iter().collect();
    for line in expected {
        if line.starts_with("contradiction:") || line.starts_with("gap:") {
            let words = |line: &str| line.split_whitespace().map(String::from).collect();
            let wanted: BTreeSet<String> = words(line);
            if !shown.lines().any(|given| words(given) == wanted) {
                found.push(format!("missing     {line}"));
            }
            continue;
        }
        let (wanted, reasons) = match line.split_once(" because ") {
            Some((wanted, reasons)) => (wanted, Some(reasons)),
            None => (line.as_str(), None),
        };
        let (under, findings) = wanted.split_once(": ").unwrap_or(("always", wanted));
        let at = open.iter().position(|given| {
            parts(&show_findings(given)) == parts(findings) && describes(under, given, answer)
        });
        let Some(at) = at else {
            found.push(format!("missing     {wanted}"));
            continue;
        };
        let outcome = open.remove(at);
        if let Some(reasons) = reasons {
            let wanted: BTreeSet<Id> = reasons.split_whitespace().map(Id::from).collect();
            for (one, given) in &outcome.found {
                if !given.supports().contains(&wanted) {
                    found.push(format!("missing     {} because {reasons}", show_found(one)));
                }
            }
        }
    }
    found.extend(
        open.iter()
            .map(|given| format!("unexpected  {}", show_outcome(given))),
    );
    found
}

/// Whether these picks name all combinations of the outcome and no others. One set
/// of combinations can be named in several ways, because some picks rule out others.
fn describes(under: &str, outcome: &Outcome, answer: &Answer) -> bool {
    let wanted: Vec<BTreeSet<String>> = under
        .split(" or ")
        .map(|picks| {
            picks
                .split(" + ")
                .map(|pick| pick.trim().to_string())
                .collect()
        })
        .map(|picks: BTreeSet<String>| {
            if picks == BTreeSet::from(["always".to_string()]) {
                BTreeSet::new()
            } else {
                picks
            }
        })
        .collect();
    let named = |combination: &BTreeSet<Pick>| {
        let picks: BTreeSet<String> = combination.iter().map(show_pick).collect();
        wanted.iter().any(|wanted| wanted.is_subset(&picks))
    };
    let known: BTreeSet<String> = answer
        .outcomes
        .iter()
        .flat_map(|other| &other.combinations)
        .flatten()
        .map(show_pick)
        .collect();
    wanted.iter().all(|picks| picks.is_subset(&known))
        && outcome.combinations.iter().all(named)
        && answer
            .outcomes
            .iter()
            .filter(|other| *other != outcome)
            .all(|other| !other.combinations.iter().any(named))
}

/// Findings without regard to their order.
fn parts(findings: &str) -> BTreeSet<BTreeSet<String>> {
    findings
        .split("; ")
        .map(|found| found.split(", ").map(plain).collect())
        .collect()
}

/// Writes numbers in one way, so that `25/2` and `12.5` agree.
fn plain(text: &str) -> String {
    let one = |word: &str| {
        let ends = word
            .split("..")
            .map(|end| number(end).map_or(end.into(), show_number));
        ends.collect::<Vec<_>>().join("..")
    };
    text.split_whitespace()
        .map(one)
        .collect::<Vec<_>>()
        .join(" ")
}
