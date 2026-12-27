//! Operations on values beyond the acceptance cases: calendars against an
//! independent count, conversion chains, limits and malformed input.

use ivory_kleio::cases::{self, MACHINE, Reading, context, exclusive, source, wording};
use ivory_kleio::kernel::*;
use ivory_kleio::values::amount::{Amount, RATE, Rate, Refusal, compare, total};
use ivory_kleio::values::identity::{SAME_AS, same};
use ivory_kleio::values::time::{
    CALENDAR, Calendar, Date, Order, Possible, Span, Time, falls_in, order,
};
use ivory_kleio::values::transmission::attestation;
use ivory_kleio::values::{Gap, Value};
use num_rational::Ratio;

fn store(records: impl IntoIterator<Item = Record<Value>>) -> Store<Value> {
    let mut store = Store::in_memory();
    let mut all = vec![
        cases::agent(MACHINE, AgentKind::Machine, "Test"),
        source("s", "Source", Origin::Synthetic),
        wording("t", "s", "1", "text"),
    ];
    for unit in ["penny", "shilling", "pound", "dollar"] {
        all.push(context(unit, unit, None));
    }
    all.extend(records);
    store.commit("test", all).unwrap();
    store
}

fn rate(id: &str, unit: &str, count: i64, base: &str) -> [Record<Value>; 2] {
    let rate = Rate {
        count: Ratio::from_integer(count),
        base: base.into(),
    };
    Reading::new(id, Subject::context(unit), RATE, Value::Rate(rate))
        .from(&["t"])
        .because("test")
}

fn amount(id: &str, subject: &str, quantity: i64, unit: &str) -> [Record<Value>; 2] {
    let amount = Amount::new(Ratio::from_integer(quantity), unit);
    Reading::new(
        id,
        Subject::entity(subject),
        "amount",
        Value::Amount(amount),
    )
    .from(&["t"])
    .because("test")
}

#[test]
fn day_numbers_follow_a_day_by_day_count() {
    // Counting starts at a known pair: 5 October 1582 in the Julian calendar is
    // 15 October 1582 in the Gregorian one, day number 2299161.
    for (calendar, start) in [
        (Calendar::Julian, Date::new(1582, 10, 5)),
        (Calendar::Gregorian, Date::new(1582, 10, 15)),
    ] {
        let (mut date, mut number) = (start, 2_299_161);
        while date.year < 2101 {
            assert_eq!(
                calendar.day_number(date),
                Some(number),
                "{calendar:?} {date:?}"
            );
            let century = date.year % 100 == 0 && date.year % 400 != 0;
            let leap = date.year % 4 == 0 && !(century && calendar == Calendar::Gregorian);
            let february = if leap { 29 } else { 28 };
            let days = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
            date.day += 1;
            if date.day > days[usize::from(date.month) - 1] {
                (date.day, date.month) = (1, date.month + 1);
            }
            if date.month > 12 {
                (date.month, date.year) = (1, date.year + 1);
            }
            number += 1;
        }
    }
}

#[test]
fn a_day_can_exist_in_one_calendar_only() {
    let leap_day = Date::new(1700, 2, 29);
    assert!(Calendar::Julian.day_number(leap_day).is_some());
    assert_eq!(Calendar::Gregorian.day_number(leap_day), None);
}

#[test]
fn a_question_about_an_impossible_period_has_no_answer() {
    let store = store([]);
    let view = View::new(store.state(), &Perspective::Open);
    let ask = |period| {
        falls_in(
            &view,
            &Subject::entity("x"),
            "date",
            &period,
            Calendar::Gregorian,
        )
    };
    assert!(ask(Span::day(1700, 2, 29)).is_none());
    assert!(ask(Span::years(1701, 1700)).is_none());
}

#[test]
fn rates_are_followed_in_both_directions_and_through_other_units() {
    let store = store(
        [
            rate("r1", "penny", 12, "shilling"),
            rate("r2", "shilling", 20, "pound"),
            amount("a", "coins", 480, "penny"),
            amount("b", "note", 2, "pound"),
        ]
        .into_iter()
        .flatten(),
    );
    let view = View::new(store.state(), &Perspective::Open);
    let ask = |subject: &str, unit: &str| {
        let found = total(&view, &[Subject::entity(subject)], "amount", &unit.into()).unwrap();
        assert_eq!(found.len(), 1);
        found[0].clone()
    };
    assert_eq!(ask("coins", "pound").value.quantity, Ratio::from_integer(2));
    assert_eq!(
        ask("note", "penny").value.quantity,
        Ratio::from_integer(480)
    );
    let support: Support = ["a", "r1", "r2"].map(Into::into).into();
    assert_eq!(ask("coins", "pound").supports, [support]);
    let missing = &ask("note", "dollar").value.missing;
    assert_eq!(missing[0].1, Gap::NoRate("pound".into()));
}

#[test]
fn a_sum_never_mixes_exclusive_rates() {
    let store = store(
        [
            rate("low", "shilling", 5, "dollar"),
            rate("high", "shilling", 10, "dollar"),
            amount("a", "first", 50, "shilling"),
            amount("b", "second", 100, "shilling"),
        ]
        .into_iter()
        .flatten()
        .chain([exclusive(
            "one-rate",
            &["low", "high"],
            "One rate was in use.",
        )]),
    );
    let view = View::new(store.state(), &Perspective::Open);
    let subjects = [Subject::entity("first"), Subject::entity("second")];
    let sums: Vec<_> = total(&view, &subjects, "amount", &"dollar".into())
        .unwrap()
        .into_iter()
        .map(|finding| finding.value.quantity.to_integer())
        .collect();
    // 50/5 + 100/5 and 50/10 + 100/10, but not 50/5 + 100/10.
    assert_eq!(sums, [30, 15]);
}

#[test]
fn a_sum_refuses_what_it_cannot_compute() {
    let mut records: Vec<_> = [
        amount("a", "big", i64::MAX, "penny"),
        amount("b", "one", 1, "penny"),
    ]
    .into_iter()
    .flatten()
    .collect();
    for subject in 0..14 {
        for reading in 0..2 {
            let id = format!("m{subject}-{reading}");
            records.extend(amount(&id, &format!("m{subject}"), reading + 1, "penny"));
        }
    }
    let store = store(records);
    let view = View::new(store.state(), &Perspective::Open);
    let ask = |subjects: &[Subject]| total(&view, subjects, "amount", &"penny".into()).unwrap_err();
    assert_eq!(ask(&[]), Refusal::NothingToAdd);
    assert_eq!(
        ask(&[Subject::entity("big"), Subject::entity("one")]),
        Refusal::Overflow
    );
    let many: Vec<_> = (0..14)
        .map(|at| Subject::entity(&format!("m{at}")))
        .collect();
    assert_eq!(ask(&many), Refusal::TooManyCombinations);
    let twice = [Subject::entity("one"), Subject::entity("one")];
    assert!(matches!(ask(&twice), Refusal::SameThingTwice { .. }));
}

#[test]
fn identity_is_followed_through_other_names() {
    let link = |id: &str, left: &str, right: &str| {
        Reading::new(
            id,
            Subject::entity(left),
            SAME_AS,
            Value::Entity(right.into()),
        )
        .from(&["t"])
        .because("test")
    };
    let store = store(
        [link("ab", "a", "b"), link("bc", "b", "c")]
            .into_iter()
            .flatten(),
    );
    let view = View::new(store.state(), &Perspective::Open);
    let found = same(&view, &Subject::entity("a"), &Subject::entity("c"));
    assert_eq!(found.affirmed, [Support::from(["ab".into(), "bc".into()])]);
    assert!(
        same(&view, &Subject::entity("a"), &Subject::entity("d"))
            .affirmed
            .is_empty()
    );
}

#[test]
fn malformed_values_are_rejected_also_when_read_from_a_file() {
    let time = |possible| {
        Value::Time(Time {
            calendar: "c".into(),
            possible,
        })
    };
    let ratio = |numerator, denominator| {
        let quantity = Ratio::new_raw(numerator, denominator);
        Value::Amount(Amount {
            quantity,
            unit: None,
        })
    };
    for value in [
        Value::Text(" ".into()),
        time(Possible::OneOf(vec![])),
        time(Possible::Within(Span::years(1701, 1700))),
        time(Possible::Within(Span::day(1701, 2, 29))),
        time(Possible::OneOf(vec![
            Span::years(1700, 1702),
            Span::years(1702, 1703),
        ])),
        ratio(1, 0),
        ratio(2, 4),
        ratio(1, -2),
        ratio(i64::MIN, 1),
        ratio(1, i64::MIN),
        Value::Rate(Rate {
            count: Ratio::from_integer(0),
            base: "c".into(),
        }),
    ] {
        assert!(value.validate().is_err(), "{value:?}");
    }
    assert!(
        time(Possible::Within(Span::day(1700, 2, 29)))
            .validate()
            .is_ok()
    );
}

#[test]
fn a_rate_applies_only_in_the_contexts_it_was_stated_for() {
    let rate = Value::Rate(Rate {
        count: Ratio::from_integer(8),
        base: "dollar".into(),
    });
    let amount = |id: &str, place: &'static str| {
        let amount = Amount::new(Ratio::from_integer(16), "shilling");
        Reading::new(id, Subject::entity(id), "amount", Value::Amount(amount))
            .within(&[place])
            .from(&["t"])
            .because("test")
    };
    let mut records = vec![
        context("state", "State", None),
        context("county", "County", Some("state")),
        context("abroad", "Abroad", None),
    ];
    records.extend(
        Reading::new("r", Subject::context("shilling"), RATE, rate)
            .within(&["state"])
            .from(&["t"])
            .because("test"),
    );
    records.extend(amount("here", "county"));
    records.extend(amount("there", "abroad"));
    let store = store(records);
    let view = View::new(store.state(), &Perspective::Open);
    let subjects = [Subject::entity("here"), Subject::entity("there")];
    let found = total(&view, &subjects, "amount", &"dollar".into()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].value.quantity, Ratio::from_integer(2));
    let gap = Gap::NoRate("shilling".into());
    assert_eq!(found[0].value.missing, [(Subject::entity("there"), gap)]);
}

#[test]
fn a_denied_amount_is_not_added() {
    let denied = Value::Amount(Amount::new(Ratio::from_integer(7), "penny"));
    let records = Reading::new("no", Subject::entity("coins"), "amount", denied)
        .denied()
        .from(&["t"])
        .because("test");
    let store = store(records);
    let view = View::new(store.state(), &Perspective::Open);
    let coins = Subject::entity("coins");
    let found = total(
        &view,
        std::slice::from_ref(&coins),
        "amount",
        &"penny".into(),
    )
    .unwrap();
    assert_eq!(found[0].value.missing, [(coins, Gap::NoStatement)]);
}

#[test]
fn only_sources_of_the_same_claim_attest_it() {
    let read = |id: &str, trace: &'static str, text: &str| {
        Reading::new(
            id,
            Subject::entity("fire"),
            "extent",
            Value::Text(text.into()),
        )
        .from(&[trace])
        .because("test")
    };
    let mut records = vec![
        source("s2", "Other source", Origin::Synthetic),
        wording("t2", "s2", "1", "text"),
    ];
    records.extend(read("large", "t", "large"));
    records.extend(read("small", "t2", "small"));
    let store = store(records);
    let view = View::new(store.state(), &Perspective::Open);
    let large = Value::Text("large".into());
    let found = attestation(&view, &Subject::entity("fire"), "extent", &large);
    assert_eq!(found.groups, [["s".into()].into()]);
}

#[test]
fn day_numbers_hold_from_the_first_year_on() {
    // The day-by-day test starts in 1582. Whole years are enough to go back.
    for (calendar, first) in [
        (Calendar::Julian, 1_721_424),
        (Calendar::Gregorian, 1_721_426),
    ] {
        let mut number = first;
        for year in 1..1583 {
            assert_eq!(calendar.day_number(Date::new(year, 1, 1)), Some(number));
            let century = year % 100 == 0 && year % 400 != 0;
            let leap = year % 4 == 0 && !(century && calendar == Calendar::Gregorian);
            number += if leap { 366 } else { 365 };
        }
    }
}

fn calendars_and(events: &[(&str, &str, Possible)]) -> Store<Value> {
    let mut records = vec![context("old", "Old", None), context("new", "New", None)];
    for (id, calendar) in [("old", Calendar::Julian), ("new", Calendar::Gregorian)] {
        let rules = Value::Calendar(calendar);
        records.extend(
            Reading::new(id, Subject::context(id), CALENDAR, rules)
                .from(&["t"])
                .because("test"),
        );
    }
    for (event, calendar, possible) in events {
        let time = Value::Time(Time {
            calendar: (*calendar).into(),
            possible: possible.clone(),
        });
        records.extend(
            Reading::new(event, Subject::entity(event), "date", time)
                .from(&["t"])
                .because("test"),
        );
    }
    store(records)
}

#[test]
fn every_order_of_two_events_is_told_apart() {
    let day = |year, month, day| Possible::Within(Span::day(year, month, day));
    let store = calendars_and(&[
        ("early", "old", day(1699, 2, 20)),
        ("same", "new", day(1699, 3, 2)),
        ("late", "new", day(1699, 3, 3)),
        ("year", "old", Possible::Within(Span::years(1699, 1699))),
        ("leap", "new", day(1700, 2, 29)),
    ]);
    let view = View::new(store.state(), &Perspective::Open);
    let ask = |first: &str, second: &str| {
        let (first, second) = (Subject::entity(first), Subject::entity(second));
        let found = order(&view, (&first, "date"), (&second, "date"));
        assert_eq!(found.len(), 1);
        found[0].value.clone()
    };
    assert_eq!(ask("early", "late"), Order::Before);
    assert_eq!(ask("late", "early"), Order::After);
    assert_eq!(ask("early", "same"), Order::SameDay);
    assert_eq!(ask("early", "year"), Order::Undecided);
    assert_eq!(ask("year", "year"), Order::Undecided);
    assert_eq!(ask("early", "leap"), Order::Unknown(Gap::NoSuchDate));
}

#[test]
fn readings_that_exclude_each_other_give_no_joint_answer() {
    let mut records: Vec<_> = calendars_and(&[
        ("first", "old", Possible::Within(Span::years(1700, 1700))),
        ("second", "old", Possible::Within(Span::years(1701, 1701))),
    ])
    .commits()[0]
        .records
        .clone();
    records.extend(amount("a", "x", 1, "penny"));
    records.extend(amount("b", "y", 1, "penny"));
    records.push(exclusive("dates", &["first", "second"], "test"));
    records.push(exclusive("amounts", &["a", "b"], "test"));
    let mut store = Store::in_memory();
    store.commit("test", records).unwrap();
    let view = View::new(store.state(), &Perspective::Open);
    let (first, second) = (Subject::entity("first"), Subject::entity("second"));
    let found = order(&view, (&first, "date"), (&second, "date"));
    assert_eq!(found[0].value, Order::Incompatible);
    let (x, y) = (Subject::entity("x"), Subject::entity("y"));
    let penny = "penny".into();
    let refusal = compare(&view, (&x, "amount"), (&y, "amount"), &penny);
    assert_eq!(refusal, Err(Refusal::CannotHoldTogether));
    let refusal = total(&view, &[x, y], "amount", &penny);
    assert_eq!(refusal, Err(Refusal::CannotHoldTogether));
}

#[test]
fn a_comparison_names_what_is_missing() {
    let store = store(amount("a", "x", 1, "penny"));
    let view = View::new(store.state(), &Perspective::Open);
    let (x, y) = (Subject::entity("x"), Subject::entity("y"));
    let found = compare(&view, (&x, "amount"), (&y, "amount"), &"penny".into()).unwrap();
    assert_eq!(found[0].value.left, Ok(Ratio::from_integer(1)));
    assert_eq!(found[0].value.right, Err(Gap::NoStatement));
}

#[test]
fn identity_is_written_in_one_direction_so_that_its_denial_is_recognised() {
    let link = |id: &str, left: &str, right: &str| {
        Reading::new(
            id,
            Subject::entity(left),
            SAME_AS,
            Value::Entity(right.into()),
        )
        .from(&["t"])
        .because("test")
    };
    let mut store = store([]);
    let before = store.revision();
    for (left, right) in [("b", "a"), ("a", "a")] {
        assert!(store.commit("", link("wrong", left, right).into()).is_err());
    }
    assert_eq!(store.revision(), before);
}

#[test]
fn a_premise_from_another_source_is_no_witness() {
    let mut records = vec![
        source("glossary", "Glossary", Origin::Synthetic),
        wording("t-word", "glossary", "f", "grozz: large"),
    ];
    let word = Value::Text("large".into());
    records.extend(
        Reading::new("word", Subject::source("glossary"), "grozz", word.clone())
            .from(&["t-word"])
            .because("test"),
    );
    records.extend(
        Reading::new("fire", Subject::entity("fire"), "extent", word.clone())
            .from(&["t"])
            .given(&["word"])
            .because("test"),
    );
    let store = store(records);
    let view = View::new(store.state(), &Perspective::Open);
    let found = attestation(&view, &Subject::entity("fire"), "extent", &word);
    assert_eq!(found.groups, [["s".into()].into()]);
}
