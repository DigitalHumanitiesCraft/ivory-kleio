//! Calendars and sets of possible numbers.

use std::collections::BTreeSet;

use ivory_kleio::calendar::{Calendar, Date, NewYear};
use ivory_kleio::extent::{Comparison, Extent, Holds, Interval, Number};
use ivory_kleio::text::{parse_claim, parse_question};

/// Counts day by day from a known pair in both directions: 5 October 1582 in the
/// Julian calendar is 15 October 1582 in the Gregorian one, day number 2299161.
#[test]
fn day_numbers_follow_a_day_by_day_count() {
    for (calendar, start) in [
        (Calendar::Julian, Date::new(1582, 10, 5)),
        (Calendar::Gregorian, Date::new(1582, 10, 15)),
    ] {
        let days = |year: i32, month: u8| {
            let century = year % 100 == 0 && year % 400 != 0;
            let leap = year % 4 == 0 && !(century && calendar == Calendar::Gregorian);
            [
                31,
                if leap { 29 } else { 28 },
                31,
                30,
                31,
                30,
                31,
                31,
                30,
                31,
                30,
                31,
            ][usize::from(month) - 1]
        };
        let agree = |date: Date, number: i64| {
            assert_eq!(
                calendar.day_number(date, NewYear::JANUARY),
                Some(number),
                "{calendar:?} {date:?}"
            );
            assert_eq!(calendar.date(number), date, "{calendar:?} {number}");
        };
        let (mut date, mut number) = (start, 2_299_161);
        while date.year < 2101 {
            agree(date, number);
            date.day += 1;
            if date.day > days(date.year, date.month) {
                (date.day, date.month) = (1, date.month + 1);
            }
            if date.month > 12 {
                (date.month, date.year) = (1, date.year + 1);
            }
            number += 1;
        }
        let (mut date, mut number) = (start, 2_299_161);
        while date.year > 0 {
            agree(date, number);
            if date.day > 1 {
                date.day -= 1;
            } else {
                (date.month, date.year) = if date.month > 1 {
                    (date.month - 1, date.year)
                } else {
                    (12, date.year - 1)
                };
                if date.year > 0 {
                    date.day = days(date.year, date.month);
                }
            }
            number -= 1;
        }
    }
}

/// Whatever day begins the year, each year follows the one before without a gap,
/// and contains the 1 January or the days after it that give it its name.
#[test]
fn years_of_every_style_follow_each_other() {
    let day = |new_year: &str, year, month, day| {
        let style = NewYear::parse(new_year).unwrap();
        Calendar::Julian
            .day_number(Date::new(year, month, day), style)
            .unwrap()
    };
    for (new_year, first, last) in [
        ("01-01", (1, 1), (12, 31)),
        ("03-01", (3, 1), (2, 28)),
        ("03-25", (3, 25), (3, 24)),
        ("09-01", (9, 1), (8, 31)),
        ("12-25", (12, 25), (12, 24)),
    ] {
        for year in [1345, 1346] {
            let begins = day(new_year, year, first.0, first.1);
            assert_eq!(
                day(new_year, year - 1, last.0, last.1) + 1,
                begins,
                "{new_year} {year}"
            );
        }
    }
    assert_eq!(day("12-25", 1346, 12, 25), day("01-01", 1345, 12, 25));
    assert_eq!(day("09-01", 1346, 9, 1), day("01-01", 1345, 9, 1));
    assert_eq!(day("03-25", 1346, 3, 24), day("01-01", 1347, 3, 24));
    assert_eq!(day("03-25", 1346, 3, 25), day("01-01", 1346, 3, 25));
}

#[test]
fn a_day_can_exist_in_one_calendar_only() {
    let leap_day = Date::new(1700, 2, 29);
    assert!(
        Calendar::Julian
            .day_number(leap_day, NewYear::JANUARY)
            .is_some()
    );
    assert_eq!(
        Calendar::Gregorian.day_number(leap_day, NewYear::JANUARY),
        None
    );
}

fn numbers(extent: &Extent) -> BTreeSet<i64> {
    let whole = |number: Option<Number>| number.unwrap().to_integer();
    extent
        .intervals()
        .iter()
        .flat_map(|part| whole(part.low)..=whole(part.high))
        .collect()
}

/// Checks every pair of small sets against the numbers they contain.
#[test]
fn calculating_with_sets_keeps_every_possible_number() {
    let number = |value: i64| Some(Number::from_integer(value));
    let mut sets = Vec::new();
    for low in -2..=2 {
        for high in low..=2 {
            let one = Interval::new(number(low), number(high));
            sets.push(Extent::of(vec![one]).unwrap());
            sets.push(
                Extent::of(vec![one, Interval::new(number(high + 2), number(high + 3))]).unwrap(),
            );
        }
    }
    for a in &sets {
        for b in &sets {
            let (x, y) = (numbers(a), numbers(b));
            let pairs = || x.iter().flat_map(|x| y.iter().map(move |y| (*x, *y)));
            let common: BTreeSet<i64> = x.intersection(&y).copied().collect();
            assert_eq!(
                a.intersect(b)
                    .map(|both| numbers(&both))
                    .unwrap_or_default(),
                common
            );
            type Meaning = fn(i64, i64) -> bool;
            let comparisons: [(Comparison, Meaning); 6] = [
                (Comparison::Less, |x, y| x < y),
                (Comparison::AtMost, |x, y| x <= y),
                (Comparison::Equal, |x, y| x == y),
                (Comparison::Different, |x, y| x != y),
                (Comparison::AtLeast, |x, y| x >= y),
                (Comparison::Greater, |x, y| x > y),
            ];
            for (comparison, meaning) in comparisons {
                let some = pairs().any(|(x, y)| meaning(x, y));
                let all = pairs().all(|(x, y)| meaning(x, y));
                let expected = if all {
                    Holds::Yes
                } else if some {
                    Holds::Possibly
                } else {
                    Holds::No
                };
                assert_eq!(
                    a.compare(comparison, b),
                    expected,
                    "{a:?} {comparison:?} {b:?}"
                );
            }
            let covers =
                |result: &Extent, value: Number| result.intersect(&Extent::point(value)).is_some();
            let (sum, difference, product) = (
                a.add(b).unwrap(),
                a.subtract(b).unwrap(),
                a.multiply(b).unwrap(),
            );
            assert_eq!(numbers(&sum), pairs().map(|(x, y)| x + y).collect());
            assert_eq!(numbers(&difference), pairs().map(|(x, y)| x - y).collect());
            for (x, y) in pairs() {
                assert!(covers(&product, Number::from_integer(x * y)));
            }
            let quotient = a.divide(b);
            assert_eq!(
                quotient.is_err(),
                y.contains(&0) || (y.contains(&-1) && y.contains(&1)),
                "{a:?} / {b:?}"
            );
            if let Ok(quotient) = quotient {
                assert!(pairs().all(|(x, y)| covers(&quotient, Number::new(x, y))));
            }
        }
    }
}

#[test]
fn numbers_that_do_not_fit_are_reported() {
    let huge = Extent::point(Number::from_integer(i64::MAX));
    assert!(huge.add(&huge).is_err());
    assert!(huge.multiply(&huge).is_err());
    assert!(
        huge.subtract(&Extent::point(Number::from_integer(-1)))
            .is_err()
    );
    assert!(Extent::unlimited().add(&huge).is_ok());
}

#[test]
fn wrong_notation_is_reported_and_never_guessed() {
    for text in [
        "",
        "a p",
        "a p b c",
        "a p b if",
        "not",
        "a p 3..",
        "a p \"open",
        "a p 1346-13 @x",
        "a p absent lost",
        "single",
        "?x",
        "a p b if ?x",
    ] {
        // An open range is valid, everything else is not.
        assert_eq!(parse_claim(text).is_ok(), text == "a p 3..", "{text}");
    }
    for text in [
        "",
        "find where a p b",
        "find ?x a p ?x",
        "whether",
        "find x where a p x",
        "whether a p b,",
        "whether ?n := total ?x of (?x p b)",
    ] {
        assert!(parse_question(text).is_err(), "{text}");
    }
}
