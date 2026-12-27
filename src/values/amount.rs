//! Quantities, their units and sums that keep their assumptions.

use std::collections::BTreeSet;

use num_rational::Ratio;
use num_traits::{CheckedAdd, CheckedDiv, CheckedMul};
use serde::{Deserialize, Serialize};

use super::identity::{self, Identity};
use super::{Gap, Options, Value, options};
use crate::kernel::{ContextId, Finding, Subject, Support, View, group};

/// States the [`Rate`] between a unit and another one.
pub const RATE: &str = "rate";

/// More combinations of readings than this are refused instead of computed.
pub const MAX_COMBINATIONS: usize = 10_000;

/// An exact quantity. The unit is part of the value, and an amount whose unit
/// has not been established says so and takes part in no sum. A unit that is only
/// inferred is better stated on its own under [`unit_of`], because the quantity
/// then survives when the inference falls.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Amount {
    pub quantity: Ratio<i64>,
    pub unit: Option<ContextId>,
}

/// `count` of the unit the statement is about make one `base`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rate {
    pub count: Ratio<i64>,
    pub base: ContextId,
}

/// The property under which the unit of an amount is stated separately.
pub fn unit_of(property: &str) -> String {
    format!("{property}: unit")
}

impl Amount {
    pub fn new(quantity: Ratio<i64>, unit: &str) -> Self {
        Self {
            quantity,
            unit: Some(unit.into()),
        }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        reduced(&self.quantity)
    }
}

impl Rate {
    pub(super) fn validate(&self) -> Result<(), String> {
        reduced(&self.count)?;
        if *self.count.numer() <= 0 {
            return Err("a rate must be positive".into());
        }
        Ok(())
    }
}

/// Files can hold any pair of numbers. Only reduced fractions compare reliably.
fn reduced(ratio: &Ratio<i64>) -> Result<(), String> {
    let (numerator, denominator) = (*ratio.numer(), *ratio.denom());
    // Negating the smallest i64 would overflow inside the fraction arithmetic.
    let reduced = denominator > 0
        && numerator != i64::MIN
        && Ratio::new(numerator, denominator).denom() == ratio.denom();
    if reduced {
        Ok(())
    } else {
        Err(format!(
            "{numerator}/{denominator} is not a reduced fraction"
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Total {
    pub quantity: Ratio<i64>,
    pub unit: ContextId,
    pub included: BTreeSet<Subject>,
    /// Subjects without a usable amount. The total is incomplete if there are any.
    pub missing: Vec<(Subject, Gap)>,
}

/// Why there is no answer. This differs from an incomplete or empty answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NothingToAdd,
    /// Some reading says that the two are one and the same. If another denies it,
    /// choosing a perspective decides the question.
    SameThingTwice {
        first: Subject,
        second: Subject,
        identity: Identity,
    },
    /// No combination of the readings can hold together.
    CannotHoldTogether,
    TooManyCombinations,
    /// The exact result does not fit the number range.
    Overflow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub left: Result<Ratio<i64>, Gap>,
    pub right: Result<Ratio<i64>, Gap>,
}

/// The amount of a subject in the requested unit, once per reading.
pub fn converted(
    view: &View<'_, Value>,
    subject: &Subject,
    property: &str,
    target: &ContextId,
) -> Result<Options<Ratio<i64>>, Refusal> {
    let mut overflow = false;
    let found = options(view, subject, property, |value, within, support| {
        let Value::Amount(amount) = value else {
            return vec![(Err(Gap::OtherKind), support.clone())];
        };
        let units = match &amount.unit {
            Some(unit) => vec![(unit, support.clone())],
            None => stated_units(view, subject, property, within, support),
        };
        if units.is_empty() {
            return vec![(Err(Gap::NoUnit), support.clone())];
        }
        let mut found = Vec::new();
        for (unit, support) in units {
            let mut search = Conversion {
                view,
                within,
                target,
                found: Vec::new(),
            };
            let done = search.follow(amount.quantity, unit, support.clone(), &mut vec![unit]);
            overflow |= done.is_none();
            if search.found.is_empty() {
                found.push((Err(Gap::NoRate(unit.clone())), support));
            }
            found.extend(
                search
                    .found
                    .into_iter()
                    .map(|(sum, support)| (Ok(sum), support)),
            );
        }
        found
    });
    if overflow {
        Err(Refusal::Overflow)
    } else {
        Ok(found)
    }
}

fn stated_units<'a>(
    view: &View<'a, Value>,
    subject: &Subject,
    property: &str,
    within: &BTreeSet<ContextId>,
    support: &Support,
) -> Vec<(&'a ContextId, Support)> {
    view.statements(subject, &unit_of(property))
        .into_iter()
        .filter(|(statement, _)| {
            !statement.denied && view.state().applies(&statement.within, within)
        })
        .filter_map(|(statement, reason)| match &statement.value {
            Value::Unit(unit) => Some((unit, view.join(support, &reason)?)),
            _ => None,
        })
        .collect()
}

struct Conversion<'v, 's> {
    view: &'v View<'s, Value>,
    /// Contexts of the amount. A rate limited to other contexts does not apply.
    within: &'v BTreeSet<ContextId>,
    target: &'v ContextId,
    found: Vec<(Ratio<i64>, Support)>,
}

impl<'s> Conversion<'_, 's> {
    /// Follows every chain of rates to the target without visiting a unit twice.
    /// Returns `None` on overflow.
    fn follow(
        &mut self,
        quantity: Ratio<i64>,
        unit: &ContextId,
        support: Support,
        path: &mut Vec<&ContextId>,
    ) -> Option<()> {
        if unit == self.target {
            self.found.push((quantity, support));
            return Some(());
        }
        for (from, rate, reason) in self.rates() {
            let (next, converted) = if from == unit && !path.contains(&&rate.base) {
                (&rate.base, quantity.checked_div(&rate.count)?)
            } else if rate.base == *unit && !path.contains(&from) {
                (from, quantity.checked_mul(&rate.count)?)
            } else {
                continue;
            };
            if let Some(joined) = self.view.join(&support, &reason) {
                let mut path: Vec<&ContextId> = path.clone();
                path.push(next);
                self.follow(converted, next, joined, &mut path)?;
            }
        }
        Some(())
    }

    fn rates(&self) -> Vec<(&'s ContextId, &'s Rate, Support)> {
        let state = self.view.state();
        state
            .interpretations()
            .filter(|interpretation| self.view.unusable(&interpretation.id).is_none())
            .filter_map(|interpretation| {
                let statement = state.statement(&interpretation.statement)?;
                match (&statement.subject, &statement.value) {
                    (Subject::Context(unit), Value::Rate(rate))
                        if statement.property == RATE
                            && !statement.denied
                            && state.applies(&statement.within, self.within) =>
                    {
                        Some((unit, rate, state.closure(&interpretation.id)))
                    }
                    _ => None,
                }
            })
            .collect()
    }
}

/// Adds the amounts of the subjects in one unit.
///
/// Every finding uses one reading per subject. Subjects without a usable amount
/// are listed as missing and never counted as zero.
pub fn total(
    view: &View<'_, Value>,
    subjects: &[Subject],
    property: &str,
    target: &ContextId,
) -> Result<Vec<Finding<Total>>, Refusal> {
    if subjects.is_empty() {
        return Err(Refusal::NothingToAdd);
    }
    for (at, first) in subjects.iter().enumerate() {
        for second in &subjects[at + 1..] {
            let identity = identity::same(view, first, second);
            if !identity.affirmed.is_empty() {
                let (first, second) = (first.clone(), second.clone());
                return Err(Refusal::SameThingTwice {
                    first,
                    second,
                    identity,
                });
            }
        }
    }
    let empty = Total {
        quantity: Ratio::from_integer(0),
        unit: target.clone(),
        included: BTreeSet::new(),
        missing: Vec::new(),
    };
    let mut sums = vec![(empty, Support::new())];
    for subject in subjects {
        let choices = converted(view, subject, property, target)?;
        if sums.len().saturating_mul(choices.len()) > MAX_COMBINATIONS {
            return Err(Refusal::TooManyCombinations);
        }
        let mut next = Vec::new();
        for (sum, support) in &sums {
            for (amount, reason) in &choices {
                let Some(joined) = view.join(support, reason) else {
                    continue;
                };
                let mut sum = sum.clone();
                match amount {
                    Ok(quantity) => {
                        sum.quantity = sum
                            .quantity
                            .checked_add(quantity)
                            .ok_or(Refusal::Overflow)?;
                        sum.included.insert(subject.clone());
                    }
                    Err(gap) => sum.missing.push((subject.clone(), gap.clone())),
                }
                next.push((sum, joined));
            }
        }
        sums = next;
    }
    if sums.is_empty() {
        return Err(Refusal::CannotHoldTogether);
    }
    Ok(group(sums))
}

/// Sets two amounts side by side in one unit, for every pair of readings that
/// can hold together.
pub fn compare(
    view: &View<'_, Value>,
    (left, left_property): (&Subject, &str),
    (right, right_property): (&Subject, &str),
    target: &ContextId,
) -> Result<Vec<Finding<Difference>>, Refusal> {
    let rights = converted(view, right, right_property, target)?;
    let mut found = Vec::new();
    for (left, support) in converted(view, left, left_property, target)? {
        for (right, reason) in &rights {
            if let Some(joined) = view.join(&support, reason) {
                let (left, right) = (left.clone(), right.clone());
                found.push((Difference { left, right }, joined));
            }
        }
    }
    if found.is_empty() {
        return Err(Refusal::CannotHoldTogether);
    }
    Ok(group(found))
}
