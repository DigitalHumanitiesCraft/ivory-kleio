//! Add a single revision or compare two answers computed afresh in the same view.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::{Value, json};

use crate::answer::{Answer, Found, Pick, ask};
use crate::evaluate::{Gap, Subtotal, SumCause, Support, Witness};
use crate::evidence::report;
use crate::record::Id;
use crate::script::{self, ScriptError};
use crate::store::{Store, StoreError};
use crate::text::parse_question;
use crate::view::{Perspective, View};

#[derive(Debug)]
pub enum RevisionError {
    Stale { expected: usize, actual: usize },
    Script(ScriptError),
    Questions,
    CommitCount,
    Store(StoreError),
    UnknownRevision(usize),
    Question(String),
}

impl fmt::Display for RevisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Stale { expected, actual } => {
                write!(f, "expected revision {expected}, found {actual}")
            }
            Self::Script(error) => error.fmt(f),
            Self::Questions => f.write_str("append does not accept questions"),
            Self::CommitCount => f.write_str("append requires exactly one commit"),
            Self::Store(error) => error.fmt(f),
            Self::UnknownRevision(n) => write!(f, "there is no such revision: {n}"),
            Self::Question(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for RevisionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Script(error) => Some(error),
            Self::Store(error) => Some(error),
            _ => None,
        }
    }
}

/// Check the entire script before the only write. The store holds its file lock
/// throughout and reports an uncertain commit if persistence cannot be confirmed.
pub fn append(
    store: &mut Store,
    text: &str,
    expected_revision: usize,
) -> Result<usize, RevisionError> {
    if store.revision() != expected_revision {
        return Err(RevisionError::Stale {
            expected: expected_revision,
            actual: store.revision(),
        });
    }
    let script = script::parse(text).map_err(RevisionError::Script)?;
    if !script.questions.is_empty() {
        return Err(RevisionError::Questions);
    }
    let [(note, records)] = script
        .commits
        .try_into()
        .map_err(|_| RevisionError::CommitCount)?;
    store.commit(&note, records).map_err(RevisionError::Store)
}

/// A refusal belongs to its revision. If either side refused the question,
/// no comparison of findings can be made. A malformed request fails as a whole.
pub fn compare(
    store: &Store,
    before: usize,
    after: usize,
    perspective: &Perspective,
    question: &str,
) -> Result<Value, RevisionError> {
    let query = parse_question(question).map_err(RevisionError::Question)?;
    let evaluate = |n| {
        let earlier;
        let state = if n == store.revision() {
            store.state()
        } else {
            earlier = store.at(n).ok_or(RevisionError::UnknownRevision(n))?;
            &earlier
        };
        let view = View::new(state, perspective);
        let answer = ask(&view, &query);
        let snapshot = match &answer {
            Ok(answer) => {
                let mut snapshot = report(&view, n, question, &query, answer);
                snapshot["refusal"] = Value::Null;
                snapshot
            }
            Err(reason) => {
                json!({"revision": n, "refusal": {"kind":reason.kind(),"text":reason.to_string()}})
            }
        };
        Ok::<_, RevisionError>((answer, snapshot))
    };
    let (left, first) = evaluate(before)?;
    let (right, second) = evaluate(after)?;
    let perspective = match perspective {
        Perspective::Open => json!({"open": true}),
        Perspective::AdoptedBy(id) => json!({"adopted_by": id.as_str()}),
    };
    let changes = match (&left, &right) {
        (Ok(a), Ok(b)) => {
            let mut changes = changes(a, b);
            changes["choice_records"] = json!(
                first["alternatives"] != second["alternatives"]
                    || first["releases"] != second["releases"]
            );
            changes
        }
        _ => json!({
            "refusal": left.as_ref().err() != right.as_ref().err(),
            "findings": null, "supports": null, "conditional_supports": null, "alternatives": null,
            "gaps": null, "conflicts": null, "relevant": null, "choice_records": null, "witnesses":null,
        }),
    };
    let mut result = json!({
        "version": 2, "question": question, "perspective": perspective, "changes": changes,
    });
    result["before"] = first;
    result["after"] = second;
    Ok(result)
}

// Compare native values before rendering. Equal findings can have different
// reported supports, including across outcomes of the same revision.
type Reported<'a> = (&'a [Support], bool);

// An amount can change the order in which the sum encounters two entries.
// Compare the symmetric pair without rewriting either original report.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GapKey<'a> {
    Pair(&'a Id, &'a Id),
    Other(&'a Gap),
}

fn gap_key(gap: &Gap) -> GapKey<'_> {
    match gap {
        Gap::PossiblySame(a, b) => GapKey::Pair(a.min(b), a.max(b)),
        other => GapKey::Other(other),
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Membership<'a> {
    combinations: BTreeSet<&'a BTreeSet<Pick>>,
    findings: Vec<&'a Found>,
    gaps: BTreeSet<GapKey<'a>>,
}

#[derive(Default, PartialEq, Eq)]
struct Summary<'a> {
    subtotals: BTreeMap<(&'a BTreeSet<Pick>, &'a Subtotal), Reported<'a>>,
    subtotal_witnesses: BTreeSet<(&'a BTreeSet<Pick>, &'a Subtotal, &'a [Witness])>,
    refusals: BTreeMap<(&'a BTreeSet<Pick>, &'a SumCause), Reported<'a>>,
    refusal_witnesses: BTreeSet<(&'a BTreeSet<Pick>, &'a SumCause, &'a [Witness])>,
    findings: BTreeMap<&'a Found, BTreeSet<Reported<'a>>>,
    conditional: BTreeMap<&'a Found, BTreeSet<(&'a BTreeSet<Pick>, Reported<'a>)>>,
    gaps: BTreeSet<GapKey<'a>>,
    alternatives: BTreeSet<Membership<'a>>,
    witnesses: BTreeSet<(&'a Found, &'a BTreeSet<Pick>, &'a [Witness])>,
}

fn summary(answer: &Answer) -> Summary<'_> {
    let mut result = Summary::default();
    for outcome in &answer.outcomes {
        for (picks, branch) in outcome.combinations.iter().zip(&outcome.subtotals) {
            for (subtotal, reasons) in branch {
                result
                    .subtotals
                    .insert((picks, subtotal), (reasons.supports(), reasons.truncated()));
                result
                    .subtotal_witnesses
                    .insert((picks, subtotal, reasons.witnesses()));
            }
        }
        for (cause, reasons) in &outcome.sum_refusal {
            for picks in &outcome.combinations {
                result
                    .refusals
                    .insert((picks, cause), (reasons.supports(), reasons.truncated()));
                result
                    .refusal_witnesses
                    .insert((picks, cause, reasons.witnesses()));
            }
        }
        for (index, (found, reasons)) in outcome.found.iter().enumerate() {
            let ways = result.findings.entry(found).or_default();
            ways.insert((reasons.supports(), reasons.truncated()));
            for (n, picks) in outcome.combinations.iter().enumerate() {
                let local = outcome
                    .by_combination
                    .get(n)
                    .map_or(reasons, |row| &row[index]);
                result.witnesses.insert((found, picks, local.witnesses()));
                if !picks.is_empty() {
                    result
                        .conditional
                        .entry(found)
                        .or_default()
                        .insert((picks, (local.supports(), local.truncated())));
                }
            }
        }
        result.gaps.extend(outcome.gaps.iter().map(gap_key));
        if outcome.combinations.iter().any(|picks| !picks.is_empty()) {
            result.alternatives.insert(Membership {
                combinations: outcome.combinations.iter().collect(),
                findings: outcome.found.iter().map(|(found, _)| found).collect(),
                gaps: outcome.gaps.iter().map(gap_key).collect(),
            });
        }
    }
    result
}

/// A second statement of an existing choice can change enumeration order.
/// Compare each combination with its own grounds independently of that order.
pub(crate) fn differs(a: &Answer, b: &Answer) -> bool {
    a.conflicts != b.conflicts
        || a.contradiction_evidence != b.contradiction_evidence
        || a.relevant != b.relevant
        || (a.outcomes != b.outcomes && summary(a) != summary(b))
}

fn changes(a: &Answer, b: &Answer) -> Value {
    let before = summary(a);
    let after = summary(b);
    // Equal prefixes are inconclusive when either list is incomplete.
    let mut supports = Some(false);
    let mut conditional = Some(false);
    for (key, ways) in &before.findings {
        let Some(other) = after.findings.get(key) else {
            continue;
        };
        if ways != other {
            supports = Some(true);
        } else if supports != Some(true) && ways.iter().any(|(_, cut)| *cut) {
            supports = None;
        }
        let local = before.conditional.get(key);
        if local != after.conditional.get(key) {
            conditional = Some(true);
        } else if conditional != Some(true) && local.into_iter().flatten().any(|(_, (_, cut))| *cut)
        {
            conditional = None;
        }
    }
    let mut compare_grounds = |ways: Reported<'_>, other: Reported<'_>, has_choices: bool| {
        let compare = |changed: &mut Option<bool>| {
            if ways != other {
                *changed = Some(true);
            } else if ways.1 && *changed != Some(true) {
                *changed = None;
            }
        };
        compare(&mut supports);
        if has_choices {
            compare(&mut conditional);
        }
    };
    for (key, ways) in &before.refusals {
        if let Some(other) = after.refusals.get(key) {
            compare_grounds(*ways, *other, !key.0.is_empty());
        }
    }
    for (key, ways) in &before.subtotals {
        if let Some(other) = after.subtotals.get(key) {
            compare_grounds(*ways, *other, !key.0.is_empty());
        }
    }
    json!({
        "refusal": !before.refusals.keys().eq(after.refusals.keys()),
        "findings": !before.findings.keys().eq(after.findings.keys()),
        "supports": supports,
        "witnesses": before.witnesses != after.witnesses || before.refusal_witnesses != after.refusal_witnesses || before.subtotal_witnesses != after.subtotal_witnesses || a.contradiction_evidence != b.contradiction_evidence,
        "conditional_supports": conditional,
        "alternatives": before.alternatives != after.alternatives,
        "gaps": before.gaps != after.gaps,
        "conflicts": a.conflicts != b.conflicts,
        "relevant": a.relevant != b.relevant,
    })
}
