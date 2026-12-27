//! Kinds of value for historical statements and the operations on them.
//!
//! Each operation returns findings that name the interpretations they rest on,
//! or says what is missing. None of them picks one of several answers.

pub mod amount;
pub mod identity;
pub mod term;
pub mod time;
pub mod transmission;

use serde::{Deserialize, Serialize};

use crate::kernel::{ContextId, EntityId, SourceId, Subject, Support, ValueKind, View};
use amount::{Amount, Rate};
use term::{Mapping, Term};
use time::{Calendar, Time};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Value {
    Text(String),
    Entity(EntityId),
    Source(SourceId),
    Time(Time),
    /// The calendar rules that a context follows.
    Calendar(Calendar),
    Amount(Amount),
    /// The unit of an amount that is recorded without one.
    Unit(ContextId),
    /// How a unit relates to another one.
    Rate(Rate),
    Term(Term),
    /// How a term of one vocabulary can be expressed in another.
    Mapping(Mapping),
    /// There is no value to give, for a stated reason.
    Absent(Absence),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Absence {
    /// A record existed and is lost.
    Destroyed,
    /// The source never recorded it.
    NotRecorded,
    /// It is recorded but cannot be read.
    Illegible,
    /// The property does not apply to the subject.
    NotApplicable,
    /// Someone searched and found nothing.
    NotFound,
}

/// Why an operation could not use a subject. A missing unit, rate or calendar
/// means that none is stated which can hold together with the reading at hand.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
    /// The database holds no usable statement. This says nothing about the past.
    NoStatement,
    Absent(Absence),
    /// The property carries another kind of value.
    OtherKind,
    /// The unit has not been established.
    NoUnit,
    /// No applicable rate leads from this unit to the requested one.
    NoRate(ContextId),
    /// No applicable statement says which rules this calendar follows.
    NoCalendar(ContextId),
    /// The date does not exist in the calendar it is read in.
    NoSuchDate,
}

impl ValueKind for Value {
    fn validate(&self) -> Result<(), String> {
        match self {
            Self::Text(text) if text.trim().is_empty() => Err("text is blank".into()),
            Self::Entity(id) if id.as_str().trim().is_empty() => Err("entity is blank".into()),
            Self::Time(time) => time.validate(),
            Self::Amount(amount) => amount.validate(),
            Self::Rate(rate) => rate.validate(),
            Self::Term(term) => term.validate(),
            Self::Mapping(mapping) => mapping.validate(),
            _ => Ok(()),
        }
    }

    // Identity holds in both directions. Writing it in one direction only lets the
    // kernel recognise a claim and its denial.
    fn fits(&self, subject: &Subject, property: &str) -> Result<(), String> {
        if property != identity::SAME_AS {
            return Ok(());
        }
        match (subject, self) {
            (Subject::Entity(left), Self::Entity(right)) if left < right => Ok(()),
            _ => Err("same_as connects two entities, the alphabetically first as subject".into()),
        }
    }

    fn contexts(&self) -> Vec<&ContextId> {
        match self {
            Self::Time(time) => vec![&time.calendar],
            Self::Amount(amount) => amount.unit.iter().collect(),
            Self::Rate(rate) => vec![&rate.base],
            Self::Unit(unit) => vec![unit],
            Self::Term(term) => vec![&term.vocabulary],
            Self::Mapping(mapping) => vec![&mapping.to.vocabulary],
            _ => Vec::new(),
        }
    }

    fn sources(&self) -> Vec<&SourceId> {
        match self {
            Self::Source(id) => vec![id],
            _ => Vec::new(),
        }
    }
}

type Options<T> = Vec<(Result<T, Gap>, Support)>;

/// Collects what each affirmed statement offers. `read` turns one value into
/// zero or more options. A subject without any statement yields one gap.
///
/// Denials are not evaluated here. They keep contradictory statements from
/// being combined, and [`View::claims`] shows them.
fn options<T>(
    view: &View<'_, Value>,
    subject: &Subject,
    property: &str,
    mut read: impl FnMut(&Value, &std::collections::BTreeSet<ContextId>, &Support) -> Options<T>,
) -> Options<T> {
    let mut found = Vec::new();
    for (statement, support) in view.statements(subject, property) {
        if statement.denied {
            continue;
        }
        match &statement.value {
            Value::Absent(reason) => found.push((Err(Gap::Absent(*reason)), support)),
            value => found.extend(read(value, &statement.within, &support)),
        }
    }
    if found.is_empty() {
        found.push((Err(Gap::NoStatement), Support::new()));
    }
    found
}
