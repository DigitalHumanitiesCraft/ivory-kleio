//! What a statement can say about its subject.

use crate::calendar::{Calendar, Date, NewYear};
use crate::extent::{Comparison, Extent, Holds, Interval, Number};
use crate::record::Id;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Value {
    Text(String),
    /// Anything with an id: a person, a place, a source, a context, a statement.
    Thing(Id),
    /// One of several possible numbers, with the unit they are counted in.
    Quantity {
        number: Extent,
        unit: Option<Id>,
    },
    /// One of several possible days, as labels of a style of dating.
    Dates {
        possible: Vec<Span>,
        style: Id,
    },
    /// Days whose style of dating has been resolved. Arises only in answers.
    Days {
        number: Extent,
        shown: Calendar,
    },
    /// There is no value to give, for a stated reason.
    Absent(Absence),
    /// Stands for a result that is not known yet while relevance is explored.
    Unknown,
}

/// All days from the first through the last. A missing end is unbounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub first: Option<Label>,
    pub last: Option<Label>,
}

/// A date as written, as exact as the source gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Label {
    pub year: i32,
    pub month: Option<u8>,
    pub day: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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

impl Value {
    pub fn number(number: Number) -> Self {
        Self::Quantity {
            number: Extent::point(number),
            unit: None,
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Text(text) if text.trim().is_empty() => Err("text is blank".into()),
            Self::Quantity { number, .. } => number.validate(),
            Self::Dates { possible, .. } => {
                if possible.is_empty() {
                    return Err("no possible date is given".into());
                }
                for label in possible
                    .iter()
                    .flat_map(|span| [span.first, span.last])
                    .flatten()
                {
                    // The Julian calendar has every label that some calendar has.
                    let month = label.month.unwrap_or(1);
                    let fits = (1..=9998).contains(&label.year)
                        && (1..=12).contains(&month)
                        && (label.month.is_some() || label.day.is_none())
                        && (1..=Calendar::Julian.days_in_month(4, month))
                            .contains(&label.day.unwrap_or(1));
                    if !fits {
                        return Err(format!("{label:?} is no date between the years 1 and 9998"));
                    }
                }
                // Within one year the order of the months depends on when it begins.
                let backwards = possible.iter().any(
                    |span| matches!((span.first, span.last), (Some(a), Some(b)) if a.year > b.year),
                );
                if backwards {
                    return Err("a range of dates ends before it begins".into());
                }
                Ok(())
            }
            Self::Days { .. } | Self::Unknown => Err("only answers contain such a value".into()),
            _ => Ok(()),
        }
    }

    pub fn context(&self) -> Option<&Id> {
        match self {
            Self::Quantity { unit, .. } => unit.as_ref(),
            Self::Dates { style, .. } => Some(style),
            _ => None,
        }
    }

    /// Compares two values. `None` means that they cannot be compared, as with
    /// different units or a date whose style of dating is not known.
    ///
    /// Two names can belong to one thing, so different ids are possibly the same.
    /// Whoever knows about sameness has to decide that first.
    pub fn compare(&self, comparison: Comparison, other: &Self) -> Option<Holds> {
        match (self, other) {
            (Self::Unknown, _) | (_, Self::Unknown) => Some(Holds::Possibly),
            (Self::Quantity { number: a, unit: u }, Self::Quantity { number: b, unit: v }) => {
                (u == v).then(|| a.compare(comparison, b))
            }
            (Self::Days { number: a, .. }, Self::Days { number: b, .. }) => {
                Some(a.compare(comparison, b))
            }
            // Equal wording is not enough: 1346 can be two different days.
            (Self::Dates { .. }, _) | (_, Self::Dates { .. }) => None,
            _ => {
                let things = matches!((self, other), (Self::Thing(_), Self::Thing(_)));
                match (comparison, self == other) {
                    (Comparison::Equal, true) => Some(Holds::Yes),
                    (Comparison::Different, true) => Some(Holds::No),
                    (Comparison::Equal | Comparison::Different, false) if things => {
                        Some(Holds::Possibly)
                    }
                    (Comparison::Equal, false) if comparable(self, other) => Some(Holds::No),
                    (Comparison::Different, false) if comparable(self, other) => Some(Holds::Yes),
                    _ => None,
                }
            }
        }
    }

    /// Whether this is a thing or a text and therefore never a number or a date.
    pub fn is_name(&self) -> bool {
        matches!(self, Self::Thing(_) | Self::Text(_))
    }

    /// Whether both are names, both are missing, or both are neither. Otherwise they
    /// are never the same, even if one of them is an unknown number or date.
    pub fn is_like(&self, other: &Self) -> bool {
        let absent = |value: &Self| matches!(value, Self::Absent(_));
        self.is_name() == other.is_name() && absent(self) == absent(other)
    }

    /// The values that can still meet a comparison with the other.
    pub fn limited(&self, comparison: Comparison, other: &Self) -> Option<Self> {
        let limits = |other: &Extent| match comparison {
            Comparison::Less | Comparison::AtMost => Extent::between(None, other.high()),
            Comparison::Greater | Comparison::AtLeast => Extent::between(other.low(), None),
            Comparison::Equal => Some(other.clone()),
            Comparison::Different => None,
        };
        let other = match other {
            Self::Quantity { number, unit } => Self::Quantity {
                number: limits(number)?,
                unit: unit.clone(),
            },
            Self::Days { number, shown } => Self::Days {
                number: limits(number)?,
                shown: *shown,
            },
            _ => return None,
        };
        self.intersect(&other)
    }

    /// Whether every value this allows is allowed by the other.
    pub fn lies_in(&self, other: &Self) -> bool {
        self.is_range() && self.intersect(other).as_ref() == Some(self)
    }

    /// The values both allow, if these are ranges of the same kind.
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        match (self, other) {
            (Self::Quantity { number: a, unit: u }, Self::Quantity { number: b, unit: v }) => {
                let number = a.intersect(b).filter(|_| u == v)?;
                Some(Self::Quantity {
                    number,
                    unit: u.clone(),
                })
            }
            (Self::Days { number: a, shown }, Self::Days { number: b, .. }) => Some(Self::Days {
                number: a.intersect(b)?,
                shown: *shown,
            }),
            _ => (self == other).then(|| self.clone()),
        }
    }

    pub fn days(number: Extent, shown: Calendar) -> Self {
        Self::Days {
            number: number.joined_as_whole_numbers(),
            shown,
        }
    }

    pub fn is_range(&self) -> bool {
        matches!(self, Self::Quantity { .. } | Self::Days { .. })
    }
}

/// Texts differ if they are written differently. Other values of unlike kinds
/// say nothing about each other.
fn comparable(a: &Value, b: &Value) -> bool {
    matches!((a, b), (Value::Text(_), Value::Text(_)))
}

impl Span {
    /// The days this span covers in a style of dating, or `None` if it names a
    /// day that does not exist there. A month in which the year begins lies in two
    /// parts, at the start and at the end of the year.
    pub fn intervals(&self, calendar: Calendar, new_year: NewYear) -> Option<Vec<Interval>> {
        let split = self.first.filter(|label| {
            self.last == Some(*label)
                && label.day.is_none()
                && label.month == Some(new_year.month)
                && new_year.day > 1
        });
        let Some(Label { year, .. }) = split else {
            return Some(vec![self.interval(calendar, new_year)?]);
        };
        let month = new_year.month;
        let begins = calendar.day_number(Date::new(year, month, new_year.day), new_year)?;
        let last = calendar.days_in_month(calendar.date(begins).year, month);
        let ends = calendar.day_number(Date::new(year, month, new_year.day - 1), new_year)?;
        let days = |from: i64, to: i64| {
            let [from, to] = [from, to].map(Number::from_integer);
            Interval::new(Some(from), Some(to))
        };
        Some(vec![
            days(begins, begins + i64::from(last - new_year.day)),
            days(ends - i64::from(new_year.day) + 2, ends),
        ])
    }

    fn interval(&self, calendar: Calendar, new_year: NewYear) -> Option<Interval> {
        let end = |label: Option<Label>, last: bool| match label {
            None => Some(None),
            Some(label) => {
                let (from, to) = label.days(calendar, new_year)?;
                Some(Some(Number::from_integer(if last { to } else { from })))
            }
        };
        Some(Interval::new(
            end(self.first, false)?,
            end(self.last, true)?,
        ))
    }
}

impl Label {
    /// The first and the last day the label can mean. A month in which the year
    /// begins belongs to the start and the end of a year, and both are covered.
    fn days(self, calendar: Calendar, new_year: NewYear) -> Option<(i64, i64)> {
        let day = |year, month, day| calendar.day_number(Date::new(year, month, day), new_year);
        match (self.month, self.day) {
            (Some(month), Some(date)) => day(self.year, month, date).map(|only| (only, only)),
            (Some(month), None) if month == new_year.month && new_year.day > 1 => Some((
                day(self.year, month, new_year.day)?,
                day(self.year, month, new_year.day - 1)?,
            )),
            (Some(month), None) => {
                let first = day(self.year, month, 1)?;
                let shown = calendar.date(first);
                Some((
                    first,
                    first + i64::from(calendar.days_in_month(shown.year, month)) - 1,
                ))
            }
            (None, _) => Some((
                day(self.year, new_year.month, new_year.day)?,
                day(self.year + 1, new_year.month, new_year.day)? - 1,
            )),
        }
    }
}
