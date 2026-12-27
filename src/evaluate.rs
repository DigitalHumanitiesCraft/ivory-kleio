//! Derives what follows from a set of interpretations that are taken to hold.
//!
//! An exact evaluation yields facts, the reasons for each of them, and the
//! contradictions among them. A reach evaluation replaces every number and date
//! by an unknown one, takes all alternatives together and collects everything
//! that could contribute to a fact. It decides which interpretations matter for a
//! question, and errs only by including too many.

use std::collections::{BTreeMap, BTreeSet};

use num_traits::Zero;

use crate::calendar::{Calendar, NewYear};
use crate::extent::{Comparison, Extent, Holds, Interval, Number};
use crate::record::*;
use crate::state::State;
use crate::value::Value;

/// Identity: two names belong to one thing. A denial says that they do not.
pub const IS: &str = "is";
/// The calendar of a style of dating, `julian` or `gregorian`.
pub const CALENDAR: &str = "calendar";
/// The day on which its years begin, such as `03-25`.
pub const YEAR_BEGINS: &str = "year_begins";
/// The units in which days are counted when dates are calculated.
pub const DAY: &str = "day";
pub const YEAR: &str = "year";

const MAX_ROUNDS: usize = 500;
const MAX_FACTS: usize = 200_000;
/// Further ways to the same fact are left out of the explanation. The answer
/// itself does not depend on them.
const MAX_REASONS: usize = 32;

/// Interpretations that together lead to a fact, with all their premises.
pub type Support = BTreeSet<Id>;

/// Separate ways to one fact. None contains another.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reasons {
    ways: Vec<Support>,
    /// All interpretations of all ways, and in a reach evaluation also those that
    /// could change the fact.
    all: Support,
    /// Whether further ways were left out.
    cut: bool,
}

impl Reasons {
    fn one(support: Support) -> Self {
        Self {
            ways: vec![support.clone()],
            all: support,
            cut: false,
        }
    }

    pub fn supports(&self) -> &[Support] {
        &self.ways
    }

    fn first(&self) -> &Support {
        &self.ways[0]
    }

    pub(crate) fn everything(&self) -> &Support {
        &self.all
    }

    pub(crate) fn or(&self, other: &Self) -> Self {
        let ways = self.ways.iter().chain(&other.ways).cloned().collect();
        self.joined(other, ways)
    }

    fn and(&self, other: &Self) -> Self {
        let pairs = |a| other.ways.iter().map(move |b| a | b);
        self.joined(other, self.ways.iter().flat_map(pairs).collect())
    }

    /// Adds what could change the fact without being needed for it.
    fn beside(mut self, other: &Self) -> Self {
        self.all.extend(other.all.iter().cloned());
        self
    }

    /// Whether one of the ways is open to someone who accepts these interpretations.
    pub(crate) fn follow_from(&self, accepted: &Support) -> bool {
        self.ways.iter().any(|way| way.is_subset(accepted))
            || (self.cut && !self.all.is_disjoint(accepted))
    }

    fn joined(&self, other: &Self, mut ways: Vec<Support>) -> Self {
        ways.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
        let mut kept: Vec<Support> = Vec::new();
        let mut cut = self.cut || other.cut;
        for way in ways {
            if kept.iter().any(|known| known.is_subset(&way)) {
                continue;
            }
            if kept.len() == MAX_REASONS {
                cut = true;
                break;
            }
            kept.push(way);
        }
        Self {
            ways: kept,
            all: &self.all | &other.all,
            cut,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fact {
    pub subject: Id,
    pub property: String,
    pub value: Value,
    pub denied: bool,
    pub within: BTreeSet<Id>,
    /// `Possibly` if it follows only for some of the possible numbers.
    pub holds: Holds,
    pub reasons: Reasons,
}

impl Fact {
    fn says_same(&self, other: &Self) -> bool {
        (
            &self.subject,
            &self.property,
            &self.value,
            self.denied,
            &self.within,
            self.holds,
        ) == (
            &other.subject,
            &other.property,
            &other.value,
            other.denied,
            &other.within,
            other.holds,
        )
    }
}

/// One way to meet all conditions.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row {
    pub values: BTreeMap<String, Value>,
    /// Contexts to which the statements used are limited.
    pub within: BTreeSet<Id>,
    pub holds: Holds,
    pub reasons: Reasons,
}

/// Why something recorded could not be used.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
    /// The calendar or the beginning of the year is not established.
    StyleOfDating(Id),
    NoSuchDate(Id),
    /// Different units, or values of different kinds.
    Incomparable(Value, Value),
    Incalculable(Value, Value),
    /// Nothing was found to count or add, which does not mean zero.
    NothingFound,
    /// Adding both might add one thing twice.
    PossiblySame(Id, Id),
    /// Whether this belongs to the sum is open.
    PossiblyIncluded(Id),
    /// These have no usable value. The sum covers only the others.
    Incomplete {
        sum: Option<Value>,
        missing: BTreeSet<Id>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endless {
    /// The rules keep producing new values.
    Rules,
    /// A rule counts something that depends on its own result.
    Count,
}

pub struct Evaluator<'a> {
    state: &'a State,
    exact: bool,
    rules: Vec<(&'a Rule, Reasons, usize)>,
    levels: usize,
    singles: BTreeMap<&'a str, Reasons>,
    distinct: Vec<(&'a BTreeSet<Id>, Reasons)>,
    base: Vec<Fact>,
}

pub struct Model<'a> {
    state: &'a State,
    exact: bool,
    pub facts: Vec<Fact>,
    index: BTreeMap<(String, bool), Vec<usize>>,
    same: BTreeMap<Id, BTreeMap<Id, Reasons>>,
    different: BTreeMap<(Id, Id), Reasons>,
    /// Interpretations that contradict each other, in an exact evaluation.
    pub conflicts: Vec<Support>,
    /// What might contradict each other, in a reach evaluation. Each way leads to
    /// one of the sides.
    pub disputes: Vec<Reasons>,
}

impl<'a> Evaluator<'a> {
    pub fn new(state: &'a State, active: &BTreeSet<Id>, exact: bool) -> Result<Self, Endless> {
        let mut found = Self {
            state,
            exact,
            rules: Vec::new(),
            levels: 0,
            singles: BTreeMap::new(),
            distinct: Vec::new(),
            base: Vec::new(),
        };
        for (id, statement) in state.reported() {
            let mut add = |property: &str, value: Value| {
                found.base.push(Fact {
                    subject: id.clone(),
                    property: property.into(),
                    value,
                    denied: false,
                    within: BTreeSet::new(),
                    holds: Holds::Yes,
                    reasons: Reasons::one(Support::new()),
                });
            };
            add("reports_subject", Value::Thing(statement.subject.clone()));
            add("reports_property", Value::Text(statement.property.clone()));
            add("reports_value", statement.value.clone());
            let denial = if statement.denied { "yes" } else { "no" };
            add("reports_denial", Value::Text(denial.into()));
        }
        for interpretation in state.interpretations() {
            if !active.contains(&interpretation.id) {
                continue;
            }
            let reasons = Reasons::one(state.closure(&interpretation.id));
            for claim in &interpretation.claims {
                match claim {
                    Claim::Statement(statement) => found.base.push(Fact {
                        subject: statement.subject.clone(),
                        property: statement.property.clone(),
                        value: statement.value.clone(),
                        denied: statement.denied,
                        within: statement.within.clone(),
                        holds: Holds::Yes,
                        reasons: reasons.clone(),
                    }),
                    Claim::Rule(rule) => found.rules.push((rule, reasons.clone(), 0)),
                    Claim::Single(property) => {
                        let known = found.singles.get(property.as_str());
                        let joined = known.map_or(reasons.clone(), |r| r.or(&reasons));
                        found.singles.insert(property, joined);
                    }
                    Claim::Distinct(things) => found.distinct.push((things, reasons.clone())),
                }
            }
        }
        if exact {
            found.order_rules()?;
        }
        Ok(found)
    }

    /// A rule that counts has to wait until everything it counts is complete.
    fn order_rules(&mut self) -> Result<(), Endless> {
        let uses: Vec<(&str, Vec<(&str, bool)>)> = self
            .rules
            .iter()
            .map(|(rule, ..)| {
                // Sameness and styles of dating can affect every fact.
                let mut used = vec![(IS, false), (CALENDAR, false), (YEAR_BEGINS, false)];
                properties(&rule.conditions, false, &mut used);
                (rule.property.as_str(), used)
            })
            .collect();
        let mut level: BTreeMap<&str, usize> = BTreeMap::new();
        loop {
            let mut changed = false;
            for (concluded, used) in &uses {
                let needed = used
                    .iter()
                    .map(|(property, counted)| {
                        level.get(property).copied().unwrap_or(0) + usize::from(*counted)
                    })
                    .max()
                    .unwrap_or(0);
                let current = level.entry(concluded).or_insert(0);
                if needed > *current {
                    *current = needed;
                    changed = true;
                    if needed > uses.len() {
                        return Err(Endless::Count);
                    }
                }
            }
            if !changed {
                break;
            }
        }
        for (rule, _, at) in &mut self.rules {
            *at = level[rule.property.as_str()];
            self.levels = self.levels.max(*at);
        }
        Ok(())
    }

    pub fn derive(&self, gaps: &mut BTreeSet<Gap>) -> Result<Model<'a>, Endless> {
        // Gaps of an unfinished round can close in a later one, so only those of the
        // last round count.
        let mut unread = BTreeSet::new();
        let mut settled = self.base.clone();
        let mut model = self.build(settled.clone(), &mut unread);
        for level in 0..=self.levels {
            let mut derived: Vec<Fact> = Vec::new();
            for round in 0.. {
                if !model.conflicts.is_empty() && self.exact {
                    return Ok(model);
                }
                let mut open = BTreeSet::new();
                let mut next = merged(self.exact, self.apply_rules(level, &model, &mut open));
                // Ways found before remain valid. Dropping them could make rules
                // that refer to each other alternate between two explanations.
                for fact in &mut next {
                    if let Some(before) = derived.iter().find(|before| before.says_same(fact)) {
                        fact.reasons = fact.reasons.or(&before.reasons);
                    }
                }
                if next == derived {
                    gaps.extend(open);
                    break;
                }
                if round >= MAX_ROUNDS || next.len() > MAX_FACTS {
                    return Err(Endless::Rules);
                }
                derived = next;
                unread.clear();
                let facts = settled.iter().chain(&derived).cloned().collect();
                model = self.build(facts, &mut unread);
            }
            settled.extend(derived);
        }
        gaps.extend(unread);
        Ok(model)
    }

    fn apply_rules(&self, level: usize, model: &Model, gaps: &mut BTreeSet<Gap>) -> Vec<Fact> {
        let mut found = Vec::new();
        for (rule, reasons, at) in &self.rules {
            if *at != level {
                continue;
            }
            let start = Row {
                values: BTreeMap::new(),
                within: rule.within.clone(),
                holds: Holds::Yes,
                reasons: reasons.clone(),
            };
            for row in model.solve(&rule.conditions, vec![start], false, gaps) {
                let (Some(Value::Thing(subject)), Some(value)) = (
                    model.term(&rule.subject, &row),
                    model.compute(&rule.value, &row, gaps),
                ) else {
                    continue;
                };
                found.push(Fact {
                    subject,
                    property: rule.property.clone(),
                    value,
                    denied: rule.denied,
                    within: row.within,
                    // Whatever might hold matters for the reach of a question.
                    holds: if self.exact { row.holds } else { Holds::Yes },
                    reasons: row.reasons,
                });
            }
        }
        found
    }

    fn build(&self, facts: Vec<Fact>, gaps: &mut BTreeSet<Gap>) -> Model<'a> {
        let mut model = Model {
            state: self.state,
            exact: self.exact,
            facts: Vec::new(),
            index: BTreeMap::new(),
            same: BTreeMap::new(),
            different: BTreeMap::new(),
            conflicts: Vec::new(),
            disputes: Vec::new(),
        };
        let facts = merged(self.exact, facts);
        model.connect(&facts);
        self.separate(&mut model, &facts);
        let facts = self.resolve_dates(facts, gaps);
        let facts = self.narrow(facts, &mut model);
        self.find_denials(&facts, &mut model);
        for (at, fact) in facts.iter().enumerate() {
            let key = (fact.property.clone(), fact.denied);
            model.index.entry(key).or_default().push(at);
        }
        model.facts = facts;
        model
    }

    /// Collects which names belong to different things.
    fn separate(&self, model: &mut Model, facts: &[Fact]) {
        let mut add = |a: &Id, b: &Id, reasons: &Reasons| {
            let key = if a < b {
                (a.clone(), b.clone())
            } else {
                (b.clone(), a.clone())
            };
            let joined = match model.different.get(&key) {
                Some(known) => known.or(reasons),
                None => reasons.clone(),
            };
            model.different.insert(key, joined);
        };
        for (things, reasons) in &self.distinct {
            for a in *things {
                for b in things.range(a.clone()..).skip(1) {
                    add(a, b, reasons);
                }
            }
        }
        for fact in facts.iter().filter(|fact| is_identity(fact, true)) {
            if let Value::Thing(other) = &fact.value {
                add(&fact.subject, other, &fact.reasons);
            }
        }
        for ((a, b), reasons) in model.different.clone() {
            if a == b {
                model.clash(&[&reasons], None);
            } else if let Some(Some(same)) = model.sameness(&a, &b) {
                model.clash(&[&same, &reasons], None);
            }
        }
    }

    /// Turns dates as written into days, where their style is established.
    fn resolve_dates(&self, facts: Vec<Fact>, gaps: &mut BTreeSet<Gap>) -> Vec<Fact> {
        let mut styles: BTreeMap<(&Id, &str), Vec<(&str, &Reasons)>> = BTreeMap::new();
        for fact in &facts {
            if let Value::Text(text) = &fact.value
                && (fact.property == CALENDAR || fact.property == YEAR_BEGINS)
                && fact.holds == Holds::Yes
                && !fact.denied
            {
                let known = styles
                    .entry((&fact.subject, fact.property.as_str()))
                    .or_default();
                known.push((text, &fact.reasons));
            }
        }
        let resolved = facts.iter().map(|written| {
            let mut fact = written.clone();
            let Value::Dates { possible, style } = &written.value else {
                if !self.exact && fact.value.is_range() {
                    fact.value = Value::Unknown;
                }
                return fact;
            };
            let stated = |property| {
                styles
                    .get(&(style, property))
                    .map_or(&[][..], Vec::as_slice)
            };
            let (calendar, new_year) = (stated(CALENDAR), stated(YEAR_BEGINS));
            if !self.exact {
                for (_, reasons) in calendar.iter().chain(new_year) {
                    fact.reasons = fact.reasons.beside(reasons);
                }
                fact.value = Value::Unknown;
                return fact;
            }
            let ([(calendar, first)], [(new_year, second)]) = (calendar, new_year) else {
                gaps.insert(Gap::StyleOfDating(style.clone()));
                return fact;
            };
            let (Some(calendar), Some(new_year)) =
                (Calendar::parse(calendar), NewYear::parse(new_year))
            else {
                gaps.insert(Gap::StyleOfDating(style.clone()));
                return fact;
            };
            let intervals: Option<Vec<Interval>> = possible
                .iter()
                .map(|span| span.interval(calendar, new_year))
                .collect();
            match intervals.and_then(Extent::of) {
                Some(number) => {
                    fact.value = Value::days(number, calendar);
                    fact.reasons = fact.reasons.and(first).and(second);
                }
                None => {
                    gaps.insert(Gap::NoSuchDate(fact.subject.clone()));
                }
            }
            fact
        });
        merged(self.exact, resolved.collect())
    }

    /// Lets the values of single-valued properties narrow each other.
    fn narrow(&self, facts: Vec<Fact>, model: &mut Model) -> Vec<Fact> {
        let counts = |fact: &Fact| {
            self.singles.contains_key(fact.property.as_str())
                && !fact.denied
                && fact.holds == Holds::Yes
                && !matches!(fact.value, Value::Absent(_))
        };
        let mut groups: BTreeMap<&str, Vec<&Fact>> = BTreeMap::new();
        for fact in facts.iter().filter(|fact| counts(fact)) {
            groups.entry(&fact.property).or_default().push(fact);
        }
        let mut found: Vec<Fact> = Vec::new();
        for fact in &facts {
            if !counts(fact) {
                found.push(fact.clone());
                continue;
            }
            let single = &self.singles[fact.property.as_str()];
            let mut narrowed = fact.clone();
            // In a reach evaluation several unknown numbers have already become one
            // fact, so its own ways can contradict each other as well.
            let mut sides = fact.reasons.clone();
            for other in &groups[fact.property.as_str()] {
                if other.value == fact.value
                    && other.subject == fact.subject
                    && other.within == fact.within
                {
                    continue;
                }
                let Some(same) = model.sameness(&fact.subject, &other.subject) else {
                    continue;
                };
                if !self.state.applies(&other.within, &fact.within) {
                    continue;
                }
                if !self.exact {
                    sides = sides.or(&other.reasons);
                    if let Some(same) = same {
                        sides = sides.or(&same);
                    }
                    continue;
                }
                let mut reasons = other.reasons.and(single);
                if let Some(same) = same {
                    reasons = reasons.and(&same);
                }
                let both = match (&narrowed.value, &other.value) {
                    (Value::Thing(a), Value::Thing(b)) => {
                        if let Some(Some(same)) = model.sameness(a, b) {
                            reasons = reasons.and(&same);
                        }
                        model.sameness(a, b).map(|_| narrowed.value.clone())
                    }
                    (a, b) if a.compare(Comparison::Equal, b).is_none() => continue,
                    (a, b) => a.intersect(b),
                };
                match both {
                    None => {
                        model.clash(&[&narrowed.reasons, &reasons], None);
                    }
                    Some(value) if value == narrowed.value => {
                        if value == other.value {
                            narrowed.reasons = narrowed.reasons.or(&reasons);
                        }
                    }
                    Some(value) => {
                        narrowed.reasons = if value == other.value {
                            reasons
                        } else {
                            narrowed.reasons.and(&reasons)
                        };
                        narrowed.value = value;
                    }
                }
            }
            if !self.exact {
                narrowed.reasons = narrowed.reasons.beside(&sides).beside(single);
                model.clash(&[&sides], Some(single));
            }
            found.push(narrowed);
        }
        merged(self.exact, found)
    }

    /// Finds facts that are both stated and denied where both apply.
    fn find_denials(&self, facts: &[Fact], model: &mut Model) {
        let certain = |fact: &&Fact| fact.holds == Holds::Yes && fact.property != IS;
        for denial in facts.iter().filter(certain).filter(|fact| fact.denied) {
            for stated in facts.iter().filter(certain) {
                if stated.denied
                    || stated.property != denial.property
                    || !(self.state.applies(&denial.within, &stated.within)
                        || self.state.applies(&stated.within, &denial.within))
                {
                    continue;
                }
                let Some(subject) = model.sameness(&denial.subject, &stated.subject) else {
                    continue;
                };
                let Some((holds, value)) = model.equal(&denial.value, &stated.value) else {
                    continue;
                };
                if holds != Holds::Yes && self.exact {
                    continue;
                }
                let same = [&subject, &value];
                let sides = [&denial.reasons, &stated.reasons];
                let sides: Vec<_> = sides
                    .into_iter()
                    .chain(same.into_iter().flatten())
                    .collect();
                model.clash(&sides, None);
            }
        }
    }
}

impl Model<'_> {
    /// Records that these cannot all hold. What only makes them exclude each other
    /// is no side of its own.
    fn clash(&mut self, sides: &[&Reasons], background: Option<&Reasons>) {
        let sides = sides.iter().copied().cloned();
        if self.exact {
            let all = sides.chain(background.cloned()).reduce(|a, b| a.and(&b));
            self.conflicts.extend(all.map(|all| all.first().clone()));
        } else {
            let any = sides.reduce(|a, b| a.or(&b));
            self.disputes.extend(any.map(|any| match background {
                Some(background) => any.beside(background),
                None => any,
            }));
        }
    }

    /// Closes identity over chains of names.
    fn connect(&mut self, facts: &[Fact]) {
        for fact in facts.iter().filter(|fact| is_identity(fact, false)) {
            if let Value::Thing(other) = &fact.value
                && *other != fact.subject
            {
                self.link(&fact.subject, other, &fact.reasons);
                self.link(other, &fact.subject, &fact.reasons);
            }
        }
        let names: Vec<Id> = self.same.keys().cloned().collect();
        for through in &names {
            for from in &names {
                let Some(first) = self.same[from].get(through).cloned() else {
                    continue;
                };
                for (to, second) in self.same[through].clone() {
                    if to != *from {
                        self.link(from, &to, &first.and(&second));
                    }
                }
            }
        }
    }

    fn link(&mut self, from: &Id, to: &Id, reasons: &Reasons) {
        let known = self.same.entry(from.clone()).or_default();
        let joined = match known.get(to) {
            Some(before) => before.or(reasons),
            None => reasons.clone(),
        };
        known.insert(to.clone(), joined);
    }

    /// `None` if the names are not known to belong to one thing. The inner value
    /// is empty if they are the same name.
    fn sameness(&self, a: &Id, b: &Id) -> Option<Option<Reasons>> {
        if a == b {
            return Some(None);
        }
        self.same.get(a)?.get(b).cloned().map(Some)
    }

    fn difference(&self, a: &Id, b: &Id) -> Option<Reasons> {
        let names = |id: &Id| {
            let others = self.same.get(id).into_iter().flatten();
            std::iter::once((id.clone(), None))
                .chain(others.map(|(name, why)| (name.clone(), Some(why.clone()))))
                .collect::<Vec<_>>()
        };
        let mut found: Option<Reasons> = None;
        for (x, first) in names(a) {
            for (y, second) in names(b) {
                let key = if x < y {
                    (x.clone(), y)
                } else {
                    (y, x.clone())
                };
                if let Some(reasons) = self.different.get(&key) {
                    let mut reasons = reasons.clone();
                    for more in [&first, &second].into_iter().flatten() {
                        reasons = reasons.and(more);
                    }
                    found = Some(match found {
                        Some(known) => known.or(&reasons),
                        None => reasons,
                    });
                }
            }
        }
        found
    }

    /// Whether two values are equal, with the reasons if that rests on identity.
    /// `None` if they are not, or if nothing is known about it.
    fn equal(&self, a: &Value, b: &Value) -> Option<(Holds, Option<Reasons>)> {
        if let (Value::Thing(a), Value::Thing(b)) = (a, b) {
            return self.sameness(a, b).map(|why| (Holds::Yes, why));
        }
        match a.compare(Comparison::Equal, b) {
            Some(holds @ (Holds::Yes | Holds::Possibly)) => Some((holds, None)),
            _ => None,
        }
    }

    /// Finds every way to meet the conditions. With `keep_failed`, comparisons
    /// that are certainly false keep their row, marked with [`Holds::No`].
    pub fn solve(
        &self,
        conditions: &[Condition],
        start: Vec<Row>,
        keep_failed: bool,
        gaps: &mut BTreeSet<Gap>,
    ) -> Vec<Row> {
        let mut rows = start;
        for condition in conditions {
            let mut next = Vec::new();
            for row in &rows {
                match condition {
                    Condition::Stated { .. } => self.find(condition, row, gaps, &mut next),
                    Condition::Compared(left, comparison, right) => {
                        next.extend(self.compare(left, *comparison, right, row, keep_failed, gaps));
                    }
                    Condition::Named(name, value) => {
                        if let Some(value) = self.compute(value, row, gaps) {
                            next.push(row.with(name, value));
                        }
                    }
                    Condition::Count {
                        result,
                        counted,
                        of,
                    } => {
                        next.extend(self.count(result, counted, of, row, gaps));
                    }
                    Condition::Sum {
                        result,
                        item,
                        property,
                        of,
                    } => {
                        next.extend(self.sum(result, item, property, of, row, gaps));
                    }
                }
            }
            rows = self.merge_rows(next);
        }
        rows
    }

    fn merge_rows(&self, rows: Vec<Row>) -> Vec<Row> {
        type Key = (BTreeMap<String, Value>, BTreeSet<Id>);
        let mut found: BTreeMap<Key, (Holds, Reasons)> = BTreeMap::new();
        for row in rows {
            found
                .entry((row.values, row.within))
                .and_modify(|(holds, reasons)| {
                    if row.holds > *holds {
                        (*holds, *reasons) = (row.holds, row.reasons.clone());
                    } else if row.holds == *holds {
                        *reasons = reasons.or(&row.reasons);
                    }
                })
                .or_insert((row.holds, row.reasons.clone()));
        }
        found
            .into_iter()
            .map(|((values, within), (holds, reasons))| Row {
                values,
                within,
                holds,
                reasons,
            })
            .collect()
    }

    fn find(
        &self,
        condition: &Condition,
        row: &Row,
        gaps: &mut BTreeSet<Gap>,
        found: &mut Vec<Row>,
    ) {
        let Condition::Stated {
            subject,
            property,
            value,
            denied,
            within,
        } = condition
        else {
            return;
        };
        let key = (property.clone(), *denied);
        for at in self.index.get(&key).into_iter().flatten() {
            let fact = &self.facts[*at];
            let mut row = row.clone();
            match within {
                // Whoever names the context takes responsibility for using the
                // statement elsewhere.
                Some(place) => {
                    if !self
                        .state
                        .applies(&fact.within, &BTreeSet::from([place.clone()]))
                    {
                        continue;
                    }
                }
                None => row.within.extend(fact.within.iter().cloned()),
            }
            row.holds = row.holds.min(fact.holds);
            let subject_value = Value::Thing(fact.subject.clone());
            if let Some(row) = self.unify(subject, &subject_value, row)
                && let Some(mut row) = self.unify_expression(value, &fact.value, row, gaps)
            {
                row.reasons = row.reasons.and(&fact.reasons);
                found.push(row);
            }
        }
    }

    fn unify(&self, term: &Term, value: &Value, mut row: Row) -> Option<Row> {
        let known = match term {
            Term::Fixed(fixed) => fixed.clone(),
            Term::Variable(name) => match row.values.get(name) {
                Some(known) => known.clone(),
                None => return Some(row.with(name, value.clone())),
            },
        };
        let (holds, reasons) = self.equal(&known, value)?;
        row.holds = row.holds.min(holds);
        if let Some(reasons) = reasons {
            row.reasons = row.reasons.and(&reasons);
        }
        Some(row)
    }

    fn unify_expression(
        &self,
        expression: &Expression,
        value: &Value,
        row: Row,
        gaps: &mut BTreeSet<Gap>,
    ) -> Option<Row> {
        match expression {
            Expression::Term(term) => self.unify(term, value, row),
            Expression::InUnit(number, unit) => match value {
                Value::Unknown => self.unify_expression(number, value, row, gaps),
                Value::Quantity {
                    number: amount,
                    unit: Some(counted),
                } => {
                    let row = self.unify(unit, &Value::Thing(counted.clone()), row)?;
                    let amount = Value::Quantity {
                        number: amount.clone(),
                        unit: None,
                    };
                    self.unify_expression(number, &amount, row, gaps)
                }
                _ => None,
            },
            Expression::Apply(..) => {
                let computed = self.compute(expression, &row, gaps)?;
                self.unify(&Term::Fixed(computed), value, row)
            }
        }
    }

    fn term(&self, term: &Term, row: &Row) -> Option<Value> {
        let value = match term {
            Term::Fixed(value) => value.clone(),
            Term::Variable(name) => row.values.get(name)?.clone(),
        };
        let unknown = !self.exact && (value.is_range() || matches!(value, Value::Dates { .. }));
        Some(if unknown { Value::Unknown } else { value })
    }

    fn compute(
        &self,
        expression: &Expression,
        row: &Row,
        gaps: &mut BTreeSet<Gap>,
    ) -> Option<Value> {
        match expression {
            Expression::Term(term) => self.term(term, row),
            Expression::InUnit(number, unit) => {
                let value = self.compute(number, row, gaps)?;
                // A unit bound to an unknown value is itself unknown.
                let unit = self.term(unit, row);
                match (value, unit) {
                    (Value::Unknown, _) => Some(Value::Unknown),
                    (_, unit) if !self.exact && !matches!(unit, Some(Value::Thing(_))) => {
                        Some(Value::Unknown)
                    }
                    (Value::Quantity { number, unit: None }, Some(Value::Thing(unit))) => {
                        Some(Value::Quantity {
                            number,
                            unit: Some(unit),
                        })
                    }
                    (value, unit) => {
                        gaps.insert(Gap::Incalculable(value, unit?));
                        None
                    }
                }
            }
            Expression::Apply(function, arguments) => {
                let first = self.compute(&arguments[0], row, gaps)?;
                let second = match arguments.get(1) {
                    Some(argument) => self.compute(argument, row, gaps)?,
                    None => first.clone(),
                };
                if !self.exact {
                    return Some(Value::Unknown);
                }
                let result = calculate(*function, &first, &second);
                if result.is_none() {
                    gaps.insert(Gap::Incalculable(first, second));
                }
                result
            }
        }
    }

    fn compare(
        &self,
        left: &Expression,
        comparison: Comparison,
        right: &Expression,
        row: &Row,
        keep_failed: bool,
        gaps: &mut BTreeSet<Gap>,
    ) -> Option<Row> {
        let a = self.compute(left, row, gaps)?;
        let b = self.compute(right, row, gaps)?;
        let mut row = row.clone();
        let holds = if let (Value::Thing(a), Value::Thing(b)) = (&a, &b)
            && matches!(comparison, Comparison::Equal | Comparison::Different)
        {
            let (same, different) = (self.sameness(a, b), self.difference(a, b));
            let equal = comparison == Comparison::Equal;
            for reasons in [same.clone().flatten(), different.clone()]
                .into_iter()
                .flatten()
            {
                row.reasons = if self.exact {
                    row.reasons.and(&reasons)
                } else {
                    row.reasons.beside(&reasons)
                };
            }
            match (same, different) {
                _ if !self.exact => Holds::Possibly,
                (Some(_), _) => {
                    if equal {
                        Holds::Yes
                    } else {
                        Holds::No
                    }
                }
                (None, Some(_)) => {
                    if equal {
                        Holds::No
                    } else {
                        Holds::Yes
                    }
                }
                (None, None) => Holds::Possibly,
            }
        } else {
            match a.compare(comparison, &b) {
                Some(holds) => holds,
                None => {
                    gaps.insert(Gap::Incomparable(a, b));
                    return None;
                }
            }
        };
        row.holds = row.holds.min(holds);
        (keep_failed || holds != Holds::No).then_some(row)
    }

    /// Whether two found values are one, several, or possibly either.
    fn relation(&self, a: &Value, b: &Value) -> (Holds, Option<Reasons>) {
        if let (Value::Thing(a), Value::Thing(b)) = (a, b) {
            return match (self.sameness(a, b), self.difference(a, b)) {
                (Some(reasons), _) => (Holds::Yes, reasons),
                (None, Some(reasons)) => (Holds::No, Some(reasons)),
                (None, None) => (Holds::Possibly, None),
            };
        }
        let equal = a.compare(Comparison::Equal, b);
        // Values that cannot be compared are at least not known to be one.
        (equal.unwrap_or(Holds::Possibly), None)
    }

    fn count(
        &self,
        result: &str,
        counted: &Term,
        of: &[Condition],
        row: &Row,
        gaps: &mut BTreeSet<Gap>,
    ) -> Option<Row> {
        let found = self.solve(of, vec![row.clone()], false, gaps);
        let mut out = row.clone();
        // One name stands for each thing found, with whether it certainly belongs.
        let mut things: Vec<(Value, Holds)> = Vec::new();
        for item in &found {
            let value = self.term(counted, item)?;
            out.within.extend(item.within.iter().cloned());
            out.reasons = self.also(&out.reasons, &item.reasons);
            let mut known = false;
            for (thing, holds) in &mut things {
                let (one, reasons) = self.relation(thing, &value);
                if let Some(reasons) = &reasons {
                    out.reasons = self.also(&out.reasons, reasons);
                }
                if one == Holds::Yes {
                    known = true;
                    *holds = item.holds.max(*holds);
                }
            }
            if !known {
                things.push((value, item.holds));
            }
        }
        if things.is_empty() {
            gaps.insert(Gap::NothingFound);
            return None;
        }
        if !self.exact {
            return Some(out.with(result, Value::Unknown));
        }
        // At least as many as are certainly found and known to differ from each
        // other. The search takes them in order, so the bound can be too low.
        let mut apart: Vec<&Value> = Vec::new();
        for (thing, holds) in &things {
            if *holds == Holds::Yes
                && apart
                    .iter()
                    .all(|other| self.relation(other, thing).0 == Holds::No)
            {
                apart.push(thing);
            }
        }
        let number = |count: usize| Some(Number::from_integer(count as i64));
        let number = Extent::between(number(apart.len()), number(things.len()))?;
        Some(out.with(result, Value::Quantity { number, unit: None }))
    }

    fn sum(
        &self,
        result: &str,
        item: &Term,
        property: &str,
        of: &[Condition],
        row: &Row,
        gaps: &mut BTreeSet<Gap>,
    ) -> Option<Row> {
        let mut out = row.clone();
        let mut items: Vec<Id> = Vec::new();
        let mut complete = true;
        for found in self.solve(of, vec![row.clone()], false, gaps) {
            let Some(Value::Thing(id)) = self.term(item, &found) else {
                continue;
            };
            out.within.extend(found.within.iter().cloned());
            out.reasons = self.also(&out.reasons, &found.reasons);
            if found.holds != Holds::Yes && self.exact {
                gaps.insert(Gap::PossiblyIncluded(id.clone()));
                complete = false;
            }
            let mut known = false;
            for other in &items {
                let (one, reasons) =
                    self.relation(&Value::Thing(other.clone()), &Value::Thing(id.clone()));
                if let Some(reasons) = &reasons {
                    out.reasons = self.also(&out.reasons, reasons);
                }
                known |= one == Holds::Yes;
                if one == Holds::Possibly && self.exact {
                    gaps.insert(Gap::PossiblySame(other.clone(), id.clone()));
                    complete = false;
                }
            }
            if !known || !self.exact {
                items.push(id);
            }
        }
        if items.is_empty() {
            gaps.insert(Gap::NothingFound);
            return None;
        }
        let mut sum: Option<Value> = None;
        let mut missing = BTreeSet::new();
        for id in items {
            let name = "value".to_string();
            let wanted = Condition::Stated {
                subject: Term::Fixed(Value::Thing(id.clone())),
                property: property.into(),
                value: Expression::Term(Term::Variable(name.clone())),
                denied: false,
                within: None,
            };
            let start = Row {
                values: BTreeMap::new(),
                ..out.clone()
            };
            let values = self.solve(&[wanted], vec![start], false, gaps);
            if !self.exact {
                for found in values {
                    out.reasons = self.also(&out.reasons, &found.reasons);
                }
                continue;
            }
            let added = match values.as_slice() {
                [found] if found.holds == Holds::Yes => {
                    let value = &found.values[&name];
                    let next = match &sum {
                        None if value.is_range() => Some(value.clone()),
                        None => None,
                        Some(sum) => calculate(Function::Add, sum, value),
                    };
                    next.map(|next| (next, found))
                }
                _ => None,
            };
            match added {
                Some((next, found)) => {
                    out.reasons = found.reasons.clone();
                    out.within = found.within.clone();
                    sum = Some(next);
                }
                None => {
                    missing.insert(id);
                }
            }
        }
        if !self.exact {
            return Some(out.with(result, Value::Unknown));
        }
        if !missing.is_empty() {
            gaps.insert(Gap::Incomplete { sum, missing });
            return None;
        }
        sum.filter(|_| complete).map(|sum| out.with(result, sum))
    }

    /// Adds what a count or sum also rests on. One way to each part is enough,
    /// because listing every combination of ways would explain nothing.
    fn also(&self, reasons: &Reasons, more: &Reasons) -> Reasons {
        if self.exact {
            reasons.and(&Reasons::one(more.first().clone()))
        } else {
            reasons.clone().beside(more)
        }
    }
}

impl Row {
    pub fn start() -> Self {
        Self {
            values: BTreeMap::new(),
            within: BTreeSet::new(),
            holds: Holds::Yes,
            reasons: Reasons::one(Support::new()),
        }
    }

    fn with(&self, name: &str, value: Value) -> Self {
        let mut row = self.clone();
        row.values.insert(name.into(), value);
        row
    }
}

fn is_identity(fact: &Fact, denied: bool) -> bool {
    fact.property == IS
        && fact.denied == denied
        && fact.holds == Holds::Yes
        && fact.within.is_empty()
}

/// Joins facts that say the same. A certain fact replaces a possible one.
fn merged(exact: bool, facts: Vec<Fact>) -> Vec<Fact> {
    type Key = (String, Id, Value, bool, BTreeSet<Id>);
    let mut found: BTreeMap<Key, (Holds, Reasons)> = BTreeMap::new();
    for fact in facts {
        let key = (
            fact.property,
            fact.subject,
            fact.value,
            fact.denied,
            fact.within,
        );
        found
            .entry(key)
            .and_modify(|(holds, reasons)| {
                if fact.holds > *holds && exact {
                    (*holds, *reasons) = (fact.holds, fact.reasons.clone());
                } else if fact.holds == *holds || !exact {
                    *holds = fact.holds.max(*holds);
                    *reasons = reasons.or(&fact.reasons);
                }
            })
            .or_insert((fact.holds, fact.reasons));
    }
    found
        .into_iter()
        .map(
            |((property, subject, value, denied, within), (holds, reasons))| Fact {
                subject,
                property,
                value,
                denied,
                within,
                holds,
                reasons,
            },
        )
        .collect()
}

fn properties<'a>(conditions: &'a [Condition], counted: bool, found: &mut Vec<(&'a str, bool)>) {
    for condition in conditions {
        match condition {
            Condition::Stated { property, .. } => found.push((property, counted)),
            Condition::Count { of, .. } => {
                found.push((IS, true));
                properties(of, true, found);
            }
            Condition::Sum { property, of, .. } => {
                found.extend([(property.as_str(), true), (IS, true)]);
                properties(of, true, found);
            }
            Condition::Compared(..) | Condition::Named(..) => {}
        }
    }
}

fn calculate(function: Function, a: &Value, b: &Value) -> Option<Value> {
    let counted = |number, unit: &Option<Id>| Value::Quantity {
        number,
        unit: unit.clone(),
    };
    match (a, b) {
        (Value::Quantity { number: x, unit: u }, Value::Quantity { number: y, unit: v }) => {
            let (number, unit) = match function {
                Function::Multiply if v.is_none() => (x.multiply(y).ok()?, u),
                Function::Multiply if u.is_none() => (x.multiply(y).ok()?, v),
                Function::Divide if v.is_none() => (x.divide(y).ok()?, u),
                Function::Divide if u == v => (x.divide(y).ok()?, &None),
                Function::Multiply | Function::Divide => return None,
                _ if u != v => return None,
                Function::Add => (x.add(y).ok()?, u),
                Function::Subtract => (x.subtract(y).ok()?, u),
                _ => (range(function, x, y)?, u),
            };
            Some(counted(number, unit))
        }
        (Value::Days { number: x, shown }, Value::Days { number: y, .. }) => match function {
            Function::Subtract => Some(counted(x.subtract(y).ok()?, &Some(Id::from(DAY)))),
            Function::Add | Function::Multiply | Function::Divide => None,
            _ => Some(Value::days(range(function, x, y)?, *shown)),
        },
        (Value::Quantity { .. }, Value::Days { .. }) if function == Function::Add => {
            calculate(function, b, a)
        }
        (
            Value::Days { number, shown },
            Value::Quantity {
                number: by,
                unit: Some(unit),
            },
        ) => {
            let by = match function {
                Function::Add => by.clone(),
                Function::Subtract => Extent::point(Number::zero()).subtract(by).ok()?,
                _ => return None,
            };
            let moved = match unit.as_str() {
                DAY => number.add(&by).ok()?,
                YEAR => shift_years(number, &by, *shown)?,
                _ => return None,
            };
            Some(Value::days(moved, *shown))
        }
        _ => None,
    }
}

fn range(function: Function, a: &Extent, b: &Extent) -> Option<Extent> {
    match function {
        Function::Span => Extent::between(a.low(), b.high()),
        Function::From => Extent::between(a.low(), None),
        Function::Until => Extent::between(None, a.high()),
        Function::Or => Extent::of([a.intervals(), b.intervals()].concat()),
        _ => None,
    }
}

fn shift_years(days: &Extent, years: &Extent, shown: Calendar) -> Option<Extent> {
    let end = |day: Option<Number>, by: Option<Number>| match (day, by) {
        (Some(day), Some(by)) if by.is_integer() => shown
            .shift_years(day.to_integer(), by.to_integer())
            .map(|day| Some(Number::from_integer(day))),
        (Some(_), Some(_)) => None,
        _ => Some(None),
    };
    let mut moved = Vec::new();
    for interval in days.intervals() {
        for by in years.intervals() {
            moved.push(Interval::new(
                end(interval.low, by.low)?,
                end(interval.high, by.high)?,
            ));
        }
    }
    Extent::of(moved)
}
