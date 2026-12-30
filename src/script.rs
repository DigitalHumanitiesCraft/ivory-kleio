//! Files that hold records, questions and the answers expected for them.
//!
//! A line that begins at the margin opens an entry, and indented lines belong to
//! it. The notation is described in `knowledge/notation.md`.

use std::collections::BTreeSet;
use std::fmt;

use crate::answer::{Answer, Outcome, Pick, Question, ask};
use crate::record::*;
use crate::state::Invalid;
use crate::store::{Commit, Store, StoreError};
use crate::text::{
    Reader, number, quoted, show_answer, show_claim, show_findings, show_found, show_number,
    show_outcome, show_pick, show_statement,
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
        let content = without_comment(line).trim();
        if content.is_empty() {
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

/// What stands before a `#` outside quotation marks.
fn without_comment(line: &str) -> &str {
    let (mut quoted, mut escaped) = (false, false);
    let end = line.find(|c| {
        quoted ^= c == '"' && !escaped;
        escaped = quoted && c == '\\' && !escaped;
        c == '#' && !quoted
    });
    &line[..end.unwrap_or(line.len())]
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
                records.push(trace(&mut reader, id, source)?);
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

fn trace(reader: &mut Reader, id: Id, source: Id) -> Result<Record, String> {
    let locator = reader.text()?;
    let kind = if reader.keyword("feature") {
        TraceKind::Feature
    } else {
        reader.need_keyword("wording")?;
        TraceKind::Wording
    };
    Ok(Record::Trace(Trace {
        id,
        source,
        locator,
        kind,
        content: reader.text()?,
    }))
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
        // Another place in a source that was recorded before.
        "trace" => {
            let id = reader.name()?;
            reader.need_keyword("of")?;
            let source = reader.name()?;
            one(trace(reader, id, source)?)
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
            let about = reader.name()?;
            reader.need_keyword("by")?;
            let agent = reader.name()?;
            reader.need_keyword("because")?;
            let (decided_on, grounds) = (date()?, reader.text()?);
            one(Record::Decision(Decision {
                about,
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

/// Writes commits in the notation, so that [`parse`] reads the same again.
pub fn write(commits: &[Commit]) -> String {
    let mut text = String::new();
    let mut today = None;
    for commit in commits {
        // A trace is indented below its source, if nothing stands between them.
        let mut source = None;
        for record in &commit.records {
            let date = match record {
                Record::Interpretation(new) => Some(&new.made_on),
                Record::Decision(new) => Some(&new.decided_on),
                _ => None,
            };
            if date.is_some() && date != today {
                text += &format!("on {}\n", date.map_or("", String::as_str));
                today = date;
            }
            text += &write_record(record, source);
            source = match record {
                Record::Source(new) => Some(&new.id),
                Record::Trace(new) if source == Some(&new.source) => source,
                _ => None,
            };
        }
        text += &format!("commit {}\n\n", quoted(&commit.note));
    }
    text
}

fn write_record(record: &Record, source: Option<&Id>) -> String {
    let names = |word: &str, ids: &BTreeSet<Id>| {
        let ids: Vec<&str> = ids.iter().map(Id::as_str).collect();
        if ids.is_empty() {
            String::new()
        } else {
            format!(" {word} {}", ids.join(", "))
        }
    };
    let optional = |word: &str, id: &Option<Id>| {
        let id = id.as_ref();
        id.map_or(String::new(), |id| format!(" {word} {id}"))
    };
    match record {
        Record::Source(new) => {
            let origin = match new.origin {
                Origin::Historical => "historical",
                Origin::Synthetic => "synthetic",
            };
            format!("source {} {origin} {}\n", new.id, quoted(&new.title))
        }
        Record::Trace(new) => {
            let kind = match new.kind {
                TraceKind::Wording => "wording",
                TraceKind::Feature => "feature",
            };
            let start = if source == Some(&new.source) {
                format!("  {}", new.id)
            } else {
                format!("trace {} of {}", new.id, new.source)
            };
            let (locator, content) = (quoted(&new.locator), quoted(&new.content));
            format!("{start} {locator} {kind} {content}\n")
        }
        Record::Agent(new) => {
            let kind = match new.kind {
                AgentKind::Person => "person",
                AgentKind::Machine => "machine",
            };
            format!("agent {} {kind} {}\n", new.id, quoted(&new.name))
        }
        Record::Context(new) => format!(
            "context {} {}{}\n",
            new.id,
            quoted(&new.label),
            optional("in", &new.part_of)
        ),
        Record::Reported { id, statement } => {
            format!("reported {id} {}\n", show_statement(statement))
        }
        Record::Interpretation(new) => {
            let claims = new
                .claims
                .iter()
                .map(|one| format!("  {}\n", show_claim(one)));
            format!(
                "claim {} by {}{}{}{}{} because {}\n{}",
                new.id,
                new.agent,
                names("from", &new.traces),
                names("given", &new.premises),
                if new.assumed { " assumed" } else { "" },
                optional("replaces", &new.supersedes),
                quoted(&new.grounds),
                claims.collect::<String>()
            )
        }
        Record::Alternatives(new) => format!(
            "choice {} by {} {}{} because {}\n",
            new.id,
            new.agent,
            if new.exhaustive { "one" } else { "at most one" },
            names("of", &new.members),
            quoted(&new.grounds)
        ),
        Record::Release(new) => format!(
            "release {} by {} because {}\n",
            new.alternatives,
            new.agent,
            quoted(&new.grounds)
        ),
        Record::Decision(new) => {
            let verb = match new.verdict {
                Verdict::Adopt => "adopt",
                Verdict::Reject => "reject",
                Verdict::Withdraw => "withdraw",
            };
            let grounds = quoted(&new.grounds);
            format!("{verb} {} by {} because {grounds}\n", new.about, new.agent)
        }
    }
}

/// Refuses what could not be written in the notation and read again, such as a name
/// with a space. Everything stored can then be taken out of the database.
pub(crate) fn check_notation(note: &str, records: &[Record]) -> Result<(), StoreError> {
    let same = |records: &[Record]| {
        let commit = Commit {
            revision: 1,
            note: note.into(),
            records: records.to_vec(),
        };
        parse(&write(&[commit])).is_ok_and(|read| {
            read.questions.is_empty()
                && matches!(read.commits.as_slice(), [(text, found)] if text == note && found == records)
        })
    };
    if same(records) {
        return Ok(());
    }
    let alone = records
        .iter()
        .position(|record| !same(std::slice::from_ref(record)));
    Err(StoreError::Rejected {
        position: alone.unwrap_or_default(),
        reason: Invalid::Unwritable,
    })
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
            let earlier;
            let state = match revision.map_or(0, |at| at + 1) {
                newest if newest == store.revision() => store.state(),
                revision => {
                    earlier = store.at(revision).unwrap_or_default();
                    &earlier
                }
            };
            let view = View::without(state, &asked.perspective, &asked.without);
            let answer = ask(&view, &asked.question);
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
            if outcome
                .sum_refusal
                .values()
                .any(|given| !given.supports().contains(&wanted))
            {
                found.push(format!("missing     {findings} because {reasons}"));
            }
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
