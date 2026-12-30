//! The display limit must not decide whether a dispute affects the question.
use std::collections::BTreeSet;

use ivory_kleio::answer::{Answer, ask, ask_everything};
use ivory_kleio::evidence;
use ivory_kleio::extent::Holds;
use ivory_kleio::session::Session;
use ivory_kleio::store::Store;
use ivory_kleio::text::parse_question;
use ivory_kleio::view::{Perspective, View};
use serde_json::json;

const QUESTION: &str = "whether a p b";

fn open(readings: &str) -> Session {
    let mut session = Session::new(Store::in_memory());
    session
        .append(
            &format!("on 2026-12-30\nagent A person \"Editor\"\n{readings}commit \"readings\""),
            0,
        )
        .unwrap();
    session
}

fn check(session: &Session, disputed: bool) -> Answer {
    let view = View::new(session.store().state(), &Perspective::Open);
    let q = parse_question(QUESTION).unwrap();
    let mut selected = ask(&view, &q).unwrap();
    let mut whole = ask_everything(&view, &q).unwrap();
    for answer in [&selected, &whole] {
        if disputed {
            assert!(answer.outcomes.is_empty());
            assert!(!answer.conflicts.is_empty());
            assert!(answer.relevant.contains("Denial"));
        } else {
            assert!(answer.conflicts.is_empty(), "{:?}", answer.conflicts);
            assert_eq!(answer.outcomes.len(), 1);
            let findings = &answer.outcomes[0].found;
            assert_eq!(findings.len(), 1);
            assert_eq!(findings[0].0.holds, Holds::Yes);
            assert!(!findings[0].0.denied);
            assert!(!answer.relevant.contains("Denial"));
        }
    }
    selected.effort = Default::default();
    whole.effort = Default::default();
    assert_eq!(selected, whole);
    selected
}

const DENIAL: &str = "claim Denial by A assumed because \"disputed\"\n  not x q y\n";

fn alternatives(n: usize, reverse: bool, also: bool) -> String {
    let mut rows: Vec<_> = (0..n)
        .map(|i| format!("claim I{i:02} by A given Base because \"reading\"\n  x q y\n"))
        .collect();
    rows.push(DENIAL.into());
    if reverse {
        rows.reverse();
    }
    let mut text = String::from("claim Base by A assumed because \"premise\"\n  a p b\n");
    if also {
        text += "  x q y\n";
    }
    text + &rows.concat()
}

#[test]
fn sharing_a_premise_is_insufficient_across_the_limit() {
    // n positive ways plus the denial. Only Base is needed for the question.
    for n in [30, 31, 32, 33, 64] {
        let run = |reverse| check(&open(&alternatives(n, reverse, false)), false);
        let answer = run(false);
        assert_eq!(answer.relevant, BTreeSet::from(["Base".into()]));
        assert_eq!(answer, run(true));
        // Base itself now also asserts the disputed fact.
        check(&open(&alternatives(n, false, true)), true);
    }
}

#[test]
fn a_disputed_choice_member_can_be_ruled_out() {
    for n in [30, 31, 32, 33] {
        let text = alternatives(n, false, false)
            + "claim Rival by A assumed because \"alternative\"\n  a p c\nchoice C by A one of Base, Rival because \"compare\"\n";
        let s = open(&text);
        let view = View::new(s.store().state(), &Perspective::Open);
        let q = parse_question(QUESTION).unwrap();
        for answer in [ask(&view, &q), ask_everything(&view, &q)] {
            let a = answer.unwrap();
            assert_eq!(a.outcomes.len(), 1);
            assert!(a.outcomes[0].found.is_empty());
            assert!(
                a.conflicts
                    .iter()
                    .any(|pair| pair.contains("Base") && pair.contains("Denial"))
            );
            assert!(a.relevant.contains("Rival"));
        }
    }
}

#[test]
fn a_complete_path_can_sort_last_or_first() {
    for name in ["Early", "ZLast"] {
        for n in [29, 30, 31, 32, 63] {
            let mut rows: Vec<_> = (0..n)
                .map(|i| format!("claim I{i:02} by A assumed because \"reading\"\n  x q y\n"))
                .collect();
            rows.push(DENIAL.into());
            rows.push(format!(
                "claim {name} by A assumed because \"both\"\n  a p b\n  x q y\n"
            ));
            let answer = check(&open(&rows.concat()), true);
            assert_eq!(answer.relevant.len(), n + 2);
            rows.reverse();
            assert_eq!(answer, check(&open(&rows.concat()), true));
        }
    }
}

#[test]
fn every_condition_needs_a_way_even_in_a_product() {
    // Each condition has two readings. Only the six late ones can be
    // relevant through the question. Omitting one breaks all 64 paths.
    for complete in [false, true] {
        let mut text = DENIAL.to_string();
        for i in 0..6 {
            for id in ["E", "Z"] {
                text +=
                    &format!("claim {id}{i} by A assumed because \"alternative\"\n  x f{i} y\n");
                if id == "Z" && (i < 5 || complete) {
                    text += "  a p b\n";
                }
            }
        }
        text += "claim R by A assumed because \"rule\"\n  a p b\n  x q y if x f0 y, x f1 y, x f2 y, x f3 y, x f4 y, x f5 y\n";
        let a = check(&open(&text), complete);
        assert_eq!(a.relevant.len(), if complete { 14 } else { 6 });
    }
}

#[test]
fn newly_relevant_grounds_can_unlock_another_hidden_way() {
    let mut rows = String::new();
    for i in 0..33 {
        rows += &format!(
            "claim I{i:02} by A assumed because \"first\"\n  x q y\nclaim J{i:02} by A assumed because \"second\"\n  x r y\n"
        );
    }
    rows += "claim ZFirst by A assumed because \"both\"\n  a p b\n  x q y\nclaim ZNext by A assumed because \"bridge\"\n  not x q y\n  x r y\nclaim Denial by A assumed because \"second dispute\"\n  not x r y\n";
    let answer = check(&open(&rows), true);
    assert_eq!(answer.relevant.len(), 69);
}

#[test]
fn a_shorter_way_cannot_change_the_conflict_by_arriving_late() {
    // X alone suffices. It supersedes every {I, X}, leaving {W, Z}
    // as another valid way even if it had first fallen beyond the limit.
    let paths = (0..32)
        .map(|i| format!("claim I{i:02} by A assumed because \"reading\"\n  x q y if x seed s\n"))
        .collect::<String>();
    let extra = "claim W by A assumed because \"w\"\n  x t s\nclaim Z by A assumed because \"disputed\"\n  a p b\n  not x q y\n  x q y if x t s\n";
    let short = "claim X by A assumed because \"short\"\n  x seed s\n  x q y if x seed s\n";
    let mut answers = Vec::new();
    for text in [
        format!("{paths}{extra}{short}"),
        format!("{short}{paths}{extra}"),
    ] {
        let s = open(&text);
        let q = parse_question(QUESTION).unwrap();
        let view = View::new(s.store().state(), &Perspective::Open);
        for answer in [ask(&view, &q), ask_everything(&view, &q)] {
            let a = answer.unwrap();
            assert!(a.outcomes.is_empty());
            assert_eq!(a.conflicts.len(), 1);
            let pair = a.conflicts.first().unwrap();
            assert!(
                pair.len() == 2 && pair.contains("Z") && (pair.contains("X") || pair.contains("W"))
            );
            answers.push(a.conflicts);
        }
    }
    assert!(
        answers.iter().all(|pairs| pairs == &answers[0]),
        "{answers:?}"
    );
}

#[test]
fn reuse_and_withdrawal_follow_the_last_complete_way() {
    let mut s = open(&alternatives(32, false, false));
    s.watch("q", QUESTION, Perspective::Open, BTreeSet::new(), None)
        .unwrap();
    let original = s.report("q").unwrap();
    check(&s, false);
    for (revision, claim, disputed, changed) in [
        (
            1,
            "claim Z by A given Base because \"both\"\n  a p b\n  x q y",
            true,
            true,
        ),
        (
            2,
            "claim Other by A assumed because \"unrelated\"\n  u r v",
            true,
            false,
        ),
        (3, "withdraw Z by A because \"reconsidered\"", false, true),
    ] {
        let event = s
            .append(
                &format!("on 2026-12-30\n{claim}\ncommit \"change\""),
                revision,
            )
            .unwrap();
        assert_eq!(
            event["changed"],
            if changed { json!(["q"]) } else { json!([]) }
        );
        if !changed {
            assert_eq!(event["recomputed"], json!([]));
        }
        check(&s, disputed);
        evidence::reproduce(s.store(), &s.report("q").unwrap()).unwrap();
    }
    evidence::reproduce(s.store(), &original).unwrap();
}
