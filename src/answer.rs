//! Answers a question for every combination of alternatives that can hold together.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::evaluate::{CALENDAR, Endless, Evaluator, Fact, Gap, IS, Reasons, Row, Support};
use crate::extent::Holds;
use crate::record::*;
use crate::state::{Invalid, State};
use crate::value::Value;
use crate::view::{Choice, View};

const MAX_COMBINATIONS: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// The variables to report. A question without any asks whether the
    /// conditions are met.
    pub select: Vec<String>,
    pub conditions: Vec<Condition>,
}

/// One decision of an open choice.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pick {
    Member(Id),
    /// None of these interpretations holds.
    Neither(BTreeSet<Id>),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Found {
    pub values: BTreeMap<String, Value>,
    /// The opposite of what was asked is stated.
    pub denied: bool,
    pub within: BTreeSet<Id>,
    /// `Possibly` if it depends on numbers or dates that are not known exactly.
    /// `No` if a comparison in the question is certainly false.
    pub holds: Holds,
}

/// What follows under some combinations of alternatives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The combinations, reduced to the choices on which the answer depends. A
    /// single empty combination means that no open choice matters.
    pub under: Vec<BTreeSet<Pick>>,
    /// The same combinations with every open choice that bears on the question.
    pub combinations: Vec<BTreeSet<Pick>>,
    /// What was found, each with its reasons. If nothing was found, the database
    /// has no answer, which says nothing about the past.
    pub found: Vec<(Found, Reasons)>,
    pub gaps: BTreeSet<Gap>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// Different answers under different combinations. If there is none, all
    /// combinations are contradictory.
    pub outcomes: Vec<Outcome>,
    /// Smallest sets of interpretations that cannot hold together and thereby
    /// ruled out a combination.
    pub conflicts: BTreeSet<Support>,
    pub effort: Effort,
}

/// What it took to find an answer. The numbers are the same on every computer, so
/// that they show whether a change makes the kernel look at more or at less.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Effort {
    /// Interpretations looked at to find out which matter.
    pub usable: usize,
    /// Interpretations that matter for the question.
    pub relevant: usize,
    pub combinations: usize,
    /// Facts looked at in the search for what matters, and then for the answer.
    pub search: usize,
    pub steps: usize,
}

/// The question has no meaningful answer or cannot be evaluated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    Invalid(Invalid),
    /// No record ever mentions this name, so silence about it means nothing.
    UnknownName(String),
    TooManyCombinations,
    EndlessRules,
    CircularCount,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "{reason}"),
            Self::UnknownName(name) => write!(f, "no record mentions {name}"),
            Self::TooManyCombinations => write!(f, "too many open choices bear on this question"),
            Self::EndlessRules => write!(f, "the rules lead to ever new values or to too many"),
            Self::CircularCount => write!(f, "a rule counts what depends on its own result"),
        }
    }
}

impl std::error::Error for Refusal {}

impl From<Endless> for Refusal {
    fn from(endless: Endless) -> Self {
        match endless {
            Endless::Rules => Self::EndlessRules,
            Endless::Count => Self::CircularCount,
        }
    }
}

pub fn ask(view: &View, question: &Question) -> Result<Answer, Refusal> {
    let state = view.state();
    let mut bound = BTreeSet::new();
    if let Some(id) = view.unknown() {
        return Err(Refusal::UnknownName(id.to_string()));
    }
    state
        .check_conditions(&question.conditions, &mut bound)
        .map_err(Refusal::Invalid)?;
    if let Some(name) = question.select.iter().find(|name| !bound.contains(*name)) {
        return Err(Refusal::Invalid(Invalid::Unbound(name.clone())));
    }
    check_names(state, &question.conditions)?;

    let usable = view.usable();
    let (relevant, choices, search) = relevant(view, &usable, question)?;
    let mut effort = Effort {
        usable: usable.len(),
        relevant: relevant.len(),
        search,
        ..Effort::default()
    };
    let left_out: BTreeSet<&Id> = usable
        .difference(&relevant)
        .filter_map(|id| state.interpretation(id))
        .flat_map(|interpretation| &interpretation.claims)
        .filter_map(|claim| match claim {
            Claim::Statement(statement) if statement.property == CALENDAR => {
                Some(&statement.subject)
            }
            _ => None,
        })
        .collect();
    let mut combinations: Vec<(Vec<Option<Id>>, Part)> = Vec::new();
    let mut conflicts = BTreeSet::new();
    for picks in combine(state, &choices)? {
        let Some(active) = activate(state, &relevant, &choices, &picks) else {
            continue;
        };
        effort.combinations += 1;
        match evaluate(state, &active, question, &mut effort.steps)? {
            Ok(mut part) => {
                // What was left out as irrelevant is no gap.
                part.1.retain(
                    |gap| !matches!(gap, Gap::StyleOfDating(style) if left_out.contains(style)),
                );
                combinations.push((picks, part));
            }
            Err(conflict) => {
                conflicts.insert(smallest(state, conflict)?);
            }
        }
    }
    Ok(Answer {
        outcomes: summarise(&choices, combinations),
        conflicts,
        effort,
    })
}

type Part = (Vec<(Found, Reasons)>, BTreeSet<Gap>);

/// Everything that follows if exactly these interpretations hold, or the
/// interpretations behind a contradiction.
pub fn consequences(
    state: &State,
    active: &BTreeSet<Id>,
) -> Result<Result<Vec<Fact>, Support>, Refusal> {
    let model = Evaluator::new(state, active, true)?.derive(&mut BTreeSet::new())?;
    Ok(match model.conflicts.first() {
        Some(conflict) => Err(conflict.clone()),
        None => Ok(model.facts),
    })
}

fn evaluate(
    state: &State,
    active: &BTreeSet<Id>,
    question: &Question,
    steps: &mut usize,
) -> Result<Result<Part, Support>, Refusal> {
    let mut gaps = BTreeSet::new();
    let model = Evaluator::new(state, active, true)?.derive(&mut gaps)?;
    if let Some(conflict) = model.conflicts.first() {
        *steps += model.effort();
        return Ok(Err(conflict.clone()));
    }
    let start = Row::showing(&question.select);
    let mut rows: Vec<(bool, Row)> = Vec::new();
    // Denials of a single statement are found as such.
    let keep_failed = !matches!(
        question.conditions.as_slice(),
        [Condition::Stated { denied: false, .. }]
    );
    for (denied, conditions) in both_sides(question) {
        let found = if keep_failed {
            let (mut rows, undecided) = model.decide(&conditions, start.clone(), &mut gaps);
            rows.retain(|row| row.holds != Holds::No || !undecided);
            rows
        } else {
            model.solve(&conditions, start.clone(), &mut gaps)
        };
        rows.extend(found.into_iter().map(|row| (denied, row)));
    }
    *steps += model.effort();
    if model.exhausted() {
        return Err(Refusal::EndlessRules);
    }
    if rows.iter().any(|(_, row)| row.holds != Holds::No) {
        rows.retain(|(_, row)| row.holds != Holds::No);
    }
    let mut found: BTreeMap<Found, Reasons> = BTreeMap::new();
    for (denied, mut row) in rows {
        row.values.retain(|name, _| question.select.contains(name));
        for value in row.values.values() {
            model.note_undated(value, &mut gaps);
        }
        let key = Found {
            values: row.values,
            denied,
            within: row.within,
            holds: row.holds,
        };
        found
            .entry(key)
            .and_modify(|known| *known = known.or(&row.reasons))
            .or_insert(row.reasons);
    }
    // What certainly holds or is certainly denied need not be listed as possible.
    let certain: Vec<Found> = found
        .keys()
        .filter(|found| found.holds == Holds::Yes)
        .cloned()
        .collect();
    found.retain(|key, _| {
        let settled = |denied| {
            certain.contains(&Found {
                holds: Holds::Yes,
                denied,
                ..key.clone()
            })
        };
        key.holds == Holds::Yes || !(settled(true) || settled(false))
    });
    Ok(Ok((found.into_iter().collect(), gaps)))
}

/// Whoever asks for a statement also wants to know if someone denies it.
fn both_sides(question: &Question) -> Vec<(bool, Vec<Condition>)> {
    let mut sides = vec![(false, question.conditions.clone())];
    if let [
        Condition::Stated {
            subject,
            property,
            value,
            denied: false,
            within,
        },
    ] = question.conditions.as_slice()
    {
        let opposite = Condition::Stated {
            subject: subject.clone(),
            property: property.clone(),
            value: value.clone(),
            denied: true,
            within: within.clone(),
        };
        sides.push((true, vec![opposite]));
    }
    sides
}

/// Finds the interpretations that can influence the answer, and the open choices
/// among them, including whatever might contradict these interpretations.
fn relevant(
    view: &View,
    usable: &BTreeSet<Id>,
    question: &Question,
) -> Result<(BTreeSet<Id>, Vec<Choice>, usize), Refusal> {
    let state = view.state();
    let mut ignored = BTreeSet::new();
    let model = Evaluator::new(state, usable, false)?.derive(&mut ignored)?;
    let mut found = BTreeSet::new();
    let start = Row::showing(&question.select);
    for (_, conditions) in both_sides(question) {
        for row in model.decide(&conditions, start.clone(), &mut ignored).0 {
            found.extend(row.reasons.everything().iter().cloned());
        }
    }
    if model.exhausted() {
        return Err(Refusal::EndlessRules);
    }
    let mut choices: Vec<Choice> = Vec::new();
    loop {
        let before = (found.len(), choices.len());
        for choice in view.choices() {
            if !choices.contains(choice) && !choice.members.is_disjoint(&found) {
                choices.push(choice.clone());
            }
        }
        for member in choices.iter().flat_map(|choice| &choice.members) {
            found.extend(state.closure(member));
        }
        // An answer is affected if what it rests on also leads to something that is
        // contradicted elsewhere. Merely sharing a premise with a dispute does not
        // affect it. For the members of a choice even that matters, because a
        // contradiction can rule them out.
        for dispute in &model.disputes {
            let members = choices.iter().flat_map(|choice| &choice.members);
            if dispute.follow_from(&found)
                || members
                    .into_iter()
                    .any(|id| dispute.everything().contains(id))
            {
                found.extend(dispute.everything().iter().cloned());
            }
        }
        if before == (found.len(), choices.len()) {
            return Ok((found, choices, model.effort()));
        }
    }
}

fn combine(state: &State, choices: &[Choice]) -> Result<Vec<Vec<Option<Id>>>, Refusal> {
    let mut all: Vec<Vec<Option<Id>>> = vec![Vec::new()];
    let members: BTreeSet<&Id> = choices.iter().flat_map(|choice| &choice.members).collect();
    // Of a complete list one member holds, unless each depends on another choice.
    let depends = |id: &Id| {
        let closure = state.closure(id);
        closure
            .iter()
            .any(|premise| premise != id && members.contains(premise))
    };
    for choice in choices {
        let none = !choice.exhaustive || choice.members.iter().all(depends);
        let picks: Vec<Option<Id>> = choice
            .members
            .iter()
            .cloned()
            .map(Some)
            .chain(none.then_some(None))
            .collect();
        if all.len() * picks.len() > MAX_COMBINATIONS {
            return Err(Refusal::TooManyCombinations);
        }
        all = all
            .iter()
            .flat_map(|before| {
                picks
                    .iter()
                    .map(move |pick| before.iter().cloned().chain([pick.clone()]).collect())
            })
            .collect();
    }
    Ok(all)
}

/// The interpretations that hold under these picks, or `None` if the picks do not
/// fit together.
fn activate(
    state: &State,
    relevant: &BTreeSet<Id>,
    choices: &[Choice],
    picks: &[Option<Id>],
) -> Option<BTreeSet<Id>> {
    let dropped: BTreeSet<&Id> = choices
        .iter()
        .zip(picks)
        .flat_map(|(choice, pick)| {
            choice
                .members
                .iter()
                .filter(move |member| Some(*member) != pick.as_ref())
        })
        .collect();
    let falls = |id: &Id| {
        state
            .closure(id)
            .iter()
            .any(|premise| dropped.contains(premise))
    };
    for (choice, pick) in choices.iter().zip(picks) {
        let fits = match pick {
            Some(member) => !falls(member),
            // One of the members has to hold unless each lacks a premise.
            None => {
                !choice.exhaustive
                    || choice.members.iter().all(|member| {
                        state
                            .closure(member)
                            .iter()
                            .any(|premise| premise != member && dropped.contains(premise))
                    })
            }
        };
        if !fits {
            return None;
        }
    }
    Some(relevant.iter().filter(|id| !falls(id)).cloned().collect())
}

/// Leaves out what is not needed for the contradiction.
fn smallest(state: &State, conflict: Support) -> Result<Support, Refusal> {
    // A count or a complete record concludes something else if part of what it saw
    // is missing. Then a smaller set could contradict itself for another reason.
    let interpretations = conflict.iter().filter_map(|id| state.interpretation(id));
    if interpretations
        .flat_map(|one| &one.claims)
        .any(Claim::depends_on_what_is_missing)
    {
        return Ok(conflict);
    }
    let mut needed = conflict.clone();
    for id in &conflict {
        let without: Support = needed
            .iter()
            .filter(|other| !state.closure(other).contains(id))
            .cloned()
            .collect();
        if without.len() < needed.len() && consequences(state, &without)?.is_err() {
            needed = without;
        }
    }
    Ok(needed)
}

/// Groups combinations with equal answers and names only the choices that make a
/// difference.
fn summarise(choices: &[Choice], combinations: Vec<(Vec<Option<Id>>, Part)>) -> Vec<Outcome> {
    let same = |a: &Part, b: &Part| {
        a.1 == b.1 && a.0.len() == b.0.len() && a.0.iter().zip(&b.0).all(|(x, y)| x.0 == y.0)
    };
    let mut kept: Vec<usize> = (0..choices.len()).collect();
    for at in 0..choices.len() {
        let without: Vec<usize> = kept.iter().copied().filter(|other| *other != at).collect();
        let decided = combinations
            .iter()
            .enumerate()
            .all(|(from, (picks, part))| {
                combinations[from + 1..].iter().all(|(others, other)| {
                    without.iter().any(|at| picks[*at] != others[*at]) || same(part, other)
                })
            });
        if decided {
            kept = without;
        }
    }
    let named = |picks: &[Option<Id>], at: usize| match &picks[at] {
        Some(member) => Pick::Member(member.clone()),
        None => Pick::Neither(choices[at].members.clone()),
    };
    let mut outcomes: Vec<Outcome> = Vec::new();
    for (picks, part) in combinations {
        let under: BTreeSet<Pick> = kept.iter().map(|at| named(&picks, *at)).collect();
        let all: BTreeSet<Pick> = (0..choices.len()).map(|at| named(&picks, at)).collect();
        let known = outcomes.iter_mut().find(|outcome| {
            outcome.gaps == part.1
                && outcome.found.len() == part.0.len()
                && outcome.found.iter().zip(&part.0).all(|(x, y)| x.0 == y.0)
        });
        match known {
            None => outcomes.push(Outcome {
                under: vec![under],
                combinations: vec![all],
                found: part.0,
                gaps: part.1,
            }),
            Some(outcome) => {
                if !outcome.under.contains(&under) {
                    outcome.under.push(under);
                }
                outcome.combinations.push(all);
                for ((_, reasons), (_, more)) in outcome.found.iter_mut().zip(&part.0) {
                    *reasons = reasons.or(more);
                }
            }
        }
    }
    outcomes
}

/// A misspelt name would otherwise look like silence of the sources.
fn check_names(state: &State, conditions: &[Condition]) -> Result<(), Refusal> {
    let mut known = Names::default();
    // Every record can be asked whether two names belong to one thing.
    known.0.insert(IS.into());
    for interpretation in state.interpretations() {
        known.0.insert(interpretation.id.to_string());
        for claim in &interpretation.claims {
            match claim {
                Claim::Statement(statement) => known.statement(statement),
                Claim::Rule(rule) => {
                    known.term(&rule.subject);
                    known.0.insert(rule.property.clone());
                    known.expression(&rule.value);
                    known.conditions(&rule.conditions);
                }
                Claim::Single(property) => {
                    known.0.insert(property.clone());
                }
                Claim::Disjoint(_) => {}
                Claim::Distinct(things) => known.0.extend(things.iter().map(Id::to_string)),
                Claim::Complete {
                    subject,
                    property,
                    value,
                } => {
                    known.term(subject);
                    known.0.insert(property.clone());
                    known.term(value);
                }
            }
        }
    }
    for (id, statement) in state.reported() {
        known.0.insert(id.to_string());
        known.statement(statement);
        let reported = [
            "reports_subject",
            "reports_property",
            "reports_value",
            "reports_denial",
        ];
        known.0.extend(reported.map(String::from));
    }
    let mut asked = Names::default();
    asked.conditions(conditions);
    let unknown = asked.0.into_iter().find(|name| {
        let id = Id::from(name.as_str());
        !known.0.contains(name) && !state.contains(&id)
    });
    unknown.map_or(Ok(()), |name| Err(Refusal::UnknownName(name)))
}

#[derive(Default)]
struct Names(BTreeSet<String>);

impl Names {
    fn statement(&mut self, statement: &Statement) {
        self.0
            .extend([statement.subject.to_string(), statement.property.clone()]);
        self.value(&statement.value);
    }

    fn value(&mut self, value: &Value) {
        if let Value::Thing(id) = value {
            self.0.insert(id.to_string());
        }
    }

    fn term(&mut self, term: &Term) {
        if let Term::Fixed(value) = term {
            self.value(value);
        }
    }

    fn expression(&mut self, expression: &Expression) {
        match expression {
            Expression::Term(term) => self.term(term),
            Expression::Apply(_, arguments) => {
                arguments
                    .iter()
                    .for_each(|argument| self.expression(argument));
            }
            Expression::InUnit(number, _) => self.expression(number),
        }
    }

    fn conditions(&mut self, conditions: &[Condition]) {
        for condition in conditions {
            match condition {
                Condition::Stated {
                    subject,
                    property,
                    value,
                    ..
                } => {
                    self.term(subject);
                    self.0.insert(property.clone());
                    self.expression(value);
                }
                Condition::Compared(left, _, right) => {
                    self.expression(left);
                    self.expression(right);
                }
                Condition::Named(_, value) => self.expression(value),
                Condition::Count { of, .. } => self.conditions(of),
                Condition::Sum { property, of, .. } => {
                    self.0.insert(property.clone());
                    self.conditions(of);
                }
            }
        }
    }
}
