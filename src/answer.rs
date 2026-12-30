//! Answers a question for every combination of alternatives that can hold together.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::evaluate::{
    CALENDAR, Conflict, Diagnostics, Endless, Evaluator, Fact, Gap, Model, Reasons, Row, Subtotals,
    SumCauses, Support, WitnessOrder, opposite,
};
use crate::extent::Holds;
use crate::index::{self, Pattern};
use crate::record::*;
use crate::select::Selection;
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
    /// Optional relation defining the counting unit of a single sum.
    pub once_per: Option<String>,
}

impl Question {
    /// Look up the targets and their identities as for a count, independently
    /// of the amount. An inner join here would lose entries without a target.
    pub(crate) fn probes(&self) -> Cow<'_, [Condition]> {
        let (Some(property), [Condition::Sum { item, of, .. }]) =
            (&self.once_per, self.conditions.as_slice())
        else {
            return Cow::Borrowed(&self.conditions);
        };
        // These private variable names cannot occur in the notation.
        let counted = Term::Variable("\0target".into());
        let mut linked = of.clone();
        linked.push(Condition::Stated {
            subject: item.clone(),
            property: property.clone(),
            value: Expression::Term(counted.clone()),
            denied: false,
            within: None,
        });
        // The output name of the sum can also be a local variable inside it.
        // Resolve links before that name is bound to the total.
        let links = Condition::Count {
            result: "\0count".into(),
            counted,
            of: linked,
        };
        Cow::Owned(vec![links, self.conditions[0].clone()])
    }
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
    /// For merged outcomes only, the original grounds indexed by combination
    /// then finding. An unmerged outcome already stores them in `found`.
    pub by_combination: Vec<Vec<Reasons>>,
    /// What was found, each with its reasons. If nothing was found, the database
    /// has no answer, which says nothing about the past.
    pub found: Vec<(Found, Reasons)>,
    pub gaps: BTreeSet<Gap>,
    /// One set for each combination, including those without a subtotal.
    pub subtotals: Vec<Subtotals>,
    /// A refusal to add these operands under this combination of readings.
    pub sum_refusal: SumCauses,
}

/// Choice triggers index groups by first use. Multiple disputes can share a group.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Relevance {
    pub groups: Vec<Support>,
    pub steps: Vec<Expansion>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expansion {
    pub via: Trigger,
    pub added: Support,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trigger {
    Choice(usize),
    ChoiceMember(Id, usize),
    Dispute(Support),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// Different answers under different combinations. If there is none, all
    /// combinations are contradictory.
    pub outcomes: Vec<Outcome>,
    /// Smallest sets of interpretations that cannot hold together and thereby
    /// ruled out a combination.
    pub conflicts: BTreeSet<Support>,
    /// One proof per rejected combination, even when the same readings conflict.
    pub contradiction_evidence: BTreeMap<BTreeSet<Pick>, Conflict>,
    /// The interpretations that matter for the question.
    pub relevant: BTreeSet<Id>,
    pub relevance: Relevance,
    pub effort: Effort,
}

/// What it took to find an answer. The numbers are the same on every computer, so
/// that they show whether a change makes the kernel look at more or at less.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Effort {
    /// Interpretations looked at to find out which matter.
    pub selected: usize,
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
    InvalidCountingUnit,
}

impl Refusal {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Invalid(_) => "invalid",
            Self::UnknownName(_) => "unknown_name",
            Self::TooManyCombinations => "too_many_combinations",
            Self::EndlessRules => "evaluation_limit",
            Self::CircularCount => "circular_count",
            Self::InvalidCountingUnit => "invalid_counting_unit",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(reason) => write!(f, "{reason}"),
            Self::UnknownName(name) => write!(f, "no record mentions {name}"),
            Self::TooManyCombinations => write!(f, "too many open choices bear on this question"),
            Self::EndlessRules => write!(f, "the rules lead to ever new values or to too many"),
            Self::CircularCount => write!(f, "a rule counts what depends on its own result"),
            Self::InvalidCountingUnit => write!(f, "once per requires a single sum"),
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

/// Looks up what can affect the answer and evaluates only that.
pub fn ask(view: &View, question: &Question) -> Result<Answer, Refusal> {
    ask_in(view, question, false, WitnessOrder::First)
}

/// Evaluates the whole collection. The answer has to be the same as that of [`ask`],
/// which is how the selection is tested.
pub fn ask_everything(view: &View, question: &Question) -> Result<Answer, Refusal> {
    ask_in(view, question, true, WitnessOrder::First)
}

pub(crate) fn check(view: &View, question: &Question) -> Result<(), Refusal> {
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
    if question.once_per.is_some()
        && !matches!(question.conditions.as_slice(), [Condition::Sum { .. }])
    {
        return Err(Refusal::InvalidCountingUnit);
    }
    check_names(state, &question.probes())
}

pub(crate) fn ask_in(
    view: &View,
    question: &Question,
    whole: bool,
    order: WitnessOrder,
) -> Result<Answer, Refusal> {
    check(view, question)?;
    let selection = if whole {
        Selection::everything(view)
    } else {
        Selection::of(view, question)
    };
    let reach = reach(view.state(), &selection, question)?;
    exact(
        view,
        question,
        &selection,
        reach,
        &mut BTreeMap::new(),
        order,
    )
}

/// Gap suppression is the one lookup outside the selected interpretations.
/// Remember its result even when the answer no longer shows the gap.
pub(crate) fn calendar_elsewhere(view: &View, relevant: &BTreeSet<Id>, style: &Id) -> bool {
    let calendar = Pattern {
        property: Some(CALENDAR.into()),
        subject: Some(style.clone()),
        ..Pattern::default()
    };
    view.state()
        .statements(&calendar)
        .into_iter()
        .any(|(id, _)| !relevant.contains(&id) && view.unusable(&id).is_none())
}

#[cfg(test)]
thread_local! {
    pub(crate) static EVALUATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(crate) struct Reach {
    pub relevant: BTreeSet<Id>,
    pub relevance: Relevance,
    pub choices: Vec<Choice>,
    pub search: usize,
}

pub(crate) fn reach(
    state: &State,
    selection: &Selection,
    question: &Question,
) -> Result<Reach, Refusal> {
    let mut reach = relevant(state, selection, question)?;
    // Whatever is only looked at has not been followed any further. If it matters, the
    // search has overlooked how, and may have missed something else.
    debug_assert!(
        (selection.accepted.as_ref())
            .is_none_or(|known| reach.relevant.iter().all(|id| known.contains(id))),
        "of {:?} only {:?} were accepted",
        reach.relevant,
        selection.accepted
    );
    reach.search += selection.steps;
    Ok(reach)
}

pub(crate) fn exact(
    view: &View,
    question: &Question,
    selection: &Selection,
    reach: Reach,
    calendars: &mut BTreeMap<Id, bool>,
    order: WitnessOrder,
) -> Result<Answer, Refusal> {
    #[cfg(test)]
    EVALUATIONS.set(EVALUATIONS.get() + 1);
    let state = view.state();
    let Reach {
        relevant,
        relevance,
        choices,
        search,
    } = reach;
    let mut effort = Effort {
        selected: selection.usable.len(),
        combinations: 0,
        search,
        steps: 0,
    };
    // Somebody says something about this style of dating that does not matter here.
    let mut left_out = |style: &Id| {
        *calendars
            .entry(style.clone())
            .or_insert_with(|| calendar_elsewhere(view, &relevant, style))
    };
    let mut combinations: Vec<(Vec<Option<Id>>, Part)> = Vec::new();
    let mut contradiction_evidence = BTreeMap::new();
    for picks in combine(state, &choices)? {
        let Some(active) = activate(state, &relevant, &choices, &picks) else {
            continue;
        };
        effort.combinations += 1;
        match evaluate(
            state,
            &active,
            selection,
            question,
            &mut effort.steps,
            order,
        )? {
            Ok(mut part) => {
                // What was left out as irrelevant is no gap.
                part.1
                    .gaps
                    .retain(|gap| !matches!(gap, Gap::StyleOfDating(style) if left_out(style)));
                combinations.push((picks, part));
            }
            Err(conflict) => {
                let proof = *conflict;
                let branch = choices
                    .iter()
                    .zip(&picks)
                    .map(|(choice, pick)| named(choice, pick))
                    .collect();
                contradiction_evidence.insert(branch, proof);
            }
        }
    }
    Ok(Answer {
        outcomes: summarise(&choices, combinations),
        conflicts: contradiction_evidence
            .values()
            .map(|proof| proof.grounds.clone())
            .collect(),
        contradiction_evidence,
        relevant,
        relevance,
        effort,
    })
}

type Part = (Vec<(Found, Reasons)>, Diagnostics, SumCauses);

/// Everything that follows if exactly these interpretations hold, or the
/// interpretations behind a contradiction.
pub fn consequences(
    state: &State,
    active: &BTreeSet<Id>,
) -> Result<Result<Vec<Fact>, Support>, Refusal> {
    let model = Evaluator::new(state, active, None, true)?.derive(&mut BTreeSet::new())?;
    Ok(match model.conflicts.first() {
        Some(conflict) => Err(conflict.clone()),
        None => Ok(model.facts),
    })
}

fn evaluate(
    state: &State,
    active: &BTreeSet<Id>,
    selection: &Selection,
    question: &Question,
    steps: &mut usize,
    order: WitnessOrder,
) -> Result<Result<Part, Box<Conflict>>, Refusal> {
    let mut gaps = Diagnostics::default();
    let reported = selection.reported.as_ref();
    let model = Evaluator::new(state, active, reported, true)?.derive_in(&mut gaps, order)?;
    if let Some(conflict) = model.first_conflict.as_ref() {
        *steps += model.effort();
        let proof = smallest(state, selection, &model, conflict.clone(), steps)?;
        return Ok(Err(Box::new(proof)));
    }
    let start = Row::showing(&question.select);
    let mut refusal = SumCauses::new();
    let mut rows: Vec<(bool, Row)> = Vec::new();
    // Denials of a single statement are found as such.
    let keep_failed = !matches!(
        question.conditions.as_slice(),
        [Condition::Stated { denied: false, .. }]
    );
    for (denied, conditions) in both_sides(question) {
        let found = if let Some(key) = &question.once_per {
            model
                .sum(&conditions[0], &start, &mut gaps, Some((key, &mut refusal)))
                .into_iter()
                .collect()
        } else if keep_failed {
            let (mut rows, undecided) = model.decide_with(&conditions, start.clone(), &mut gaps);
            rows.retain(|row| row.holds != Holds::No || !undecided);
            rows
        } else {
            model.solve_with(&conditions, start.clone(), &mut gaps)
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
        if row
            .values
            .keys()
            .any(|name| !question.select.contains(name))
        {
            row.record_application(None);
        }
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
    // Before version 8 these causes were grouped without local bindings.
    if !matches!(order, WitnessOrder::First) {
        for reasons in refusal.values_mut() {
            reasons.omit_applications();
        }
    }
    Ok(Ok((found.into_iter().collect(), gaps, refusal)))
}

/// Whoever asks for a statement also wants to know if someone denies it.
fn both_sides(question: &Question) -> Vec<(bool, Vec<Condition>)> {
    let mut sides = vec![(false, question.conditions.clone())];
    if let [condition @ Condition::Stated { denied: false, .. }] = question.conditions.as_slice() {
        sides.push((true, vec![opposite(condition)]));
    }
    sides
}

fn expand(
    found: &mut Support,
    steps: &mut Vec<Expansion>,
    more: &Support,
    via: impl FnOnce() -> Trigger,
) {
    let added = more - &*found;
    if !added.is_empty() {
        found.extend(added.iter().cloned());
        steps.push(Expansion { via: via(), added });
    }
}

/// Finds the interpretations that can influence the answer, and the open choices
/// among them, including whatever might contradict these interpretations.
fn relevant(state: &State, selection: &Selection, question: &Question) -> Result<Reach, Refusal> {
    let mut ignored = BTreeSet::new();
    let reported = selection.reported.as_ref();
    let model = Evaluator::new(state, &selection.usable, reported, false)?.derive(&mut ignored)?;
    let mut found = BTreeSet::new();
    let start = Row::showing(&question.select);
    let probes = if question.once_per.is_some() {
        vec![(false, question.probes().into_owned())]
    } else {
        both_sides(question)
    };
    for (_, conditions) in probes {
        for row in model.decide(&conditions, start.clone(), &mut ignored).0 {
            found.extend(row.reasons.everything().iter().cloned());
            if question.once_per.is_some()
                && let Some(apart) = model.never_together(&row.within, &row.within)
            {
                found.extend(apart.everything().iter().cloned());
            }
        }
    }
    if model.exhausted() {
        return Err(Refusal::EndlessRules);
    }
    let mut choices: Vec<Choice> = Vec::new();
    let mut relevance = Relevance::default();
    let mut member_of = BTreeMap::new();
    let mut search = model.effort();
    loop {
        let before = (found.len(), choices.len());
        for choice in &selection.choices {
            if !choices.contains(choice) && !choice.members.is_disjoint(&found) {
                choices.push(choice.clone());
            }
        }
        // A choice already visited has contributed its full closure. Keep
        // the search explanation independent of branch enumeration order.
        let fresh: BTreeSet<_> = choices[before.1..].iter().map(|c| &c.members).collect();
        for members in fresh {
            let closure = members
                .iter()
                .flat_map(|member| state.closure(member))
                .collect();
            let group = relevance.groups.len();
            for id in members {
                member_of.entry(id.clone()).or_insert(group);
            }
            relevance.groups.push(members.clone());
            expand(&mut found, &mut relevance.steps, &closure, || {
                Trigger::Choice(group)
            });
        }
        // An answer is affected if what it rests on also leads to something that is
        // contradicted elsewhere. Merely sharing a premise with a dispute does not
        // affect it. For the members of a choice even that matters, because a
        // contradiction can rule them out.
        let mut unresolved = false;
        for dispute in &model.disputes {
            let all = dispute.everything();
            if all.is_subset(&found) {
                continue;
            }
            if let Some(side) = dispute.supports().iter().find(|way| way.is_subset(&found)) {
                expand(&mut found, &mut relevance.steps, all, || {
                    Trigger::Dispute(side.clone())
                });
            } else if let Some((id, &group)) = all.iter().find_map(|id| member_of.get_key_value(id))
            {
                expand(&mut found, &mut relevance.steps, all, || {
                    Trigger::ChoiceMember(id.clone(), group)
                });
            } else if dispute.truncated() && !dispute.everything().is_disjoint(&found) {
                unresolved = true;
            }
        }
        if before != (found.len(), choices.len()) {
            continue;
        }
        // A shared premise hints at a hidden way but cannot establish it.
        // Check all such ways together once the visible ways stop adding scope.
        if unresolved {
            let replay = Evaluator::replay(state, &selection.usable, reported, &found)?
                .derive(&mut ignored)?;
            search += replay.effort();
            for dispute in &replay.disputes {
                if let Some(side) = dispute.covered_way() {
                    expand(
                        &mut found,
                        &mut relevance.steps,
                        dispute.everything(),
                        || Trigger::Dispute(side.clone()),
                    );
                }
            }
            if found.len() != before.0 {
                continue;
            }
        }
        return Ok(Reach {
            relevant: found,
            choices,
            relevance,
            search,
        });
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
fn smallest<'a>(
    state: &'a State,
    selection: &Selection,
    original: &Model<'a>,
    mut conflict: Conflict,
    steps: &mut usize,
) -> Result<Conflict, Refusal> {
    // A count or a complete record concludes something else if part of what it saw
    // is missing. Then a smaller set could contradict itself for another reason.
    let interpretations = conflict
        .grounds
        .iter()
        .filter_map(|id| state.interpretation(id));
    if interpretations
        .flat_map(|one| &one.claims)
        .any(Claim::depends_on_what_is_missing)
    {
        return Ok(conflict);
    }
    for id in &conflict.grounds.clone() {
        let without: Support = conflict
            .grounds
            .iter()
            .filter(|other| !state.closure(other).contains(id))
            .cloned()
            .collect();
        if without.len() == conflict.grounds.len() {
            continue;
        }
        let reported = selection.reported.as_ref();
        let model = Evaluator::new(state, &without, reported, true)?
            .keep_context_limits(original)
            .derive(&mut BTreeSet::new())?;
        // A trial can make a date usable or widen a narrowed range. Only
        // a proof that also held before the trial explains this exclusion.
        let prior = original.effort();
        if let Some(reduced) = &model.first_conflict
            && original.permits_reduction(reduced)
        {
            conflict = reduced.clone();
        }
        *steps += model.effort() + (original.effort() - prior);
    }
    Ok(conflict)
}

fn named(choice: &Choice, pick: &Option<Id>) -> Pick {
    match pick {
        Some(member) => Pick::Member(member.clone()),
        None => Pick::Neither(choice.members.clone()),
    }
}

/// Groups combinations with equal answers and names only the choices that make a
/// difference.
fn summarise(choices: &[Choice], combinations: Vec<(Vec<Option<Id>>, Part)>) -> Vec<Outcome> {
    let same = |a: &Part, b: &Part| {
        a.2 == b.2
            && a.1.gaps == b.1.gaps
            && a.0.len() == b.0.len()
            && a.0.iter().zip(&b.0).all(|(x, y)| x.0 == y.0)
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
    let named = |picks: &[Option<Id>], at: usize| named(&choices[at], &picks[at]);
    let mut outcomes: Vec<Outcome> = Vec::new();
    for (picks, part) in combinations {
        let under: BTreeSet<Pick> = kept.iter().map(|at| named(&picks, *at)).collect();
        let all: BTreeSet<Pick> = (0..choices.len()).map(|at| named(&picks, at)).collect();
        let known = outcomes.iter_mut().find(|outcome| {
            outcome.sum_refusal == part.2
                && outcome.gaps == part.1.gaps
                && outcome.found.len() == part.0.len()
                && outcome.found.iter().zip(&part.0).all(|(x, y)| x.0 == y.0)
        });
        match known {
            None => outcomes.push(Outcome {
                under: vec![under],
                combinations: vec![all],
                by_combination: Vec::new(),
                found: part.0,
                gaps: part.1.gaps,
                subtotals: vec![part.1.subtotals],
                sum_refusal: part.2,
            }),
            Some(outcome) => {
                if !outcome.under.contains(&under) {
                    outcome.under.push(under);
                }
                // Equal values can follow from different premises. Preserve the
                // association before taking the union for the short text answer.
                let grounds = |rows: &[(Found, Reasons)]| {
                    rows.iter().map(|(_, reasons)| reasons.clone()).collect()
                };
                if outcome.by_combination.is_empty() {
                    outcome.by_combination.push(grounds(&outcome.found));
                }
                outcome.by_combination.push(grounds(&part.0));
                outcome.subtotals.push(part.1.subtotals);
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
    let unknown = index::names(conditions)
        .into_iter()
        .find(|name| !state.index().mentions(name) && !state.contains(&Id::from(name.as_str())));
    unknown.map_or(Ok(()), |name| Err(Refusal::UnknownName(name)))
}
