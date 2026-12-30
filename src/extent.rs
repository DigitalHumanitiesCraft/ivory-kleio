//! Sets of possible numbers, written as separate closed intervals.
//!
//! An extent says that the true number is one of these. Calculating with extents
//! gives every result that some choice of numbers leads to. If one extent enters
//! a calculation twice, the result can be wider than necessary, because both
//! occurrences are treated as independent. It never excludes a possible number.

use num_rational::Ratio;
use num_traits::{CheckedAdd, CheckedDiv, CheckedMul, CheckedSub, Zero};

pub type Number = Ratio<i64>;

/// A closed interval. A missing end means that it is unbounded there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Interval {
    pub low: Option<Number>,
    pub high: Option<Number>,
}

/// Whether something holds for all, some or none of the possible numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holds {
    No,
    Possibly,
    Yes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Comparison {
    Less,
    AtMost,
    Equal,
    Different,
    AtLeast,
    Greater,
}

impl Comparison {
    /// The same comparison seen from the other side.
    pub fn turned(self) -> Self {
        match self {
            Self::Less => Self::Greater,
            Self::AtMost => Self::AtLeast,
            Self::AtLeast => Self::AtMost,
            Self::Greater => Self::Less,
            Self::Equal | Self::Different => self,
        }
    }
}

/// Sorted, without overlaps, and with at least one interval.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Extent(Vec<Interval>);

/// The result does not fit the number range, or a divisor can be zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Incalculable;

impl Interval {
    pub fn new(low: Option<Number>, high: Option<Number>) -> Self {
        Self { low, high }
    }

    pub fn is_empty(&self) -> bool {
        matches!((self.low, self.high), (Some(low), Some(high)) if low > high)
    }

    fn intersect(&self, other: &Self) -> Option<Self> {
        let low = match (self.low, other.low) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        let high = match (self.high, other.high) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        Some(Self { low, high }).filter(|found| !found.is_empty())
    }
}

impl Extent {
    pub fn point(number: Number) -> Self {
        Self(vec![Interval::new(Some(number), Some(number))])
    }

    pub fn between(low: Option<Number>, high: Option<Number>) -> Option<Self> {
        Self::of(vec![Interval::new(low, high)])
    }

    pub fn unlimited() -> Self {
        Self(vec![Interval::new(None, None)])
    }

    /// Joins touching intervals. Returns `None` if nothing is possible.
    pub fn of(mut intervals: Vec<Interval>) -> Option<Self> {
        intervals.retain(|interval| !interval.is_empty());
        intervals.sort_by_key(|interval| (interval.low.is_some(), interval.low));
        let mut joined: Vec<Interval> = Vec::new();
        for next in intervals {
            match joined.last_mut() {
                Some(last)
                    if last.high.is_none() || next.low <= last.high || next.low.is_none() =>
                {
                    if last.high.is_some() {
                        last.high = next.high.map(|high| high.max(last.high.unwrap_or(high)));
                    }
                }
                _ => joined.push(next),
            }
        }
        (!joined.is_empty()).then_some(Self(joined))
    }

    /// For whole numbers, 3 and 4 leave nothing between them.
    pub fn joined_as_whole_numbers(self) -> Self {
        let mut joined: Vec<Interval> = Vec::new();
        for next in self.0 {
            match joined.last_mut() {
                Some(last)
                    if matches!((last.high, next.low), (Some(a), Some(b))
                    if a.is_integer() && b.is_integer() && b.checked_sub(&a) == Some(Number::from_integer(1))) =>
                {
                    last.high = next.high;
                }
                _ => joined.push(next),
            }
        }
        Self(joined)
    }

    /// Checks what a file may contain. Only reduced fractions compare reliably.
    pub fn validate(&self) -> Result<(), String> {
        for number in self
            .0
            .iter()
            .flat_map(|interval| [interval.low, interval.high])
            .flatten()
        {
            let (numerator, denominator) = (*number.numer(), *number.denom());
            let reduced = denominator > 0
                && numerator != i64::MIN
                && Number::new(numerator, denominator).denom() == number.denom();
            if !reduced {
                return Err(format!(
                    "{numerator}/{denominator} is not a reduced fraction"
                ));
            }
        }
        if Self::of(self.0.clone()).as_ref() == Some(self) {
            Ok(())
        } else {
            Err("possible numbers must be given in order and without overlap".into())
        }
    }

    pub fn intervals(&self) -> &[Interval] {
        &self.0
    }

    pub fn low(&self) -> Option<Number> {
        self.0[0].low
    }

    pub fn high(&self) -> Option<Number> {
        self.0[self.0.len() - 1].high
    }

    pub fn single(&self) -> Option<Number> {
        self.low().filter(|low| self.high() == Some(*low))
    }

    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let both = self
            .0
            .iter()
            .flat_map(|a| other.0.iter().filter_map(|b| a.intersect(b)));
        Self::of(both.collect())
    }

    pub fn compare(&self, comparison: Comparison, other: &Self) -> Holds {
        let decide = |always: bool, sometimes: bool| match (always, sometimes) {
            (true, _) => Holds::Yes,
            (false, true) => Holds::Possibly,
            (false, false) => Holds::No,
        };
        // Whether every number of the first lies below every number of the second.
        let below = |a: &Self, b: &Self, equal: bool| match (a.high(), b.low()) {
            (Some(high), Some(low)) => high < low || (equal && high == low),
            _ => false,
        };
        match comparison {
            Comparison::Less => decide(below(self, other, false), !below(other, self, true)),
            Comparison::AtMost => decide(below(self, other, true), !below(other, self, false)),
            Comparison::Greater => other.compare(Comparison::Less, self),
            Comparison::AtLeast => other.compare(Comparison::AtMost, self),
            Comparison::Equal => decide(
                self.single().is_some() && self.single() == other.single(),
                self.intersect(other).is_some(),
            ),
            Comparison::Different => match self.compare(Comparison::Equal, other) {
                Holds::Yes => Holds::No,
                Holds::Possibly => Holds::Possibly,
                Holds::No => Holds::Yes,
            },
        }
    }

    pub fn add(&self, other: &Self) -> Result<Self, Incalculable> {
        self.combine(other, |a, b| {
            Ok(Interval::new(
                ends(a.low, b.low, Number::checked_add)?,
                ends(a.high, b.high, Number::checked_add)?,
            ))
        })
    }

    pub fn subtract(&self, other: &Self) -> Result<Self, Incalculable> {
        self.combine(other, |a, b| {
            Ok(Interval::new(
                ends(a.low, b.high, Number::checked_sub)?,
                ends(a.high, b.low, Number::checked_sub)?,
            ))
        })
    }

    /// Square each interval separately. Zero is the minimum if the
    /// interval crosses it, including when either end is unbounded.
    pub(crate) fn square(&self) -> Result<Self, Incalculable> {
        let square = |end: Option<Number>| {
            end.map(|x| x.checked_mul(&x).ok_or(Incalculable))
                .transpose()
        };
        let zero = Number::zero();
        let mut squares = Vec::new();
        for interval in &self.0 {
            let (low, high) = if interval.low.is_some_and(|x| x >= zero) {
                (square(interval.low)?, square(interval.high)?)
            } else if interval.high.is_some_and(|x| x <= zero) {
                (square(interval.high)?, square(interval.low)?)
            } else if let (Some(a), Some(b)) = (interval.low, interval.high) {
                (Some(zero), square(Some(a.min(-b)))?)
            } else {
                (Some(zero), None)
            };
            squares.push(Interval::new(low, high));
        }
        Self::of(squares).ok_or(Incalculable)
    }

    /// Unbounded extents can only be multiplied by a single number.
    pub fn multiply(&self, other: &Self) -> Result<Self, Incalculable> {
        self.scale(other, Number::checked_mul)
            .or_else(|_| other.scale(self, Number::checked_mul))
    }

    pub fn divide(&self, other: &Self) -> Result<Self, Incalculable> {
        let zero = Self::point(Number::zero());
        if other.compare(Comparison::Different, &zero) != Holds::Yes {
            return Err(Incalculable);
        }
        self.scale(other, Number::checked_div)
    }

    fn scale(
        &self,
        other: &Self,
        operation: impl Fn(&Number, &Number) -> Option<Number>,
    ) -> Result<Self, Incalculable> {
        self.combine(other, |a, b| {
            let (Some(from), Some(to)) = (b.low, b.high) else {
                return Err(Incalculable);
            };
            if let (Some(low), Some(high)) = (a.low, a.high) {
                let mut corners = Vec::new();
                for x in [low, high] {
                    for y in [from, to] {
                        corners.push(operation(&x, &y).ok_or(Incalculable)?);
                    }
                }
                return Ok(Interval::new(
                    corners.iter().min().copied(),
                    corners.iter().max().copied(),
                ));
            }
            if from != to {
                return Err(Incalculable);
            }
            if from.is_zero() {
                return Ok(Interval::new(Some(from), Some(from)));
            }
            let end = |x: Option<Number>| {
                x.map(|x| operation(&x, &from).ok_or(Incalculable))
                    .transpose()
            };
            let (low, high) = (end(a.low)?, end(a.high)?);
            Ok(if from > Number::zero() {
                Interval::new(low, high)
            } else {
                Interval::new(high, low)
            })
        })
    }

    fn combine(
        &self,
        other: &Self,
        operation: impl Fn(&Interval, &Interval) -> Result<Interval, Incalculable>,
    ) -> Result<Self, Incalculable> {
        let mut found = Vec::new();
        for a in &self.0 {
            for b in &other.0 {
                found.push(operation(a, b)?);
            }
        }
        Self::of(found).ok_or(Incalculable)
    }

    /// Applies a function that never changes the order of numbers.
    pub fn map(&self, change: impl Fn(Number) -> Option<Number>) -> Result<Self, Incalculable> {
        let end = |end: Option<Number>| end.map(|end| change(end).ok_or(Incalculable)).transpose();
        let mut found = Vec::new();
        for interval in &self.0 {
            found.push(Interval::new(end(interval.low)?, end(interval.high)?));
        }
        Self::of(found).ok_or(Incalculable)
    }
}

fn ends(
    a: Option<Number>,
    b: Option<Number>,
    operation: impl Fn(&Number, &Number) -> Option<Number>,
) -> Result<Option<Number>, Incalculable> {
    match (a, b) {
        (Some(a), Some(b)) => operation(&a, &b).map(Some).ok_or(Incalculable),
        _ => Ok(None),
    }
}
