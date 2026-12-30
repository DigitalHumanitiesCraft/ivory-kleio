//! Derives what follows from a set of interpretations that are taken to hold.
//!
//! An exact evaluation yields facts, the reasons for each of them, and the
//! contradictions among them. A reach evaluation replaces every number and date
//! by an unknown one, keeps the unit of an amount, takes all alternatives together
//! and collects everything that could contribute to a fact. It decides which interpretations matter for a
//! question, and errs only by including too many.

use std::cell::Cell;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use num_traits::{CheckedAdd, Zero};

use crate::calendar::{Calendar, FIRST_DAY, LAST_DAY, NewYear};
use crate::extent::{Comparison, Extent, Holds, Interval, Number};
use crate::record::*;
use crate::state::State;
use crate::value::{Absence, Value};

/// Identity: two names belong to one thing. A denial says that they do not.
pub const IS: &str = "is";
/// The calendar of a style of dating, `julian` or `gregorian`.
pub const CALENDAR: &str = "calendar";
/// The day on which its years begin, such as `03-25`.
pub const YEAR_BEGINS: &str = "year_begins";
/// The units in which days are counted when dates are calculated.
pub const DAY: &str = "day";
pub const YEAR: &str = "year";

/// Properties of a reported statement: its parts, and whether it is a denial.
pub const REPORTS: [&str; 4] = [
    "reports_subject",
    "reports_property",
    "reports_value",
    "reports_denial",
];

const MAX_ROUNDS: usize = 500;
const MAX_FACTS: usize = 200_000;
/// How many recorded or derived facts one evaluation may look at. It ends rules
/// that stay within the other limits and would still run for minutes.
const MAX_STEPS: usize = 1_000_000;
/// Further ways to the same fact are left out of the explanation. The answer
/// itself does not depend on them.
const MAX_REASONS: usize = 32;

fn scan_exceeds_budget(used: usize, rows: usize, facts: usize) -> bool {
    rows.saturating_mul(1 + facts) > MAX_STEPS.saturating_sub(used)
}

#[test]
fn rule_scan_respects_the_remaining_step_budget() {
    // Two rows, each visiting three facts and the index.
    assert!(!scan_exceeds_budget(MAX_STEPS - 8, 2, 3));
    assert!(scan_exceeds_budget(MAX_STEPS - 7, 2, 3));
    assert!(!scan_exceeds_budget(MAX_STEPS, 0, 3));
    assert!(scan_exceeds_budget(0, usize::MAX, 1));
}

/// Interpretations that together lead to a fact, with all their premises.
pub type Support = BTreeSet<Id>;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Input {
    Claim(Id, usize),
    Reported(Id),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Calculation {
    Apply(Function, Vec<Value>, Value),
    InUnit(Value, Id, Value),
    Compare(Comparison, Value, Value, Holds),
    Sum(Vec<(Id, Value)>, Value),
    Subtotal(Vec<(Id, Value)>, Value),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Step {
    pub rule: Option<(Id, usize)>,
    pub calculation: Calculation,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Conclusion {
    pub at: (Id, usize),
    pub subject: Id,
    pub property: String,
    pub value: Value,
    pub denied: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Application {
    pub conclusion: Option<Conclusion>,
    pub bindings: BTreeMap<String, Value>,
    pub within: BTreeSet<Id>,
    pub holds: Holds,
}

impl Application {
    // Dropping a constraint may widen a range. Both the inputs and the
    // conclusion must still cover the original application.
    fn covers(&self, original: &Self) -> bool {
        let (Some(a), Some(b)) = (&self.conclusion, &original.conclusion) else {
            return false;
        };
        let covers = |wide: &Value, narrow: &Value| wide == narrow || narrow.lies_in(wide);
        a.at == b.at
            && a.subject == b.subject
            && self.within == original.within
            && self.holds == original.holds
            && covers(&a.value, &b.value)
            && self.bindings.len() == original.bindings.len()
            && self
                .bindings
                .iter()
                .all(|(k, v)| original.bindings.get(k).is_some_and(|old| covers(v, old)))
    }
}

// A value can be used both to select an item and to add it. Retain the
// distinct computations of the witness in first-use order.
fn include<T: PartialEq>(steps: &mut Vec<Arc<T>>, added: &[Arc<T>]) {
    if steps.is_empty() {
        steps.extend_from_slice(added);
        return;
    }
    for step in added {
        if !steps.contains(step) {
            steps.push(step.clone());
        }
    }
}

/// One successful way to use the displayed grounds. Additional inputs can
/// limit the context or certainty without supplying the value itself.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Witness {
    pub inputs: BTreeSet<Input>,
    pub qualified_by: BTreeSet<Input>,
    pub calculations: Vec<Arc<Step>>,
    pub qualifications: Vec<Arc<Step>>,
    pub applications: Vec<Arc<Application>>,
    pub qualifying_applications: Vec<Arc<Application>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictKind {
    Identity,
    SingleValue,
    NotApplicable,
    Denial,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub kind: ConflictKind,
    pub grounds: Support,
    pub(crate) witness: Witness,
}

/// A replay can reach a side of a dispute by a way outside the displayed list.
/// Keep one such way before truncation. Ordinary evaluations use All throughout.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Coverage {
    All,
    Outside,
    Via(Arc<Support>),
}

/// Separate ways to one fact. None contains another.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Reasons {
    ways: Arc<Vec<Support>>,
    /// All interpretations of all ways, and in a reach evaluation also those that
    /// could change the fact.
    all: Arc<Support>,
    /// Whether further ways were left out.
    cut: bool,
    coverage: Coverage,
    witnesses: Arc<Vec<Witness>>,
}

impl Reasons {
    pub(crate) fn omit_applications(&mut self) {
        for w in Arc::make_mut(&mut self.witnesses) {
            w.applications.clear();
            w.qualifying_applications.clear();
        }
    }

    fn one(support: Support) -> Self {
        Self {
            ways: Arc::new(vec![support.clone()]),
            all: Arc::new(support),
            cut: false,
            coverage: Coverage::All,
            witnesses: Arc::new(vec![Witness::default()]),
        }
    }

    pub fn supports(&self) -> &[Support] {
        &self.ways
    }

    pub(crate) fn witnesses(&self) -> &[Witness] {
        &self.witnesses
    }

    fn using(mut self, input: Input) -> Self {
        Arc::make_mut(&mut self.witnesses)[0].inputs.insert(input);
        self
    }

    fn qualify(&mut self, reason: &Self) {
        let source = &reason.witnesses[0];
        for w in Arc::make_mut(&mut self.witnesses) {
            w.qualified_by.extend(source.inputs.iter().cloned());
            w.qualified_by.extend(source.qualified_by.iter().cloned());
            include(&mut w.qualifications, &source.calculations);
            include(&mut w.qualifications, &source.qualifications);
            include(&mut w.qualifying_applications, &source.applications);
            include(
                &mut w.qualifying_applications,
                &source.qualifying_applications,
            );
        }
    }

    fn paths(&self) -> impl Iterator<Item = (&Support, &Witness)> {
        self.ways.iter().zip(self.witnesses.iter())
    }

    pub(crate) fn truncated(&self) -> bool {
        self.cut
    }

    fn first(&self) -> &Support {
        &self.ways[0]
    }

    pub(crate) fn everything(&self) -> &Support {
        &self.all
    }

    pub(crate) fn covered_way(&self) -> Option<&Support> {
        match &self.coverage {
            Coverage::All => Some(self.first()),
            Coverage::Outside => None,
            Coverage::Via(way) => Some(way),
        }
    }

    pub(crate) fn or(&self, other: &Self) -> Self {
        if self == other {
            return self.clone();
        }
        let ways = self
            .paths()
            .chain(other.paths())
            .map(|(s, w)| (s.clone(), w, None))
            .collect();
        let coverage = match (&self.coverage, &other.coverage) {
            (Coverage::All, Coverage::All) => Coverage::All,
            (Coverage::Outside, Coverage::Outside) => Coverage::Outside,
            (Coverage::Via(way), _) | (Coverage::Outside, Coverage::Via(way)) => {
                Coverage::Via(way.clone())
            }
            (Coverage::All, _) => Coverage::Via(Arc::new(self.first().clone())),
            (Coverage::Outside, Coverage::All) => Coverage::Via(Arc::new(other.first().clone())),
        };
        self.joined(other, ways, coverage)
    }

    fn and(&self, other: &Self) -> Self {
        // Both sides often rest on the same single way.
        if self == other && self.ways.len() == 1 {
            return self.clone();
        }
        let ways = self
            .paths()
            .flat_map(|(a, left)| {
                other
                    .paths()
                    .map(move |(b, right)| (a | b, left, Some(right)))
            })
            .collect();
        let coverage = match (&self.coverage, &other.coverage) {
            (Coverage::All, Coverage::All) => Coverage::All,
            (Coverage::Outside, _) | (_, Coverage::Outside) => Coverage::Outside,
            _ => Coverage::Via(Arc::new(
                self.covered_way().unwrap() | other.covered_way().unwrap(),
            )),
        };
        self.joined(other, ways, coverage)
    }

    /// Adds what could change the fact without being needed for it.
    fn beside(mut self, other: &Self) -> Self {
        if !other.all.is_subset(&self.all) {
            Arc::make_mut(&mut self.all).extend(other.all.iter().cloned());
        }
        self
    }

    fn joined(
        &self,
        other: &Self,
        mut ways: Vec<(Support, &Witness, Option<&Witness>)>,
        coverage: Coverage,
    ) -> Self {
        ways.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(&b.0)));
        let mut kept: Vec<Support> = Vec::new();
        let mut witnesses = Vec::new();
        let mut cut = self.cut || other.cut;
        for (way, left, right) in ways {
            if kept.iter().any(|known| known.is_subset(&way)) {
                continue;
            }
            if kept.len() == MAX_REASONS {
                cut = true;
                break;
            }
            // Only combine inputs of conjuncts. Equal disjuncts retain one
            // witness, and discarded supersets cannot add unused rules.
            let mut witness = left.clone();
            if let Some(right) = right {
                witness.inputs.extend(right.inputs.iter().cloned());
                include(&mut witness.calculations, &right.calculations);
                include(&mut witness.qualifications, &right.qualifications);
                include(&mut witness.applications, &right.applications);
                include(
                    &mut witness.qualifying_applications,
                    &right.qualifying_applications,
                );
                witness
                    .qualified_by
                    .extend(right.qualified_by.iter().cloned());
            }
            witnesses.push(witness);
            kept.push(way);
        }
        Self {
            ways: Arc::new(kept),
            witnesses: Arc::new(witnesses),
            all: Arc::new(&*self.all | &*other.all),
            cut,
            coverage,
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
    /// What the fact says. Joined facts are in this order.
    fn key(&self) -> (&str, &Id, &Value, bool, &BTreeSet<Id>) {
        (
            &self.property,
            &self.subject,
            &self.value,
            self.denied,
            &self.within,
        )
    }
}

/// One way to meet all conditions.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Row {
    rule: Option<(Id, usize)>,
    pub values: BTreeMap<String, Value>,
    /// Contexts to which the statements used are limited.
    pub within: BTreeSet<Id>,
    pub holds: Holds,
    pub reasons: Reasons,
    /// Variables a question asks for. They also show why a value is absent. All
    /// others stand for values, and an absence is none.
    shown: Arc<BTreeSet<String>>,
}

/// Why something recorded could not be used.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
    /// The calendar or the beginning of the year is not established.
    StyleOfDating(Id),
    NoSuchDate(Value),
    /// Different units, or values of different kinds.
    Incomparable(Value, Value),
    Incalculable(Value, Value),
    /// Units of the supplied quantities, including bare numbers.
    IncompatibleUnits(BTreeSet<Option<Id>>),
    /// Nothing was found to count or add, which does not mean zero.
    NothingFound,
    /// Adding both might add one thing twice.
    PossiblySame(Id, Id),
    /// Whether this belongs to the sum is open.
    PossiblyIncluded(Id),
    UnresolvedReference(Id),
    DisjointContexts(BTreeSet<Id>),
    /// These have no usable value. The sum covers only the others.
    Incomplete {
        sum: Option<Value>,
        missing: BTreeSet<Id>,
    },
}

/// A subtotal describes only the usable entries. Its outer bindings
/// distinguish, for example, two pages with the same missing entry.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Subtotal {
    pub property: String,
    pub bindings: BTreeMap<String, Value>,
    pub within: BTreeSet<Id>,
    pub holds: Holds,
    pub sum: Value,
    pub missing: BTreeSet<Id>,
    pub rule: Option<(Id, usize)>,
}

pub type Subtotals = BTreeMap<Subtotal, Reasons>;

/// Discard provisional calculations with the gaps of an unfinished round.
#[derive(Default)]
pub(crate) struct Diagnostics {
    pub gaps: BTreeSet<Gap>,
    pub subtotals: Subtotals,
    // A scoped count can depend on an otherwise matching entry being excluded.
    blocked: Option<Vec<Reasons>>,
}

impl Diagnostics {
    fn insert(&mut self, gap: Gap) {
        self.gaps.insert(gap);
    }

    fn extend(&mut self, other: Self) {
        self.gaps.extend(other.gaps);
        self.subtotals.extend(other.subtotals);
    }

    // Keep the public low-level API for callers collecting gaps alone.
    fn plain<T>(gaps: &mut BTreeSet<Gap>, run: impl FnOnce(&mut Self) -> T) -> T {
        let mut diagnostics = Self::default();
        let result = run(&mut diagnostics);
        gaps.extend(diagnostics.gaps);
        result
    }
}

/// Reasons to refuse an addition under a particular reading.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SumCause {
    RepeatedTarget {
        first: Id,
        second: Id,
        target: Id,
    },
    IncompatibleUnits {
        units: BTreeSet<Option<Id>>,
        operands: BTreeMap<Id, Option<Id>>,
    },
}

pub type SumCauses = BTreeMap<SumCause, Reasons>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endless {
    /// The rules keep producing new values.
    Rules,
    /// A rule counts something that depends on its own result.
    Count,
}

#[derive(Clone, Copy)]
pub(crate) enum WitnessOrder {
    First,
    BeforeBindings,
    Version2,
}

pub struct Evaluator<'a> {
    state: &'a State,
    exact: bool,
    rules: Vec<(&'a Rule, Reasons, usize)>,
    levels: usize,
    singles: BTreeMap<&'a str, Reasons>,
    distinct: Vec<(&'a BTreeSet<Id>, Reasons)>,
    disjoint: Vec<(&'a BTreeSet<Id>, Reasons)>,
    complete: Vec<Complete<'a>>,
    base: Vec<Fact>,
}

/// Everything that fits this pattern is recorded.
#[derive(Clone)]
struct Complete<'a> {
    subject: &'a Term,
    property: &'a str,
    value: &'a Term,
    reasons: Reasons,
}

/// What is stated about each style of dating, by style and property.
type Styles = BTreeMap<(Id, String), Vec<(String, Reasons)>>;

pub struct Model<'a> {
    state: &'a State,
    complete: Vec<Complete<'a>>,
    disjoint: Vec<(&'a BTreeSet<Id>, Reasons)>,
    singles: BTreeMap<&'a str, Reasons>,
    styles: Styles,
    exact: bool,
    pub facts: Vec<Fact>,
    /// Positions of the facts by property, by whether they are denied, and by subject.
    index: BTreeMap<String, [BTreeMap<Id, Vec<usize>>; 2]>,
    /// Only literal alternatives requested by rules. Rebuilt for each derived model.
    literals: BTreeMap<(&'a str, bool), BTreeMap<&'a str, Vec<usize>>>,
    steps: Cell<usize>,
    /// The steps that led to these facts.
    earlier: usize,
    same: BTreeMap<Id, BTreeMap<Id, Reasons>>,
    different: BTreeMap<(Id, Id), Reasons>,
    /// Interpretations that contradict each other, in an exact evaluation.
    pub conflicts: Vec<Support>,
    pub(crate) first_conflict: Option<Conflict>,
    /// What might contradict each other, in a reach evaluation. Each way leads to
    /// one of the sides.
    pub disputes: Vec<Reasons>,
}

impl<'a> Evaluator<'a> {
    /// Without `reported`, every reported statement can be asked for.
    pub fn new(
        state: &'a State,
        active: &BTreeSet<Id>,
        reported: Option<&BTreeSet<Id>>,
        exact: bool,
    ) -> Result<Self, Endless> {
        Self::prepare(state, active, reported, exact, None)
    }

    /// Keep the entire search, including both sides of each dispute. Restrict
    /// only which ways can establish a side, before alternatives are joined.
    pub(crate) fn replay(
        state: &'a State,
        active: &BTreeSet<Id>,
        reported: Option<&BTreeSet<Id>>,
        scope: &Support,
    ) -> Result<Self, Endless> {
        Self::prepare(state, active, reported, false, Some(scope))
    }

    fn prepare(
        state: &'a State,
        active: &BTreeSet<Id>,
        reported: Option<&BTreeSet<Id>>,
        exact: bool,
        scope: Option<&Support>,
    ) -> Result<Self, Endless> {
        let mut found = Self {
            state,
            exact,
            rules: Vec::new(),
            levels: 0,
            singles: BTreeMap::new(),
            distinct: Vec::new(),
            disjoint: Vec::new(),
            complete: Vec::new(),
            base: Vec::new(),
        };
        let known = state.reported();
        let reports: Vec<_> = match reported {
            Some(only) => only
                .iter()
                .filter_map(|id| known.get_key_value(id))
                .collect(),
            None => known.iter().collect(),
        };
        for (id, statement) in reports {
            for (property, value) in report(statement) {
                found.base.push(Fact {
                    subject: id.clone(),
                    property: property.into(),
                    value,
                    denied: false,
                    within: BTreeSet::new(),
                    holds: Holds::Yes,
                    reasons: if exact {
                        Reasons::one(Support::new()).using(Input::Reported(id.clone()))
                    } else {
                        Reasons::one(Support::new())
                    },
                });
            }
        }
        // A shorter way can subsume several retained ones after another
        // way has been dropped. Fold in stable ID order so independent
        // insertions cannot change the chosen witness of a contradiction.
        for interpretation in active.iter().filter_map(|id| state.interpretation(id)) {
            let mut basis = Reasons::one(state.closure(&interpretation.id));
            if scope.is_some_and(|scope| !basis.first().is_subset(scope)) {
                basis.coverage = Coverage::Outside;
            }
            for (at, claim) in interpretation.claims.iter().enumerate() {
                let reasons = if exact {
                    basis
                        .clone()
                        .using(Input::Claim(interpretation.id.clone(), at))
                } else {
                    basis.clone()
                };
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
                    Claim::Disjoint(contexts) => found.disjoint.push((contexts, reasons.clone())),
                    Claim::Complete {
                        subject,
                        property,
                        value,
                    } => found.complete.push(Complete {
                        subject,
                        property,
                        value,
                        reasons: reasons.clone(),
                    }),
                }
            }
        }
        if exact {
            found.order_rules()?;
        }
        Ok(found)
    }

    /// A rule that counts, or that concludes from what is missing in a complete
    /// record, has to wait until everything it looks at has been derived.
    fn order_rules(&mut self) -> Result<(), Endless> {
        let uses: Vec<(&str, Vec<(&str, bool)>)> = self
            .rules
            .iter()
            .map(|(rule, ..)| {
                // Sameness and styles of dating can affect every fact.
                let mut used = vec![(IS, false), (CALENDAR, false), (YEAR_BEGINS, false)];
                properties(&rule.conditions, false, &self.complete, &mut used);
                (rule.property.as_str(), used)
            })
            .collect();
        // A second calendar or year boundary can invalidate a previously
        // resolved date. Settle the rules defining either, and everything
        // they use, before deriving independent conclusions from dates.
        let mut level: BTreeMap<&str, usize> = BTreeMap::new();
        if uses
            .iter()
            .any(|(p, _)| matches!(*p, CALENDAR | YEAR_BEGINS))
        {
            let mut required = BTreeSet::from([CALENDAR, YEAR_BEGINS]);
            loop {
                let before = required.len();
                for (property, inputs) in &uses {
                    if required.contains(property) {
                        required.extend(inputs.iter().map(|(p, _)| *p));
                    }
                }
                if required.len() == before {
                    break;
                }
            }
            for (property, _) in &uses {
                if !required.contains(property) {
                    level.insert(property, 1);
                }
            }
        }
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

    /// A trial removal must not enable a join forbidden in the original view.
    pub(crate) fn keep_context_limits(mut self, original: &Model<'a>) -> Self {
        self.disjoint.clone_from(&original.disjoint);
        self
    }

    pub fn derive(&self, gaps: &mut BTreeSet<Gap>) -> Result<Model<'a>, Endless> {
        Diagnostics::plain(gaps, |d| self.derive_in(d, WitnessOrder::First))
    }

    pub(crate) fn derive_in(
        &self,
        gaps: &mut Diagnostics,
        order: WitnessOrder,
    ) -> Result<Model<'a>, Endless> {
        // Gaps of an unfinished round can close in a later one, so only those of the
        // last round count.
        let mut unread = Diagnostics::default();
        let mut settled = self.base.clone();
        let mut steps = 0;
        let mut model = self.build(settled.clone(), &mut unread);
        for level in 0..=self.levels {
            let mut derived: Vec<Fact> = Vec::new();
            for round in 0.. {
                // A calculated filter may stop matching when another rule
                // narrows its operand. Let those rules settle. An unconditional
                // clash can already stop a cycle of conflicting date bounds.
                if let Some(conflict) = &model.first_conflict
                    && (round == 0 || !model.uses_calculated_filter(&conflict.witness))
                {
                    return Ok(model);
                }
                let mut open = Diagnostics::default();
                let mut next = merged(self.exact, self.apply_rules(level, &model, &mut open));
                // Ways found before remain valid. Dropping them could make rules
                // that refer to each other alternate between two explanations.
                for fact in &mut next {
                    if let Ok(at) = derived.binary_search_by(|before| before.key().cmp(&fact.key()))
                        && derived[at].holds == fact.holds
                    {
                        fact.reasons = match order {
                            WitnessOrder::First | WitnessOrder::BeforeBindings => {
                                derived[at].reasons.or(&fact.reasons)
                            }
                            WitnessOrder::Version2 => fact.reasons.or(&derived[at].reasons),
                        };
                    }
                }
                steps += model.steps.get();
                if steps > MAX_STEPS {
                    return Err(Endless::Rules);
                }
                model.earlier = steps;
                model.steps.set(0);
                // A different witness of the same grounds must not prolong
                // recursion or change the evaluation limits.
                if next.len() == derived.len()
                    && next.iter().zip(&derived).all(|(a, b)| {
                        a.key() == b.key()
                            && a.holds == b.holds
                            && a.reasons.ways == b.reasons.ways
                            && a.reasons.all == b.reasons.all
                            && a.reasons.cut == b.reasons.cut
                            && a.reasons.covered_way().is_some()
                                == b.reasons.covered_way().is_some()
                    })
                {
                    gaps.extend(open);
                    break;
                }
                if round >= MAX_ROUNDS || next.len() > MAX_FACTS {
                    return Err(Endless::Rules);
                }
                derived = next;
                unread = Diagnostics::default();
                let facts = settled.iter().chain(&derived).cloned().collect();
                model = self.build(facts, &mut unread);
                model.earlier = steps;
            }
            settled.extend(derived);
        }
        gaps.extend(unread);
        Ok(model)
    }

    fn apply_rules(&self, level: usize, model: &Model, gaps: &mut Diagnostics) -> Vec<Fact> {
        let mut found = Vec::new();
        for (rule, reasons, at) in &self.rules {
            if *at != level {
                continue;
            }
            let start = Row {
                rule: match reasons.witnesses[0].inputs.first() {
                    Some(Input::Claim(id, at)) => Some((id.clone(), *at)),
                    _ => None,
                },
                values: BTreeMap::new(),
                within: rule.within.clone(),
                holds: Holds::Yes,
                reasons: reasons.clone(),
                shown: Arc::default(),
            };
            for mut row in model.solve_with(&rule.conditions, start, gaps) {
                let conclusion = model.settle(&rule.value, &mut row);
                let (Some(Value::Thing(subject)), Some(value)) = (
                    model.term(&rule.subject, &row),
                    model.computed(&conclusion, &mut row, gaps),
                ) else {
                    continue;
                };
                if self.exact
                    && let Some(at) = row.rule.clone()
                {
                    row.record_application(Some(Conclusion {
                        at,
                        subject: subject.clone(),
                        property: rule.property.clone(),
                        value: value.clone(),
                        denied: rule.denied,
                    }));
                }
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

    fn build(&self, facts: Vec<Fact>, gaps: &mut Diagnostics) -> Model<'a> {
        let mut model = Model {
            state: self.state,
            complete: self.complete.clone(),
            disjoint: self.disjoint.clone(),
            singles: self.singles.clone(),
            styles: Styles::new(),
            exact: self.exact,
            facts: Vec::new(),
            index: BTreeMap::new(),
            literals: BTreeMap::new(),
            steps: Cell::new(0),
            earlier: 0,
            same: BTreeMap::new(),
            different: BTreeMap::new(),
            conflicts: Vec::new(),
            first_conflict: None,
            disputes: Vec::new(),
        };
        let facts = merged(self.exact, facts);
        model.connect(&facts);
        self.separate(&mut model, &facts);
        model.styles = styles(&facts);
        let facts = self.resolve_dates(facts, &model);
        let facts = if self.exact {
            self.narrow(facts, &mut model, gaps)
        } else {
            self.narrow_reach(facts, &mut model)
        };
        self.find_denials(&facts, &mut model);
        let facts = self.weigh(facts, &model);
        for (at, fact) in facts.iter().enumerate() {
            let of_property = model.index.entry(fact.property.clone()).or_default();
            of_property[usize::from(fact.denied)]
                .entry(fact.subject.clone())
                .or_default()
                .push(at);
        }
        // Rules for several spellings of a label share one pass. Walk the subject
        // index in its normal order so equal proofs keep the same first witness.
        for (rule, _, _) in &self.rules {
            for condition in &rule.conditions {
                if let Condition::Stated {
                    subject: Term::Variable(_),
                    property,
                    denied,
                    value: Expression::Term(Term::Fixed(Value::Text(text))),
                    ..
                } = condition
                {
                    model
                        .literals
                        .entry((property, *denied))
                        .or_default()
                        .entry(text)
                        .or_default();
                }
            }
        }
        model.literals.retain(|&(property, denied), labels| {
            // An absent property costs no visits in about().
            let Some(entries) = model.index.get(property) else {
                return false;
            };
            if labels.len() < 2 {
                return false;
            }
            for &at in entries[usize::from(denied)].values().flatten() {
                if let Value::Text(text) = &facts[at].value
                    && let Some(matches) = labels.get_mut(text.as_str())
                {
                    matches.push(at);
                }
            }
            true
        });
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
                model.clash(ConflictKind::Identity, &[&reasons], None);
            } else if let Some(Some(same)) = model.sameness(&a, &b) {
                model.clash(ConflictKind::Identity, &[&same, &reasons], None);
            }
        }
    }

    /// Turns dates as written into days, where their style is established.
    fn resolve_dates(&self, facts: Vec<Fact>, model: &Model) -> Vec<Fact> {
        let resolved = facts.into_iter().map(|mut fact| {
            if let Some((value, reasons)) = model.days(&fact.value) {
                fact.value = value;
                fact.reasons = if self.exact {
                    fact.reasons.and(&reasons)
                } else {
                    fact.reasons.beside(&reasons)
                };
            } else if !self.exact {
                fact.value = coarse(fact.value);
            }
            fact
        });
        merged(self.exact, resolved.collect())
    }

    /// Drops what is only possible if the opposite is certain.
    fn weigh(&self, facts: Vec<Fact>, model: &Model) -> Vec<Fact> {
        if !self.exact {
            return facts;
        }
        let certain: Vec<Fact> = facts
            .iter()
            .filter(|fact| fact.holds == Holds::Yes)
            .cloned()
            .collect();
        let refuted = |fact: &Fact| {
            certain.iter().any(|other| {
                other.property == fact.property
                    && other.denied != fact.denied
                    && self.state.applies(&other.within, &fact.within)
                    && model.sameness(&other.subject, &fact.subject).is_some()
                    && matches!(
                        model.equal(&other.value, &fact.value),
                        Some((Holds::Yes, _))
                    )
            })
        };
        facts
            .into_iter()
            .filter(|fact| fact.holds == Holds::Yes || !refuted(fact))
            .collect()
    }

    /// If a property has one value, several ranges for one thing narrow each other.
    fn narrow(&self, facts: Vec<Fact>, model: &mut Model, gaps: &mut Diagnostics) -> Vec<Fact> {
        let groups = self.single_valued(&facts);
        let mut found: Vec<Fact> = Vec::new();
        for fact in &facts {
            if !self.counts(fact) {
                found.push(fact.clone());
                continue;
            }
            let single = &self.singles[fact.property.as_str()];
            let mut narrowed = fact.clone();
            let mut unresolved: Vec<(&Id, Reasons)> = Vec::new();
            for other in &groups[fact.property.as_str()] {
                let Some(same) = self.meets(fact, other, model) else {
                    continue;
                };
                let mut reasons = other.reasons.and(single);
                if fact.within != other.within {
                    reasons.qualify(&fact.reasons);
                }
                if let Some(same) = same {
                    reasons = reasons.and(&same);
                }
                let both = match (&narrowed.value, &other.value) {
                    (Value::Thing(a), Value::Thing(b)) => {
                        match (model.sameness(a, b), model.difference(a, b)) {
                            (Some(same), _) => {
                                if let Some(same) = same {
                                    reasons = reasons.and(&same);
                                }
                                Some(narrowed.value.clone())
                            }
                            (None, Some(different)) => {
                                reasons = reasons.and(&different);
                                None
                            }
                            // Two names for one thing would settle it, and nobody
                            // says that they are two.
                            (None, None) => {
                                // The name in a joint scope can be unknown even
                                // when two wider readings demonstrably differ.
                                if fact.within != other.within && !model.different.is_empty() {
                                    for (earlier, proof) in &unresolved {
                                        if let Some(apart) = model.difference(earlier, b) {
                                            model.clash(
                                                ConflictKind::SingleValue,
                                                &[proof, &reasons, &apart],
                                                None,
                                            );
                                        }
                                    }
                                    unresolved.push((b, reasons));
                                }
                                gaps.insert(Gap::PossiblySame(a.min(b).clone(), a.max(b).clone()));
                                continue;
                            }
                        }
                    }
                    (a, b) if a.compare(Comparison::Equal, b).is_none() => continue,
                    (a, b) => a.intersect(b),
                };
                match both {
                    None => {
                        model.clash(
                            ConflictKind::SingleValue,
                            &[&narrowed.reasons, &reasons],
                            None,
                        );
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
            found.push(narrowed);
        }
        merged(self.exact, found)
    }

    /// What [`Self::narrow`] can rest on, for a reach evaluation. Here every value of
    /// a single-valued property comes together with every other one for the same
    /// thing, and each of them is a side of a possible contradiction.
    fn narrow_reach(&self, facts: Vec<Fact>, model: &mut Model) -> Vec<Fact> {
        let groups = self.single_valued(&facts);
        let mut found: Vec<Fact> = Vec::new();
        for fact in &facts {
            if !self.counts(fact) {
                found.push(fact.clone());
                continue;
            }
            let mut sides = fact.reasons.clone();
            // Several unknown numbers have already become one fact, so its own ways can
            // contradict each other. A single name contradicts nothing.
            let mut disputed = !fact.value.is_name();
            let mut wider = BTreeSet::new();
            for other in &groups[fact.property.as_str()] {
                let Some(same) = self.meets(fact, other, model) else {
                    continue;
                };
                disputed = true;
                sides = sides.or(&other.reasons);
                if let Some(same) = same {
                    sides = sides.or(&same);
                }
                if let (Value::Thing(a), Value::Thing(b)) = (&fact.value, &other.value) {
                    if let Some(different) = model.difference(a, b) {
                        sides = sides.or(&different);
                    }
                    if fact.within != other.within && !model.different.is_empty() {
                        for earlier in &wider {
                            if let Some(apart) = model.difference(earlier, b) {
                                sides = sides.or(&apart);
                            }
                        }
                        wider.insert(b.clone());
                    }
                }
            }
            let single = &self.singles[fact.property.as_str()];
            if disputed {
                model.clash(ConflictKind::SingleValue, &[&sides], Some(single));
            }
            found.push(Fact {
                reasons: fact.reasons.clone().beside(&sides).beside(single),
                ..fact.clone()
            });
        }
        merged(self.exact, found)
    }

    /// Whether a fact gives the one value of its property.
    fn counts(&self, fact: &Fact) -> bool {
        self.singles.contains_key(fact.property.as_str())
            && !fact.denied
            && fact.holds == Holds::Yes
            && !matches!(fact.value, Value::Absent(_))
    }

    fn single_valued<'f>(&self, facts: &'f [Fact]) -> BTreeMap<&'f str, Vec<&'f Fact>> {
        let mut groups: BTreeMap<&str, Vec<&Fact>> = BTreeMap::new();
        for fact in facts.iter().filter(|fact| self.counts(fact)) {
            groups.entry(&fact.property).or_default().push(fact);
        }
        groups
    }

    /// Whether another fact gives a value for the same thing wherever this one holds,
    /// and why the two names mean one thing.
    fn meets(&self, fact: &Fact, other: &Fact, model: &Model) -> Option<Option<Reasons>> {
        let is_itself = other.value == fact.value
            && other.subject == fact.subject
            && other.within == fact.within;
        if is_itself {
            return None;
        }
        let same = model.sameness(&fact.subject, &other.subject)?;
        let other_unit = matches!(
            (&fact.value, &other.value),
            (Value::Quantity { unit: a, .. }, Value::Quantity { unit: b, .. }) if a != b
        );
        (!other_unit && self.state.applies(&other.within, &fact.within)).then_some(same)
    }

    /// Finds facts that are both stated and denied where both apply.
    fn find_denials(&self, facts: &[Fact], model: &mut Model) {
        let certain = |fact: &&Fact| fact.holds == Holds::Yes && fact.property != IS;
        let inapplicable = Value::Absent(Absence::NotApplicable);
        for none in facts.iter().filter(certain) {
            if none.denied || none.value != inapplicable {
                continue;
            }
            for stated in facts.iter().filter(certain) {
                if !stated.denied
                    && stated.property == none.property
                    && !matches!(stated.value, Value::Absent(_))
                    && (self.state.applies(&none.within, &stated.within)
                        || self.state.applies(&stated.within, &none.within))
                    && let Some(same) = model.sameness(&none.subject, &stated.subject)
                {
                    let sides = [Some(&none.reasons), Some(&stated.reasons), same.as_ref()];
                    model.clash(
                        ConflictKind::NotApplicable,
                        &sides.into_iter().flatten().collect::<Vec<_>>(),
                        None,
                    );
                }
            }
        }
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
                // Whoever denies a range denies every value in it.
                let within = stated.value.lies_in(&denial.value);
                let equal = model.equal(&denial.value, &stated.value);
                let Some((holds, value)) = (if within {
                    Some((Holds::Yes, None))
                } else {
                    equal
                }) else {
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
                model.clash(ConflictKind::Denial, &sides, None);
            }
        }
    }
}

impl Model<'_> {
    fn uses_calculated_filter(&self, witness: &Witness) -> bool {
        fn calculated(expr: &Expression) -> bool {
            match expr {
                Expression::Term(_) => false,
                Expression::InUnit(value, _) => calculated(value),
                Expression::Apply(..) => true,
            }
        }
        witness
            .applications
            .iter()
            .chain(&witness.qualifying_applications)
            .any(|app| {
                let (id, index) = &app.conclusion.as_ref().expect("rule in a conflict").at;
                let Claim::Rule(rule) = &self.state.interpretation(id).unwrap().claims[*index]
                else {
                    unreachable!("rule position")
                };
                rule.conditions.iter().enumerate().any(|(i, c)| match c {
                    Condition::Stated { value, .. } => calculated(value),
                    Condition::Named(name, value) => {
                        // A named result used only in the head is not a filter.
                        let mut used = false;
                        terms_of(&rule.conditions[i + 1..], &mut |t| {
                            used |= matches!(t,Term::Variable(v) if v==name);
                        });
                        used && calculated(value)
                    }
                    Condition::Compared(a, _, b) => calculated(a) || calculated(b),
                    Condition::Count { .. } | Condition::Sum { .. } => false,
                })
            })
    }

    // The full evaluation can stop before it materialises another proof.
    // Recheck just the applications cited in that proof. A rule position
    // alone does not tell us which subject or range the trial used.
    pub(crate) fn permits_reduction(&self, smaller: &Conflict) -> bool {
        let before = &self
            .first_conflict
            .as_ref()
            .expect("original conflict")
            .witness;
        let used = &smaller.witness;
        for app in used
            .applications
            .iter()
            .chain(&used.qualifying_applications)
        {
            if before
                .applications
                .iter()
                .chain(&before.qualifying_applications)
                .any(|old| app.covers(old))
            {
                continue;
            }
            let conclusion = app.conclusion.as_ref().expect("rule in a conflict");
            let (id, at) = &conclusion.at;
            let Claim::Rule(rule) = &self.state.interpretation(id).unwrap().claims[*at] else {
                unreachable!("rule position")
            };
            let mut start = Row::showing(&[]);
            start.within.clone_from(&rule.within);
            let mut gaps = Diagnostics::default();
            let available = self
                .solve_with(&rule.conditions, start, &mut gaps)
                .into_iter()
                .any(|mut row| {
                    if row.values != app.bindings
                        || row.within != app.within
                        || row.holds != app.holds
                    {
                        return false;
                    }
                    let expression = self.settle(&rule.value, &mut row);
                    self.term(&rule.subject, &row) == Some(Value::Thing(conclusion.subject.clone()))
                        && self.computed(&expression, &mut row, &mut gaps).as_ref()
                            == Some(&conclusion.value)
                });
            if !available || self.exhausted() {
                return false;
            }
        }
        true
    }

    /// Records that these cannot all hold. What only makes them exclude each other
    /// is no side of its own.
    fn clash(&mut self, kind: ConflictKind, sides: &[&Reasons], background: Option<&Reasons>) {
        let sides = sides.iter().copied().cloned();
        if self.exact {
            let all = sides.chain(background.cloned()).reduce(|a, b| a.and(&b));
            if let Some(all) = all {
                let mut grounds = all.first().clone();
                let witness = &all.witnesses()[0];
                // Two prices in separate contexts may clash only because a
                // third claim establishes a scope in which both apply.
                for input in &witness.qualified_by {
                    if let Input::Claim(id, _) = input {
                        grounds.extend(self.state.closure(id));
                    }
                }
                self.first_conflict.get_or_insert_with(|| Conflict {
                    kind,
                    grounds: grounds.clone(),
                    witness: witness.clone(),
                });
                self.conflicts.push(grounds);
            }
        } else {
            // What a source is said to have said rests on nobody's claim. As a side
            // of its own it would make the dispute affect every answer.
            let any = sides
                .filter(|side| !side.first().is_empty())
                .reduce(|a, b| a.or(&b));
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
        // Links run both ways, so only the neighbours of a name can meet through it.
        for through in &names {
            let neighbours = self.same[through].clone();
            for from in neighbours.keys() {
                let first = self.same[from][through].clone();
                for (to, second) in &neighbours {
                    if to != from {
                        self.link(from, to, &first.and(second));
                    }
                }
            }
        }
        if self.exact {
            return;
        }
        // Whatever says something about one of the names matters for all of them.
        for from in &names {
            let others = self.same[from].values();
            let Some(all) = others.cloned().reduce(|all, one| all.beside(&one)) else {
                continue;
            };
            for to in self.same[from].keys().cloned().collect::<Vec<_>>() {
                if let Some(reasons) = self.same.get_mut(&to).and_then(|to| to.get_mut(from)) {
                    *reasons = reasons.clone().beside(&all);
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
        if !a.is_like(b) {
            return None;
        }
        match a.compare(Comparison::Equal, b) {
            Some(holds @ (Holds::Yes | Holds::Possibly)) => Some((holds, None)),
            _ => None,
        }
    }

    /// Finds every way to meet the conditions.
    pub fn solve(
        &self,
        conditions: &[Condition],
        start: Row,
        gaps: &mut BTreeSet<Gap>,
    ) -> Vec<Row> {
        Diagnostics::plain(gaps, |d| self.solve_with(conditions, start, d))
    }

    pub(crate) fn solve_with(
        &self,
        conditions: &[Condition],
        start: Row,
        gaps: &mut Diagnostics,
    ) -> Vec<Row> {
        self.run(conditions, start, None, gaps)
    }

    /// Like [`Model::solve`], and also keeps what certainly fails a condition,
    /// marked with [`Holds::No`]. The second value says whether something was
    /// dropped because nothing is known about it. Then nobody can say that no
    /// candidate meets the conditions.
    pub fn decide(
        &self,
        conditions: &[Condition],
        start: Row,
        gaps: &mut BTreeSet<Gap>,
    ) -> (Vec<Row>, bool) {
        Diagnostics::plain(gaps, |d| self.decide_with(conditions, start, d))
    }

    pub(crate) fn decide_with(
        &self,
        conditions: &[Condition],
        start: Row,
        gaps: &mut Diagnostics,
    ) -> (Vec<Row>, bool) {
        let mut undecided = false;
        let rows = self.run(conditions, start, Some(&mut undecided), gaps);
        (rows, undecided)
    }

    fn run(
        &self,
        conditions: &[Condition],
        start: Row,
        mut undecided: Option<&mut bool>,
        gaps: &mut Diagnostics,
    ) -> Vec<Row> {
        let keep_failed = undecided.is_some();
        let rule = self.exact && start.rule.is_some();
        let mut rows = vec![start];
        // In a reach evaluation, rows for which the search may end here. What they
        // rest on decides whether anyone can say that nothing was found.
        let mut ended = Vec::new();
        for condition in conditions {
            // Every row visits at least this subject's own facts in about().
            // Avoid materialising a product already certain to exceed the limit.
            if rule
                && let Condition::Stated {
                    subject: Term::Fixed(Value::Thing(id)),
                    property,
                    denied,
                    ..
                } = condition
                && let Some(entries) = self.index.get(property)
                && let Some(facts) = entries[usize::from(*denied)].get(id)
                && scan_exceeds_budget(self.effort(), rows.len(), facts.len())
            {
                self.steps.set(MAX_STEPS + 1);
                return Vec::new();
            }
            let mut next = Vec::new();
            for row in &rows {
                let before = next.len();
                self.step(condition, row, keep_failed, gaps, &mut next);
                if let Some(undecided) = &mut undecided
                    && (next.len() == before || !self.exact)
                {
                    // Once a condition fails, silence about the others changes
                    // nothing. A reach evaluation marks what may have failed.
                    if row.holds == Holds::No {
                        next.push(row.clone());
                    } else if self.exact {
                        **undecided = true;
                    } else {
                        ended.push(row.clone());
                    }
                }
            }
            rows = self.merge_rows(next);
        }
        rows.extend(ended);
        rows
    }

    /// Extends one row by whatever meets one condition.
    fn step(
        &self,
        condition: &Condition,
        row: &Row,
        keep_failed: bool,
        gaps: &mut Diagnostics,
        next: &mut Vec<Row>,
    ) {
        for mut row in self.bind_units(condition, row) {
            let condition = &self.settle_condition(condition, &mut row);
            let row = &row;
            match condition {
                Condition::Stated { .. } => {
                    self.find(condition, row, gaps, next);
                    if keep_failed {
                        let mut failed = Vec::new();
                        // One certain failure is enough, whatever else is open.
                        let start = Row {
                            holds: Holds::Yes,
                            ..row.clone()
                        };
                        self.find(&opposite(condition), &start, gaps, &mut failed);
                        failed.retain(|row| row.holds == Holds::Yes || !self.exact);
                        next.extend(failed.into_iter().map(|row| Row {
                            holds: Holds::No,
                            ..row
                        }));
                    }
                }
                Condition::Compared(left, comparison, right) => {
                    next.extend(self.compare(left, *comparison, right, row, keep_failed, gaps));
                }
                Condition::Named(name, value) => {
                    let mut row = row.clone();
                    if let Some(value) = self.computed(value, &mut row, gaps) {
                        row.values.insert(name.clone(), value);
                        next.push(row);
                    }
                }
                Condition::Count {
                    result,
                    counted,
                    of,
                } => {
                    for count in self.count(result, counted, of, row, gaps) {
                        // Reach needs the union to discover incompatible scopes,
                        // but a later condition may name just one usable scope.
                        if !self.exact && count.within != row.within {
                            let mut possible = count.clone();
                            possible.within.clone_from(&row.within);
                            next.push(possible);
                        }
                        next.push(count);
                    }
                }
                Condition::Sum { .. } => {
                    next.extend(self.sum(condition, row, gaps, None));
                }
            }
        }
    }

    /// In a reach evaluation the unit of an unknown number is open, so a variable
    /// for it stands for every context in turn.
    fn bind_units(&self, condition: &Condition, row: &Row) -> Vec<Row> {
        let Condition::Stated {
            value: Expression::InUnit(_, Term::Variable(name)),
            ..
        } = condition
        else {
            return vec![row.clone()];
        };
        if self.exact || row.values.contains_key(name) {
            return vec![row.clone()];
        }
        let units = self.state.contexts();
        units
            .map(|unit| row.with(name, Value::Thing(unit.clone())))
            .collect()
    }

    /// The recorded and derived facts about a property. If the subject is known,
    /// only those about it under any of its names.
    fn about(&self, property: &str, denied: bool, subject: Option<&Value>) -> Vec<&Fact> {
        let Some(of_property) = self.index.get(property) else {
            return Vec::new();
        };
        let of_property = &of_property[usize::from(denied)];
        let found: Vec<&Fact> = match subject {
            Some(Value::Thing(id)) => {
                let others = self.same.get(id).into_iter().flat_map(BTreeMap::keys);
                std::iter::once(id)
                    .chain(others.filter(|other| *other != id))
                    .filter_map(|name| of_property.get(name))
                    .flatten()
                    .map(|at| &self.facts[*at])
                    .collect()
            }
            // A number or a date is no subject.
            Some(_) => Vec::new(),
            None => of_property
                .values()
                .flatten()
                .map(|at| &self.facts[*at])
                .collect(),
        };
        self.steps.set(self.steps.get() + found.len() + 1);
        found
    }

    /// How many recorded or derived facts were looked at so far.
    pub fn effort(&self) -> usize {
        self.earlier + self.steps.get()
    }

    /// Whether the evaluation took too long and left something out.
    pub fn exhausted(&self) -> bool {
        self.steps.get() > MAX_STEPS
    }

    fn merge_rows(&self, rows: Vec<Row>) -> Vec<Row> {
        type Key = (BTreeMap<String, Value>, BTreeSet<Id>);
        let Some(shown) = rows.first().map(|row| row.shown.clone()) else {
            return rows;
        };
        let rule = rows[0].rule.clone();
        let mut found: BTreeMap<Key, (Holds, Reasons)> = BTreeMap::new();
        for row in rows {
            found
                .entry((row.values, row.within))
                .and_modify(|(holds, reasons)| {
                    if !self.exact {
                        *holds = row.holds.min(*holds);
                        *reasons = reasons.or(&row.reasons);
                    } else if row.holds > *holds {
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
                rule: rule.clone(),
                values,
                within,
                holds,
                reasons,
                shown: shown.clone(),
            })
            .collect()
    }

    fn find(&self, condition: &Condition, row: &Row, gaps: &mut Diagnostics, found: &mut Vec<Row>) {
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
        if *denied {
            self.find_missing(condition, row, gaps, found);
            self.find_other_values(condition, row, found);
        }
        if *denied && property == IS {
            for ((a, b), reasons) in &self.different {
                for (a, b) in [(a, b), (b, a)] {
                    let (a, b) = (Value::Thing(a.clone()), Value::Thing(b.clone()));
                    if let Some(row) = self.unify(subject, &a, row.clone(), gaps)
                        && let Some(mut row) = self.unify_expression(value, &b, row, gaps)
                    {
                        row.reasons = row.reasons.and(reasons);
                        found.push(row);
                    }
                }
            }
        }
        if !*denied && property == IS {
            self.find_names(subject, value, row, found);
        }
        if self.exhausted() {
            return;
        }
        // Fixed text unifies only with identical text. A bound subject still
        // needs the normal lookup through its other names.
        let bound = self.term(subject, row);
        let candidates = if bound.is_none()
            && let Expression::Term(Term::Fixed(Value::Text(text))) = value
            && let Some(labels) = self.literals.get(&(property.as_str(), *denied))
            && let Some(matches) = labels.get(text.as_str())
        {
            self.steps.set(self.steps.get() + matches.len() + 1);
            matches.iter().map(|&at| &self.facts[at]).collect()
        } else {
            self.about(property, *denied, bound.as_ref())
        };
        for fact in candidates {
            if is_identity(fact, *denied) {
                continue;
            }
            let mut row = row.clone();
            if within.is_none()
                && let Some(reasons) = self.never_together(&row.within, &fact.within)
            {
                if self.exact {
                    if let Some(blocked) = &mut gaps.blocked {
                        let mut probe = Diagnostics::default();
                        let name = Value::Thing(fact.subject.clone());
                        if let Some(hit) = self.unify(subject, &name, row, &mut probe)
                            && let Some(hit) =
                                self.unify_expression(value, &fact.value, hit, &mut probe)
                        {
                            blocked.push(hit.reasons.and(&fact.reasons).and(&reasons));
                        }
                    }
                    continue;
                }
                row.reasons = row.reasons.beside(&reasons);
            }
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
            let held = row.holds;
            if let Some(row) = self.unify(subject, &subject_value, row, gaps)
                && let Some(mut row) = self.unify_expression(value, &fact.value, row, gaps)
            {
                // Asking for a range is answered by any value in it. A denied range
                // answers for every value in it.
                if self.exact
                    && !matches!(value, Expression::Term(Term::Variable(_)))
                    && let Some(asked) = self.compute(value, &row, &mut Diagnostics::default())
                    && (if *denied {
                        asked.lies_in(&fact.value)
                    } else {
                        fact.value.lies_in(&asked)
                    })
                {
                    row.holds = held;
                }
                row.reasons = row.reasons.and(&fact.reasons);
                found.push(row);
            }
        }
    }

    /// Finds the other names of a thing. Here a name stands for itself, because
    /// every name would otherwise be answered with itself.
    fn find_names(&self, subject: &Term, value: &Expression, row: &Row, found: &mut Vec<Row>) {
        let Expression::Term(value) = value else {
            return;
        };
        let (first, second) = (self.term(subject, row), self.term(value, row));
        let fits = |wanted: &Option<Value>, name: &Id| {
            wanted
                .as_ref()
                .is_none_or(|wanted| *wanted == Value::Thing(name.clone()))
        };
        for (name, others) in self.same.iter().filter(|(name, _)| fits(&first, name)) {
            for (other, reasons) in others.iter().filter(|(other, _)| fits(&second, other)) {
                let mut row = row.clone();
                for (term, id) in [(subject, name), (value, other)] {
                    if let Term::Variable(variable) = term {
                        row = row.with(variable, Value::Thing(id.clone()));
                    }
                }
                row.reasons = row.reasons.and(reasons);
                found.push(row);
            }
        }
    }

    /// Denies what a complete record does not contain. It is read by name: whoever
    /// thinks that a listed name means the one asked for has to say so.
    fn find_missing(
        &self,
        condition: &Condition,
        row: &Row,
        gaps: &mut Diagnostics,
        found: &mut Vec<Row>,
    ) {
        let Condition::Stated { subject, value, .. } = condition else {
            return;
        };
        let bound = match value {
            Expression::Term(term) => self.term(term, row).is_some(),
            // Everything else is calculated from values that are known here.
            _ => self
                .compute(value, row, &mut Diagnostics::default())
                .is_some(),
        };
        let thing = matches!(self.term(subject, row), Some(Value::Thing(_)));
        if !thing || !bound {
            return;
        }
        let Some(reasons) = self.recorded_completely(condition, row) else {
            return;
        };
        if self.unlike_any(condition, row, gaps) {
            return;
        }
        let mut stated = Vec::new();
        let mut probe = row.apart();
        if self.exact {
            // The opposite statement qualifies the denial. Keep bindings
            // and scope, but do not inherit an unrelated earlier ground.
            probe.reasons = Reasons::one(Support::new());
        }
        self.find(&opposite(condition), &probe, gaps, &mut stated);
        let mut missing = row.clone();
        missing.reasons = row.reasons.and(&reasons);
        if !self.exact {
            for row in stated {
                missing.reasons = missing.reasons.beside(&row.reasons);
            }
            missing.reasons = self.beside_all(missing.reasons, condition, row);
        } else {
            match stated.iter().map(|row| row.holds).max() {
                Some(Holds::Yes) => return,
                Some(holds) => {
                    missing.holds = missing.holds.min(Holds::Possibly);
                    if let Some(positive) = stated.iter().find(|r| r.holds == holds) {
                        missing.reasons.qualify(&positive.reasons);
                    }
                }
                None => {}
            }
        }
        found.push(missing);
    }

    /// Adds everything recorded about the property. What cannot be compared with the
    /// value looked for, such as an amount in another unit, keeps a complete record
    /// from denying it.
    fn beside_all(&self, reasons: Reasons, condition: &Condition, row: &Row) -> Reasons {
        let Condition::Stated {
            subject, property, ..
        } = condition
        else {
            return reasons;
        };
        let known = self.term(subject, row);
        let about = self.about(property, false, known.as_ref());
        about
            .into_iter()
            .fold(reasons, |all, fact| all.beside(&fact.reasons))
    }

    /// If a property has one value, any other value is denied.
    fn find_other_values(&self, condition: &Condition, row: &Row, found: &mut Vec<Row>) {
        let Condition::Stated {
            subject,
            property,
            value,
            within,
            ..
        } = condition
        else {
            return;
        };
        let Some(single) = self.singles.get(property.as_str()) else {
            return;
        };
        let subject = self.term(subject, row);
        let mut candidate = row.clone();
        let (Some(Value::Thing(id)), Some(wanted)) = (
            &subject,
            self.computed(value, &mut candidate, &mut Diagnostics::default()),
        ) else {
            return;
        };
        for fact in self.about(property, false, subject.as_ref()) {
            let place = BTreeSet::from_iter(within.clone());
            if within.is_some() && !self.state.applies(&fact.within, &place) {
                continue;
            }
            let (one, different) = match self.exact {
                true => self.relation(&fact.value, &wanted),
                false => (Holds::No, None),
            };
            let absent = |value: &Value| matches!(value, Value::Absent(_));
            if one != Holds::No
                || fact.holds != Holds::Yes
                || absent(&fact.value)
                || absent(&wanted)
            {
                continue;
            }
            let mut row = candidate.clone();
            if within.is_none() {
                if let Some(reasons) = self.never_together(&row.within, &fact.within) {
                    if self.exact {
                        continue;
                    }
                    row.reasons = row.reasons.beside(&reasons);
                }
                row.within.extend(fact.within.iter().cloned());
            }
            let same = self.sameness(id, &fact.subject).flatten();
            row.reasons = row.reasons.and(&fact.reasons).and(single);
            for reasons in [same, different].into_iter().flatten() {
                row.reasons = row.reasons.and(&reasons);
            }
            if !self.exact
                && let (Value::Thing(a), Value::Thing(b)) = (&fact.value, &wanted)
                && let Some(different) = self.difference(a, b)
            {
                row.reasons = row.reasons.beside(&different);
            }
            found.push(row);
        }
    }

    /// Why nothing can be in all of these contexts at once.
    pub(crate) fn never_together(
        &self,
        some: &BTreeSet<Id>,
        others: &BTreeSet<Id>,
    ) -> Option<Reasons> {
        let apart = self.disjoint.iter().filter(|(contexts, _)| {
            let parts = |places: &BTreeSet<Id>| -> BTreeSet<&Id> {
                let belongs = |context: &&Id| {
                    places
                        .iter()
                        .any(|place| self.state.belongs(place, context))
                };
                contexts.iter().filter(belongs).collect()
            };
            let (some, others) = (parts(some), parts(others));
            some.iter()
                .any(|one| others.iter().any(|other| one != other))
        });
        apart
            .map(|(_, reasons)| reasons.clone())
            .reduce(|a, b| a.or(&b))
    }

    /// Whether something is recorded that cannot be compared with what is looked
    /// for, such as a date of unknown style or an amount in another unit. It might
    /// be the same, so completeness does not deny it.
    fn unlike_any(&self, condition: &Condition, row: &Row, gaps: &mut Diagnostics) -> bool {
        let Condition::Stated {
            subject,
            property,
            value,
            within,
            ..
        } = condition
        else {
            return false;
        };
        if !self.exact {
            return false;
        }
        let wanted = self.compute(value, row, &mut Diagnostics::default());
        let unit = match value {
            Expression::InUnit(_, unit) => self.term(unit, row),
            _ => None,
        };
        let mut found = false;
        for fact in self.about(property, false, self.term(subject, row).as_ref()) {
            let place = BTreeSet::from_iter(within.clone());
            if within.is_some() && !self.state.applies(&fact.within, &place) {
                continue;
            }
            let other_unit = match (&unit, &fact.value) {
                (Some(Value::Thing(unit)), Value::Quantity { unit: counted, .. }) => {
                    counted.as_ref() != Some(unit)
                }
                _ => false,
            };
            let unlike = match &wanted {
                Some(wanted) => fact.value.compare(Comparison::Equal, wanted).is_none(),
                None => other_unit,
            };
            if !unlike {
                continue;
            }
            found = true;
            let wanted = wanted.clone().or(unit.clone());
            if !self.note_undated(&fact.value, gaps)
                && let Some(wanted) = wanted
                && !self.note_undated(&wanted, gaps)
            {
                gaps.insert(Gap::Incomparable(fact.value.clone(), wanted));
            }
        }
        found
    }

    /// Whether someone claims that everything the condition could find is recorded.
    fn recorded_completely(&self, condition: &Condition, row: &Row) -> Option<Reasons> {
        let Condition::Stated {
            subject,
            property,
            value,
            ..
        } = condition
        else {
            return None;
        };
        let covered = |pattern: &Term, wanted: Option<Value>| match pattern {
            Term::Variable(_) => Some(None),
            Term::Fixed(fixed) => match self.equal(fixed, &wanted?)? {
                (Holds::Yes, reasons) => Some(reasons),
                (_, reasons) => (!self.exact).then_some(reasons),
            },
        };
        // A complete list can establish a denial or a zero count. Attach
        // the calculated filter to that proof only if a list covers it.
        let mut filter = row.clone();
        filter.reasons = Reasons::one(Support::new());
        let wanted = self.computed(value, &mut filter, &mut Diagnostics::default());
        let claims = self.complete.iter().filter_map(|complete| {
            if complete.property != property {
                return None;
            }
            let subject = self.term(subject, row);
            // Of a number or a date nothing is recorded, completely or not.
            if !matches!(subject, None | Some(Value::Thing(_))) {
                return None;
            }
            // A variable used twice covers only what is the same in both places.
            let both = match (complete.subject, complete.value) {
                (Term::Variable(a), Term::Variable(b)) if a == b => {
                    self.equal(subject.as_ref()?, wanted.as_ref()?)?.1
                }
                _ => None,
            };
            let subject = covered(complete.subject, subject)?;
            let value = covered(complete.value, wanted.clone())?;
            let same = subject.into_iter().chain(value).chain(both);
            Some(same.fold(complete.reasons.clone(), |all, one| all.and(&one)))
        });
        claims
            .reduce(|a, b| a.or(&b))
            .map(|reasons| reasons.and(&filter.reasons))
    }

    /// Notes why a date as written cannot be used. Returns whether it is one.
    pub(crate) fn note_undated(&self, value: &Value, gaps: &mut Diagnostics) -> bool {
        let Value::Dates { style, .. } = value else {
            return false;
        };
        gaps.insert(match self.style(style) {
            Some(_) => Gap::NoSuchDate(value.clone()),
            None => Gap::StyleOfDating(style.clone()),
        });
        true
    }

    fn stated_style(&self, style: &Id, property: &str) -> &[(String, Reasons)] {
        let key = (style.clone(), property.to_string());
        self.styles.get(&key).map_or(&[], Vec::as_slice)
    }

    fn style(&self, style: &Id) -> Option<(Calendar, NewYear, Reasons)> {
        let calendar = self.stated_style(style, CALENDAR);
        let new_year = self.stated_style(style, YEAR_BEGINS);
        let ([(calendar, first)], [(new_year, second)]) = (calendar, new_year) else {
            return None;
        };
        Some((
            Calendar::parse(calendar)?,
            NewYear::parse(new_year)?,
            first.and(second),
        ))
    }

    /// The days a date as written can mean. `None` for other values, and for dates
    /// whose style is not established or does not have them.
    fn days(&self, value: &Value) -> Option<(Value, Reasons)> {
        let Value::Dates { possible, style } = value else {
            return None;
        };
        if !self.exact {
            let stated = [CALENDAR, YEAR_BEGINS].map(|property| self.stated_style(style, property));
            let all = stated.into_iter().flatten().map(|(_, reasons)| reasons);
            let none = Reasons::one(Support::new());
            return Some((Value::Unknown, all.fold(none, |all, one| all.beside(one))));
        }
        let (calendar, new_year, reasons) = self.style(style)?;
        let intervals: Option<Vec<Interval>> = possible
            .iter()
            .map(|span| {
                let days = span.intervals(calendar, new_year)?;
                (!days.iter().any(Interval::is_empty)).then_some(days)
            })
            .collect::<Option<Vec<_>>>()
            .map(|parts| parts.concat());
        let days = Value::days(Extent::of(intervals?)?, calendar);
        Some((days, reasons))
    }

    /// Replaces dates written in a rule or a question by days.
    fn settle(&self, expression: &Expression, row: &mut Row) -> Expression {
        match expression {
            Expression::Term(Term::Fixed(value)) => match self.days(value) {
                Some((days, reasons)) => {
                    row.reasons = if self.exact {
                        row.reasons.and(&reasons)
                    } else {
                        row.reasons.clone().beside(&reasons)
                    };
                    Expression::Term(Term::Fixed(days))
                }
                None => expression.clone(),
            },
            Expression::Term(_) => expression.clone(),
            Expression::Apply(function, arguments) => {
                let settled = arguments.iter().map(|one| self.settle(one, row)).collect();
                Expression::Apply(*function, settled)
            }
            Expression::InUnit(number, unit) => {
                Expression::InUnit(Box::new(self.settle(number, row)), unit.clone())
            }
        }
    }

    fn settle_condition(&self, condition: &Condition, row: &mut Row) -> Condition {
        let mut settled = condition.clone();
        match &mut settled {
            Condition::Stated { value, .. } | Condition::Named(_, value) => {
                *value = self.settle(value, row);
            }
            Condition::Compared(left, _, right) => {
                *left = self.settle(left, row);
                *right = self.settle(right, row);
            }
            // Their conditions are settled when they are evaluated.
            Condition::Count { .. } | Condition::Sum { .. } => {}
        }
        settled
    }

    fn unify(
        &self,
        term: &Term,
        value: &Value,
        mut row: Row,
        gaps: &mut Diagnostics,
    ) -> Option<Row> {
        let known = match term {
            Term::Fixed(fixed) => fixed.clone(),
            Term::Variable(name) => match row.values.get(name) {
                // Two missing values are not one value.
                Some(Value::Absent(_)) => return None,
                Some(known) => known.clone(),
                None if matches!(value, Value::Absent(_)) && !row.shown.contains(name) => {
                    return None;
                }
                None => return Some(row.with(name, value.clone())),
            },
        };
        // Then it is no gap that the style of a date is not known.
        if !known.is_like(value) {
            return None;
        }
        if self.note_undated(&known, gaps) | self.note_undated(value, gaps) {
            return None;
        }
        let (holds, reasons) = self.equal(&known, value)?;
        row.holds = row.holds.min(holds);
        // From here on only the values both allow come into question.
        if let Term::Variable(name) = term
            && holds == Holds::Possibly
            && let Some(both) = known.intersect(value)
        {
            row.values.insert(name.clone(), both);
        }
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
        gaps: &mut Diagnostics,
    ) -> Option<Row> {
        match expression {
            Expression::Term(term) => self.unify(term, value, row, gaps),
            Expression::InUnit(number, unit) => match value {
                Value::Unknown => self.unify_expression(number, value, row, gaps),
                Value::Quantity {
                    number: amount,
                    unit: Some(counted),
                } => {
                    let row = self.unify(unit, &Value::Thing(counted.clone()), row, gaps)?;
                    let amount = Value::Quantity {
                        number: amount.clone(),
                        unit: None,
                    };
                    self.unify_expression(number, &amount, row, gaps)
                }
                _ => None,
            },
            Expression::Apply(..) => {
                let mut row = row;
                let computed = self.computed(expression, &mut row, gaps)?;
                self.unify(&Term::Fixed(computed), value, row, gaps)
            }
        }
    }

    fn term(&self, term: &Term, row: &Row) -> Option<Value> {
        let value = match term {
            Term::Fixed(value) => value.clone(),
            Term::Variable(name) => row.values.get(name)?.clone(),
        };
        Some(if self.exact { value } else { coarse(value) })
    }

    // Probes for missing values never become evidence of a derivation.
    fn compute(&self, expression: &Expression, row: &Row, gaps: &mut Diagnostics) -> Option<Value> {
        self.expression_value(expression, row, gaps, &mut |_| {})
    }

    fn computed(
        &self,
        expression: &Expression,
        row: &mut Row,
        gaps: &mut Diagnostics,
    ) -> Option<Value> {
        if !self.exact || matches!(expression, Expression::Term(_)) {
            return self.compute(expression, row, gaps);
        }
        let mut calculations = Vec::new();
        let value =
            self.expression_value(expression, row, gaps, &mut |step| calculations.push(step))?;
        for calculation in calculations {
            row.record(calculation);
        }
        Some(value)
    }

    fn expression_value(
        &self,
        expression: &Expression,
        row: &Row,
        gaps: &mut Diagnostics,
        record: &mut impl FnMut(Calculation),
    ) -> Option<Value> {
        match expression {
            Expression::Term(term) => self.term(term, row),
            Expression::InUnit(number, unit) => {
                let value = self.expression_value(number, row, gaps, record)?;
                // A unit bound to an unknown value is itself unknown.
                let unit = self.term(unit, row);
                match (value, unit) {
                    (Value::Unknown, Some(Value::Thing(unit))) => Some(any_amount(Some(unit))),
                    (Value::Unknown, _) => Some(Value::Unknown),
                    (_, unit) if !self.exact && !matches!(unit, Some(Value::Thing(_))) => {
                        Some(Value::Unknown)
                    }
                    (Value::Quantity { number, unit: None }, Some(Value::Thing(unit))) => {
                        let result = Value::Quantity {
                            number: number.clone(),
                            unit: Some(unit.clone()),
                        };
                        if self.exact {
                            record(Calculation::InUnit(
                                Value::Quantity { number, unit: None },
                                unit,
                                result.clone(),
                            ));
                        }
                        Some(result)
                    }
                    (_, Some(_)) if !self.exact => Some(Value::Unknown),
                    (value, unit) => {
                        gaps.insert(Gap::Incalculable(value, unit?));
                        None
                    }
                }
            }
            Expression::Apply(function, arguments) => {
                let first = self.expression_value(&arguments[0], row, gaps, record)?;
                let second = match arguments.get(1) {
                    Some(argument) => self.expression_value(argument, row, gaps, record)?,
                    None => first.clone(),
                };
                if !self.exact {
                    return Some(Value::Unknown);
                }
                let result = if let [left, right] = arguments.as_slice()
                    && same_operand(left, right)
                {
                    repeated_operand(*function, &first)
                } else {
                    calculate(*function, &first, &second)
                };
                if let Some(value) = &result {
                    let mut operands = vec![first];
                    if arguments.len() == 2 {
                        operands.push(second);
                    }
                    record(Calculation::Apply(*function, operands, value.clone()));
                } else if !(self.note_undated(&first, gaps) | self.note_undated(&second, gaps)) {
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
        gaps: &mut Diagnostics,
    ) -> Option<Row> {
        let mut row = row.clone();
        let mut a = self.computed(left, &mut row, gaps)?;
        let mut b = self.computed(right, &mut row, gaps)?;
        if !self.exact {
            // Amounts in different units leave a gap, which has to be reported.
            for value in [&mut a, &mut b] {
                if value.is_range() {
                    *value = Value::Unknown;
                }
            }
        }
        // Two missing values are not one value. A reason has to be asked for by name.
        let named =
            |side: &Expression| matches!(side, Expression::Term(Term::Fixed(Value::Absent(_))));
        if matches!((&a, &b), (Value::Absent(_), Value::Absent(_))) && !named(left) && !named(right)
        {
            gaps.insert(Gap::Incomparable(a, b));
            return None;
        }
        let known = (a.clone(), b.clone());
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
                Some(Holds::Possibly)
                    if self.exact && a.is_range() && same_operand(left, right) =>
                {
                    match comparison {
                        Comparison::Equal | Comparison::AtMost | Comparison::AtLeast => Holds::Yes,
                        Comparison::Different | Comparison::Less | Comparison::Greater => Holds::No,
                    }
                }
                Some(holds) => holds,
                None => {
                    if !(self.note_undated(&a, gaps) | self.note_undated(&b, gaps)) {
                        gaps.insert(Gap::Incomparable(a, b));
                    }
                    return None;
                }
            }
        };
        row.holds = row.holds.min(holds);
        if keep_failed && !self.exact {
            row.holds = Holds::No;
        }
        if holds == Holds::Possibly {
            for (term, own, comparison, other) in [
                (left, &known.0, comparison, &known.1),
                (right, &known.1, comparison.turned(), &known.0),
            ] {
                if let Expression::Term(Term::Variable(name)) = term
                    && let Some(narrowed) = own.limited(comparison, other)
                {
                    row.values.insert(name.clone(), narrowed);
                }
            }
        }
        if self.exact && known.0.is_range() && known.1.is_range() {
            row.record(Calculation::Compare(comparison, known.0, known.1, holds));
        }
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

    // Each item needs one proof. Keep incomparable scopes for subsequent
    // rules and denials. A broader proof subsumes a narrower duplicate.
    fn count_scopes<'r, K: Ord>(
        &self,
        rows: &'r [Row],
        key: impl Fn(&'r Row) -> K,
        gaps: &mut Diagnostics,
    ) -> Vec<BTreeSet<Id>> {
        let all: BTreeSet<_> = rows.iter().flat_map(|r| r.within.iter().cloned()).collect();
        if all.is_empty() {
            return vec![all];
        }
        let mut groups = BTreeMap::<K, Vec<&Row>>::new();
        for row in rows {
            let group = groups.entry(key(row)).or_default();
            // The strongest evidence comes first.
            if group.first().is_none_or(|first| first.holds == row.holds) {
                group.push(row);
            }
        }
        let mut groups: Vec<_> = groups.into_values().collect();
        groups.sort_by_key(Vec::len);
        let mut scopes = vec![BTreeSet::new()];
        for group in groups {
            let mut next = Vec::new();
            for previous in &scopes {
                for candidate in &group {
                    let scope = previous | &candidate.within;
                    self.steps.set(self.steps.get() + next.len() + 1);
                    if self.exhausted() {
                        return Vec::new();
                    }
                    if self.never_together(&scope, &scope).is_some()
                        || next.iter().any(|known| self.state.applies(known, &scope))
                    {
                        continue;
                    }
                    next.retain(|known| !self.state.applies(&scope, known));
                    next.push(scope);
                }
            }
            if next.is_empty() {
                gaps.insert(Gap::DisjointContexts(all));
                return next;
            }
            scopes = next;
        }
        scopes
    }

    fn count(
        &self,
        result: &str,
        counted: &Term,
        of: &[Condition],
        row: &Row,
        gaps: &mut Diagnostics,
    ) -> Vec<Row> {
        let inner = Row {
            shown: Arc::default(),
            ..row.apart()
        };
        let mut local = Diagnostics::default();
        if self.exact && !self.disjoint.is_empty() {
            local.blocked = Some(Vec::new());
        }
        let (found, undecided) = self.decide_with(of, inner, &mut local);
        let blocked = local.blocked.take().unwrap_or_default();
        gaps.extend(local);
        let (failed, mut found): (Vec<Row>, Vec<Row>) = found
            .into_iter()
            .partition(|item| self.exact && item.holds == Holds::No);
        found.sort_by_key(|item| {
            let least = item.reasons.first().len();
            (Reverse(item.holds), item.within.len(), least)
        });
        let mut out = row.clone();
        for excluded in &blocked {
            out.reasons = self.also(&out.reasons, excluded);
        }
        // A shared name or an established identification gives alternative
        // proofs for a single item. Keep the identity in the explanation.
        let mut things: Vec<(Value, Holds)> = Vec::new();
        let mut names = BTreeMap::new();
        for item in &found {
            if !self.exact {
                out.within.extend(item.within.iter().cloned());
                out.reasons = self.also(&out.reasons, &item.reasons);
            }
            let Some(value) = self.term(counted, item) else {
                continue;
            };
            if self.exact && names.contains_key(&value) {
                continue;
            }
            let mut known = None;
            for (index, (thing, holds)) in things.iter_mut().enumerate() {
                let (one, reasons) = self.relation(thing, &value);
                if let Some(reasons) = &reasons {
                    out.reasons = self.also(&out.reasons, reasons);
                }
                if one == Holds::Yes {
                    known = Some(index);
                    *holds = item.holds.max(*holds);
                }
            }
            names.insert(value.clone(), known.unwrap_or(things.len()));
            if known.is_none() {
                things.push((value, item.holds));
            }
        }
        let complete = match of {
            [only] if !self.unlike_any(only, row, gaps) => self.recorded_completely(only, row),
            _ => None,
        };
        if !self.exact {
            if let Some(apart) = self.never_together(&out.within, &out.within) {
                out.reasons = out.reasons.beside(&apart);
            }
            if let Some(reasons) = &complete {
                out.reasons = out.reasons.beside(reasons);
                if let [only] = of {
                    out.reasons = self.beside_all(out.reasons, only, row);
                }
            }
            return vec![out.with(result, Value::Unknown)];
        }
        let (proofs, scopes) = if !things.is_empty() {
            let item = |r: &Row| self.term(counted, r).map(|name| names[&name]);
            let scopes = self.count_scopes(&found, item, gaps);
            (found, scopes)
        } else if let Some(reasons) = &complete {
            out.reasons = self.also(&out.reasons, reasons);
            (Vec::new(), vec![BTreeSet::new()])
        } else if !failed.is_empty() && !undecided {
            let scopes = self.count_scopes(&failed, |r| &r.values, gaps);
            (failed, scopes)
        } else {
            gaps.insert(Gap::NothingFound);
            return Vec::new();
        };
        if scopes.is_empty() {
            return Vec::new();
        }
        let certain: Vec<&Value> = things
            .iter()
            .filter(|(_, holds)| *holds == Holds::Yes)
            .map(|(thing, _)| thing)
            .collect();
        let apart = largest_group(certain.len(), |a, b| {
            self.relation(certain[a], certain[b]).0 == Holds::No
        });
        let bound = |count: usize| Some(Number::from_integer(count as i64));
        let number =
            Extent::between(bound(apart), bound(things.len())).expect("ordered count bounds");
        let value = Value::Quantity { number, unit: None };
        scopes
            .into_iter()
            .map(|scope| {
                let mut answer = out.with(result, value.clone());
                answer.within.extend(scope);
                for item in &proofs {
                    if self.state.applies(&item.within, &answer.within) {
                        answer.reasons = self.also(&answer.reasons, &item.reasons);
                    }
                }
                answer
            })
            .collect()
    }

    pub(crate) fn sum(
        &self,
        condition: &Condition,
        row: &Row,
        gaps: &mut Diagnostics,
        check: Option<(&str, &mut SumCauses)>,
    ) -> Option<Row> {
        let Condition::Sum {
            result,
            item,
            property,
            within,
            of,
        } = condition
        else {
            unreachable!("only a sum can be checked against a counting unit");
        };
        let mut out = row.clone();
        let mut items: Vec<Id> = Vec::new();
        let mut members = BTreeMap::new();
        let mut complete = true;
        // The variables projected by the outer question do not expose
        // absent values in the membership test.
        let inner = Row {
            shown: Arc::default(),
            ..row.apart()
        };
        let mut rows = self.solve_with(of, inner, gaps);
        if self.exact {
            keep_general_proofs(self.state, &mut rows);
        }
        if check.is_some() {
            rows.sort_by_key(|r| (Reverse(r.holds), r.within.len()));
        }
        for found in rows {
            let Some(Value::Thing(id)) = self.term(item, &found) else {
                continue;
            };
            if check.is_some() && found.holds != Holds::Yes {
                // Only certain members can establish a duplicate or unit mismatch.
                if !items
                    .iter()
                    .any(|other| self.sameness(other, &id).is_some())
                {
                    gaps.insert(Gap::PossiblyIncluded(id));
                    complete = false;
                }
                continue;
            }
            if self.exact && check.is_some() && members.contains_key(&id) {
                // A second proof cannot narrow an already established entry.
                continue;
            }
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
                if one == Holds::Possibly && self.exact && check.is_none() {
                    gaps.insert(Gap::PossiblySame(other.clone(), id.clone()));
                    complete = false;
                }
            }
            if !known || !self.exact {
                if check.is_some() && found.holds == Holds::Yes {
                    members.insert(id.clone(), found.reasons);
                }
                items.push(id);
            }
        }
        if items.is_empty() {
            gaps.insert(Gap::NothingFound);
            return None;
        }
        let mut sum: Option<Value> = None;
        let mut missing = BTreeSet::new();
        let mut incompatible_units = BTreeSet::new();
        let mut operands = BTreeMap::new();
        let mut amounts = Vec::new();
        // All amounts face the same membership constraints. An earlier
        // operand cannot make a later one disappear from this reading.
        let membership = out.within.clone();
        for id in items {
            let name = "\0amount".to_string();
            let wanted = Condition::Stated {
                subject: Term::Fixed(Value::Thing(id.clone())),
                property: property.clone(),
                value: Expression::Term(Term::Variable(name.clone())),
                denied: false,
                within: within.clone(),
            };
            let start = Row {
                values: BTreeMap::new(),
                within: if self.exact {
                    membership.clone()
                } else {
                    out.within.clone()
                },
                ..out.apart()
            };
            let mut values = self.solve_with(&[wanted], start, gaps);
            if !self.exact {
                for found in values {
                    out.within.extend(found.within.iter().cloned());
                    out.reasons = self.also(&out.reasons, &found.reasons);
                }
                continue;
            }
            keep_general_proofs(self.state, &mut values);
            let found = match values.as_slice() {
                [found] if found.holds == Holds::Yes && found.values[&name].is_range() => found,
                _ => {
                    missing.insert(id);
                    continue;
                }
            };
            let value = &found.values[&name];
            amounts.push((id.clone(), value.clone()));
            if check.is_some()
                && let Value::Quantity { unit, .. } = value
            {
                operands.insert(id, unit.clone());
            }
            // A present but incompatible amount must never look like an absent one.
            if let Some(previous) = &sum {
                let Some(next) = calculate(Function::Add, previous, value) else {
                    // This operand is evidence for a failed addition too.
                    if check.is_some() {
                        out.reasons = found.reasons.clone();
                        out.within.extend(found.within.iter().cloned());
                    }
                    match (previous, value) {
                        (Value::Quantity { unit: a, .. }, Value::Quantity { unit: b, .. })
                            if a != b =>
                        {
                            incompatible_units.extend([a.clone(), b.clone()]);
                        }
                        _ => {
                            gaps.insert(Gap::Incalculable(previous.clone(), value.clone()));
                        }
                    }
                    complete = false;
                    continue;
                };
                sum = Some(next);
            } else {
                sum = Some(value.clone());
            }
            out.reasons = found.reasons.clone();
            out.within.extend(found.within.iter().cloned());
        }
        if !self.exact {
            if let Some(apart) = self.never_together(&out.within, &out.within) {
                out.reasons = out.reasons.beside(&apart);
            }
            return Some(out.with(result, Value::Unknown));
        }
        if self.never_together(&out.within, &out.within).is_some() {
            gaps.insert(Gap::DisjointContexts(out.within.clone()));
            complete = false;
        } else if let Some((key, causes)) = check {
            if !incompatible_units.is_empty() {
                causes.insert(
                    SumCause::IncompatibleUnits {
                        units: incompatible_units,
                        operands,
                    },
                    out.reasons.clone(),
                );
            }
            complete &= self.check_targets(key, members, &mut out, gaps, causes);
            if self.never_together(&out.within, &out.within).is_some() {
                gaps.insert(Gap::DisjointContexts(out.within.clone()));
                causes.clear();
                complete = false;
            }
        } else if !incompatible_units.is_empty() {
            gaps.insert(Gap::IncompatibleUnits(incompatible_units));
        }
        let sum = sum.filter(|_| complete);
        if !missing.is_empty() {
            if let Some(value) = &sum {
                out.record(Calculation::Subtotal(amounts, value.clone()));
                let key = Subtotal {
                    property: property.clone(),
                    bindings: row.values.clone(),
                    within: out.within,
                    holds: out.holds,
                    sum: value.clone(),
                    missing: missing.clone(),
                    rule: row.rule.clone(),
                };
                gaps.subtotals
                    .entry(key)
                    .and_modify(|r| *r = r.or(&out.reasons))
                    .or_insert(out.reasons);
            }
            gaps.insert(Gap::Incomplete { sum, missing });
            return None;
        }
        sum.map(|sum| {
            out.record(Calculation::Sum(amounts, sum.clone()));
            out.with(result, sum)
        })
    }

    fn check_targets(
        &self,
        property: &str,
        members: BTreeMap<Id, Reasons>,
        out: &mut Row,
        gaps: &mut Diagnostics,
        causes: &mut SumCauses,
    ) -> bool {
        let mut targets: Vec<(Id, Id, Reasons)> = Vec::new();
        let mut complete = true;
        // A link cannot decide which of another entry's links to examine.
        // Check the combined context only after all choices are resolved.
        let scope = out.within.clone();
        for (entry, membership) in members {
            let Some((target, link)) = self.reference(&entry, property, &scope, gaps) else {
                gaps.insert(Gap::UnresolvedReference(entry));
                complete = false;
                continue;
            };
            out.within.extend(link.within);
            out.reasons = self.also(&out.reasons, &link.reasons);
            let why = membership.and(&link.reasons);
            for (other, prior, evidence) in &targets {
                let (same, relation) =
                    self.relation(&Value::Thing(prior.clone()), &Value::Thing(target.clone()));
                match same {
                    Holds::Yes => {
                        let mut grounds = evidence.and(&why);
                        if let Some(alias) = relation {
                            grounds = grounds.and(&alias);
                        }
                        causes.insert(
                            SumCause::RepeatedTarget {
                                first: other.clone(),
                                second: entry.clone(),
                                target: prior.clone(),
                            },
                            grounds,
                        );
                    }
                    Holds::No => {
                        if let Some(distinct) = relation {
                            out.reasons = self.also(&out.reasons, &distinct);
                        }
                    }
                    Holds::Possibly => {
                        gaps.insert(Gap::PossiblySame(
                            prior.min(&target).clone(),
                            prior.max(&target).clone(),
                        ));
                        complete = false;
                    }
                }
            }
            targets.push((entry, target, why));
        }
        complete && causes.is_empty()
    }

    /// One target may be known by several names. Different targets require
    /// separate readings before this entry can enter a sum.
    fn reference(
        &self,
        entry: &Id,
        property: &str,
        within: &BTreeSet<Id>,
        gaps: &mut Diagnostics,
    ) -> Option<(Id, Row)> {
        let lookup = Condition::Stated {
            subject: Term::Fixed(Value::Thing(entry.clone())),
            property: property.into(),
            value: Expression::Term(Term::Variable("target".into())),
            denied: false,
            within: None,
        };
        let start = Row {
            within: within.clone(),
            ..Row::showing(&[])
        };
        let mut matches = self.solve_with(&[lookup], start, gaps);
        keep_general_proofs(self.state, &mut matches);
        let mut rows = matches.into_iter();
        let mut first = rows.next()?;
        let Value::Thing(target) = first.values.get("target")?.clone() else {
            return None;
        };
        if first.holds != Holds::Yes {
            return None;
        }
        for next in rows {
            let Value::Thing(other) = next.values.get("target")? else {
                return None;
            };
            if next.holds != Holds::Yes {
                return None;
            }
            if let Some(alias) = self.sameness(&target, other)? {
                first.reasons = first.reasons.and(&alias);
            }
            first.within.extend(next.within);
            first.reasons = first.reasons.and(&next.reasons);
        }
        Some((target, first))
    }

    /// Adds what a count or sum also rests on. One way to each part is enough,
    /// because listing every combination of ways would explain nothing.
    fn also(&self, reasons: &Reasons, more: &Reasons) -> Reasons {
        if self.exact {
            let known = reasons.first();
            let (least, witness) = more
                .paths()
                .min_by_key(|(way, _)| way.difference(known).count())
                .expect("a reason has a way");
            let mut chosen = Reasons::one(least.clone());
            chosen.witnesses = Arc::new(vec![witness.clone()]);
            reasons.and(&chosen)
        } else {
            reasons.clone().beside(more)
        }
    }
}

impl Row {
    pub(crate) fn record_application(&mut self, conclusion: Option<Conclusion>) {
        let application = Arc::new(Application {
            conclusion,
            bindings: self.values.clone(),
            within: self.within.clone(),
            holds: self.holds,
        });
        for w in Arc::make_mut(&mut self.reasons.witnesses) {
            include(&mut w.applications, std::slice::from_ref(&application));
        }
    }

    fn record(&mut self, calculation: Calculation) {
        let step = Arc::new(Step {
            rule: self.rule.clone(),
            calculation,
        });
        for w in Arc::make_mut(&mut self.reasons.witnesses) {
            include(&mut w.calculations, std::slice::from_ref(&step));
        }
    }

    pub fn showing(variables: &[String]) -> Self {
        Self {
            values: BTreeMap::new(),
            within: BTreeSet::new(),
            holds: Holds::Yes,
            reasons: Reasons::one(Support::new()),
            rule: None,
            shown: Arc::new(variables.iter().cloned().collect()),
        }
    }

    /// The same, but certain. What is counted, added or missing is weighed on its own,
    /// however certain the reason is to ask for it.
    fn apart(&self) -> Self {
        Self {
            holds: Holds::Yes,
            ..self.clone()
        }
    }

    fn with(&self, name: &str, value: Value) -> Self {
        let mut row = self.clone();
        row.values.insert(name.into(), value);
        row
    }
}

/// What a reach evaluation knows of a value: everything but its number or date.
fn coarse(value: Value) -> Value {
    match value {
        Value::Quantity { unit, .. } => any_amount(unit),
        Value::Days { .. } | Value::Dates { .. } => Value::Unknown,
        other => other,
    }
}

fn any_amount(unit: Option<Id>) -> Value {
    Value::Quantity {
        number: Extent::unlimited(),
        unit,
    }
}

/// A claim repeated in a narrower context adds no constraint to a sum.
/// Keep incomparable scopes and different values visible to the caller.
fn keep_general_proofs(state: &State, rows: &mut Vec<Row>) {
    if rows.len() < 2 {
        return;
    }
    // The exact solver groups equal bindings together. Only compare
    // proofs in the current group, even for a long list of entries.
    let covers = |a: &Row, b: &Row| a.holds >= b.holds && state.applies(&a.within, &b.within);
    let mut kept = Vec::new();
    let mut group: Vec<Row> = Vec::new();
    for row in rows.drain(..) {
        if group.first().is_some_and(|r| r.values != row.values) {
            kept.append(&mut group);
        }
        if !group.iter().any(|r| covers(r, &row)) {
            group.retain(|r| !covers(&row, r));
            group.push(row);
        }
    }
    kept.append(&mut group);
    *rows = kept;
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

/// What can be asked about a reported statement, as properties of its id.
pub(crate) fn report(statement: &Statement) -> [(&'static str, Value); 4] {
    let denial = if statement.denied { "yes" } else { "no" };
    let [subject, property, value, denied] = REPORTS;
    [
        (subject, Value::Thing(statement.subject.clone())),
        (property, Value::Text(statement.property.clone())),
        (value, statement.value.clone()),
        (denied, Value::Text(denial.into())),
    ]
}

pub(crate) fn opposite(condition: &Condition) -> Condition {
    let mut opposite = condition.clone();
    if let Condition::Stated { denied, .. } = &mut opposite {
        *denied = !*denied;
    }
    opposite
}

/// Collects what is stated about styles of dating.
fn styles(facts: &[Fact]) -> Styles {
    let mut found = Styles::new();
    for fact in facts {
        if let Value::Text(text) = &fact.value
            && (fact.property == CALENDAR || fact.property == YEAR_BEGINS)
            && fact.holds == Holds::Yes
            && !fact.denied
        {
            let key = (fact.subject.clone(), fact.property.clone());
            let stated = (text.clone(), fact.reasons.clone());
            found.entry(key).or_default().push(stated);
        }
    }
    found
}

/// The size of the largest group in which every two are apart. Above a limit that
/// no source is likely to reach, a group is built up in order and can be too small.
fn largest_group(count: usize, apart: impl Fn(usize, usize) -> bool) -> usize {
    fn grow(allowed: u32, size: usize, best: &mut usize, neighbours: &[u32]) {
        if size + allowed.count_ones() as usize <= *best {
            return;
        }
        if allowed == 0 {
            *best = size;
            return;
        }
        let next = allowed.trailing_zeros() as usize;
        grow(allowed & neighbours[next], size + 1, best, neighbours);
        grow(allowed & !(1 << next), size, best, neighbours);
    }
    if count > 24 {
        let mut group: Vec<usize> = Vec::new();
        for next in 0..count {
            if group.iter().all(|other| apart(*other, next)) {
                group.push(next);
            }
        }
        return group.len();
    }
    let neighbours: Vec<u32> = (0..count)
        .map(|a| {
            (0..count)
                .filter(|b| a != *b && apart(a, *b))
                .fold(0, |all, b| all | 1 << b)
        })
        .collect();
    let mut best = 0;
    grow((1 << count) - 1, 0, &mut best, &neighbours);
    best
}

fn properties<'a>(
    conditions: &'a [Condition],
    counted: bool,
    complete: &[Complete],
    found: &mut Vec<(&'a str, bool)>,
) {
    for condition in conditions {
        match condition {
            Condition::Stated {
                property, denied, ..
            } => {
                let missing = *denied && complete.iter().any(|one| one.property == property);
                found.push((property, counted || missing));
                if missing {
                    found.push((IS, true));
                }
            }
            Condition::Count { of, .. } => {
                found.push((IS, true));
                properties(of, true, complete, found);
            }
            Condition::Sum { property, of, .. } => {
                found.extend([(property.as_str(), true), (IS, true)]);
                properties(of, true, complete, found);
            }
            Condition::Compared(..) | Condition::Named(..) => {}
        }
    }
}

// Equal ranges alone do not identify two readings.
fn same_operand(left: &Expression, right: &Expression) -> bool {
    // Arithmetic is deterministic given its bindings. A range literal
    // or a new choice inside each operand introduces independent values.
    fn determined(expr: &Expression) -> bool {
        match expr {
            Expression::Term(Term::Variable(_)) => true,
            Expression::Term(Term::Fixed(
                Value::Quantity { number, .. } | Value::Days { number, .. },
            )) => number.single().is_some(),
            Expression::InUnit(value, _) => determined(value),
            Expression::Apply(
                Function::Add | Function::Subtract | Function::Multiply | Function::Divide,
                args,
            ) => args.iter().all(determined),
            _ => false,
        }
    }
    left == right && determined(left)
}

fn repeated_operand(function: Function, value: &Value) -> Option<Value> {
    let zero = Extent::point(Number::zero());
    match (value, function) {
        (Value::Quantity { number, unit }, Function::Add) => Some(Value::Quantity {
            number: number
                .multiply(&Extent::point(Number::from_integer(2)))
                .ok()?,
            unit: unit.clone(),
        }),
        (Value::Quantity { unit, .. }, Function::Subtract) => Some(Value::Quantity {
            number: zero,
            unit: unit.clone(),
        }),
        (Value::Days { .. }, Function::Subtract) => Some(Value::Quantity {
            number: zero,
            unit: Some(Id::from(DAY)),
        }),
        (Value::Quantity { number, unit: None }, Function::Multiply) => Some(Value::Quantity {
            number: number.square().ok()?,
            unit: None,
        }),
        (Value::Quantity { number, .. }, Function::Divide) => {
            (number.compare(Comparison::Different, &zero) == Holds::Yes)
                .then(|| Value::number(Number::from_integer(1)))
        }
        _ => calculate(function, value, value),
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
            // Only days with a date in one of the supported years can be shown.
            let supported = Extent::between(
                Some(Number::from_integer(FIRST_DAY)),
                Some(Number::from_integer(LAST_DAY)),
            )?;
            let ends = [moved.low(), moved.high()].into_iter().flatten();
            ends.map(Extent::point)
                .all(|end| end.intersect(&supported).is_some())
                .then(|| Value::days(moved, *shown))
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
        (Some(day), Some(by)) if by.is_integer() => {
            let shifted = shown.shift_years(day.to_integer(), by.to_integer())?;
            Number::from_integer(shifted)
                .checked_add(&day.fract())
                .map(Some)
        }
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
