//! Dates with their calendar and with the kind of indeterminacy they have.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{Gap, Options, Value, options};
use crate::kernel::{ContextId, Finding, Subject, Support, View, group};

/// States which [`Calendar`] a context follows.
pub const CALENDAR: &str = "calendar";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Calendar {
    Julian,
    Gregorian,
}

/// A day label. The year begins on 1 January. Other year beginnings have to be
/// resolved by the interpretation that reads the date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Date {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

/// All days from the first through the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Span {
    pub first: Date,
    pub last: Date,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Possible {
    /// Somewhere within the span, any day being possible.
    Within(Span),
    /// Within exactly one of the spans, and nowhere else.
    OneOf(Vec<Span>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Time {
    pub calendar: ContextId,
    pub possible: Possible,
}

impl Calendar {
    fn is_leap(self, year: i32) -> bool {
        match self {
            Self::Julian => year % 4 == 0,
            Self::Gregorian => (year % 4 == 0 && year % 100 != 0) || year % 400 == 0,
        }
    }

    fn days_in_month(self, year: i32, month: u8) -> u8 {
        match month {
            2 if self.is_leap(year) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// The Julian day number, which is the same for one day in every calendar.
    pub fn day_number(self, date: Date) -> Option<i64> {
        let valid = (1..=9999).contains(&date.year)
            && (1..=12).contains(&date.month)
            && (1..=self.days_in_month(date.year, date.month)).contains(&date.day);
        if !valid {
            return None;
        }
        // Counting years from March puts the leap day at the end of the year.
        let shift = i64::from(date.month <= 2);
        let year = i64::from(date.year) + 4800 - shift;
        let month = i64::from(date.month) + 12 * shift - 3;
        let days = i64::from(date.day) + (153 * month + 2) / 5 + 365 * year + year / 4;
        Some(match self {
            Self::Julian => days - 32083,
            Self::Gregorian => days - year / 100 + year / 400 - 32045,
        })
    }
}

impl Date {
    pub fn new(year: i32, month: u8, day: u8) -> Self {
        Self { year, month, day }
    }
}

impl Span {
    pub fn day(year: i32, month: u8, day: u8) -> Self {
        Self {
            first: Date::new(year, month, day),
            last: Date::new(year, month, day),
        }
    }

    pub fn years(first: i32, last: i32) -> Self {
        Self {
            first: Date::new(first, 1, 1),
            last: Date::new(last, 12, 31),
        }
    }

    fn days(&self, calendar: Calendar) -> Option<(i64, i64)> {
        Some((
            calendar.day_number(self.first)?,
            calendar.day_number(self.last)?,
        ))
    }
}

impl Time {
    fn spans(&self) -> &[Span] {
        match &self.possible {
            Possible::Within(span) => std::slice::from_ref(span),
            Possible::OneOf(spans) => spans,
        }
    }

    /// Accepts dates that exist in at least one calendar. Whether a date exists
    /// in its own calendar is known only once that calendar is established.
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.spans().is_empty() {
            return Err("no possible date is given".into());
        }
        for (at, span) in self.spans().iter().enumerate() {
            // Every Gregorian date also exists in the Julian calendar.
            let Some((first, last)) = span.days(Calendar::Julian) else {
                return Err(format!(
                    "{span:?} contains a date outside the years 1 to 9999 or one that exists in neither calendar"
                ));
            };
            if first > last {
                return Err(format!("{span:?} ends before it begins"));
            }
            let overlaps = self.spans()[..at]
                .iter()
                .filter_map(|other| other.days(Calendar::Julian))
                .any(|(start, end)| first <= end && start <= last);
            if overlaps {
                return Err(format!("{span:?} overlaps another alternative"));
            }
        }
        Ok(())
    }
}

/// Whether an event falls into a period, given what is recorded about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Possibility {
    /// Every recorded possibility lies in the period.
    Certain,
    /// Some do and some do not.
    Possible,
    /// None does.
    Excluded,
    Unknown(Gap),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Order {
    Before,
    After,
    SameDay,
    /// The recorded possibilities allow more than one order.
    Undecided,
    /// The readings of the two events exclude each other.
    Incompatible,
    Unknown(Gap),
}

type Days = Vec<(i64, i64)>;

fn days(view: &View<'_, Value>, subject: &Subject, property: &str) -> Options<Days> {
    options(view, subject, property, |value, within, support| {
        let Value::Time(time) = value else {
            return vec![(Err(Gap::OtherKind), support.clone())];
        };
        let calendars = calendars(view, &time.calendar, within, support);
        if calendars.is_empty() {
            return vec![(Err(Gap::NoCalendar(time.calendar.clone())), support.clone())];
        }
        calendars
            .into_iter()
            .map(|(calendar, support)| {
                let spans: Option<Days> = time
                    .spans()
                    .iter()
                    .map(|span| span.days(calendar))
                    .collect();
                (spans.ok_or(Gap::NoSuchDate), support)
            })
            .collect()
    })
}

fn calendars(
    view: &View<'_, Value>,
    context: &ContextId,
    within: &BTreeSet<ContextId>,
    support: &Support,
) -> Vec<(Calendar, Support)> {
    view.statements(&Subject::Context(context.clone()), CALENDAR)
        .into_iter()
        .filter(|(statement, _)| {
            !statement.denied && view.state().applies(&statement.within, within)
        })
        .filter_map(|(statement, reason)| match &statement.value {
            Value::Calendar(calendar) => Some((*calendar, view.join(support, &reason)?)),
            _ => None,
        })
        .collect()
}

/// Asks whether the event can have happened in the period. The period is given
/// in a calendar of its own, which need not be that of the source.
///
/// Returns `None` if the period itself is not a valid span of days.
pub fn falls_in(
    view: &View<'_, Value>,
    event: &Subject,
    property: &str,
    period: &Span,
    calendar: Calendar,
) -> Option<Vec<Finding<Possibility>>> {
    let (start, end) = period.days(calendar).filter(|(start, end)| start <= end)?;
    Some(group(days(view, event, property).into_iter().map(
        |(days, support)| {
            let answer = match days {
                Err(gap) => Possibility::Unknown(gap),
                Ok(spans) => {
                    let inside = spans
                        .iter()
                        .all(|(first, last)| start <= *first && *last <= end);
                    let touches = spans
                        .iter()
                        .any(|(first, last)| *first <= end && start <= *last);
                    match (inside, touches) {
                        (true, _) => Possibility::Certain,
                        (false, true) => Possibility::Possible,
                        (false, false) => Possibility::Excluded,
                    }
                }
            };
            (answer, support)
        },
    )))
}

/// Asks which of two events came first, also across calendars.
pub fn order(
    view: &View<'_, Value>,
    (first, first_property): (&Subject, &str),
    (second, second_property): (&Subject, &str),
) -> Vec<Finding<Order>> {
    let right = days(view, second, second_property);
    let mut found = Vec::new();
    for (left, support) in days(view, first, first_property) {
        for (right, other) in &right {
            if let Some(joined) = view.join(&support, other) {
                found.push((compare(&left, right), joined));
            }
        }
    }
    if found.is_empty() {
        found.push((Order::Incompatible, Support::new()));
    }
    group(found)
}

fn compare(left: &Result<Days, Gap>, right: &Result<Days, Gap>) -> Order {
    let (left, right) = match (left, right) {
        (Err(gap), _) | (_, Err(gap)) => return Order::Unknown(gap.clone()),
        (Ok(left), Ok(right)) => (bounds(left), bounds(right)),
    };
    if left.1 < right.0 {
        Order::Before
    } else if right.1 < left.0 {
        Order::After
    } else if left == right && left.0 == left.1 {
        Order::SameDay
    } else {
        Order::Undecided
    }
}

fn bounds(days: &Days) -> (i64, i64) {
    let first = days
        .iter()
        .map(|span| span.0)
        .min()
        .expect("a time has a span");
    let last = days
        .iter()
        .map(|span| span.1)
        .max()
        .expect("a time has a span");
    (first, last)
}
