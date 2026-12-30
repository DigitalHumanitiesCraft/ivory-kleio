//! Whoever looks only at what is selected for a question has to find the same as
//! whoever looks at everything: the same answers with the same grounds, the same
//! contradictions and gaps, and the same interpretations that matter.

mod mixed;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use ivory_kleio::answer::{Answer, Question, Refusal, ask, ask_everything};
use ivory_kleio::script;
use ivory_kleio::store::Store;
use ivory_kleio::text::{parse_question, show_answer};
use ivory_kleio::view::{Perspective, View};
use mixed::Mixed;

/// What the comparisons have met. Without these the test would prove little.
#[derive(Debug, Default)]
struct Seen {
    answers: usize,
    /// Less was selected than is usable.
    partly: usize,
    divided: usize,
    contradictions: usize,
    gaps: usize,
    grounds: usize,
    refused: usize,
}

impl Seen {
    fn add(&mut self, answer: &Answer, usable: usize) {
        self.answers += 1;
        self.partly += usize::from(answer.effort.selected < usable);
        self.divided += usize::from(answer.outcomes.len() > 1);
        self.contradictions += usize::from(!answer.conflicts.is_empty());
        self.gaps += usize::from(answer.outcomes.iter().any(|one| !one.gaps.is_empty()));
        self.grounds += usize::from(answer.relevant.len() > 3);
    }
}

/// How the two answers differ, or `None` if they agree.
fn difference(view: &View, question: &Question, seen: &mut Seen) -> Option<String> {
    match (ask(view, question), ask_everything(view, question)) {
        (Ok(some), Ok(all)) => {
            let same = some.outcomes == all.outcomes
                && some.conflicts == all.conflicts
                && some.contradiction_evidence == all.contradiction_evidence
                && some.relevance == all.relevance
                && some.relevant == all.relevant;
            if !same {
                return Some(format!(
                    "selected {:?}\n{}everything {:?}\n{}",
                    some.relevant,
                    show_answer(&some, true),
                    all.relevant,
                    show_answer(&all, true)
                ));
            }
            seen.add(&some, view.usable().len());
        }
        // The limits on work may be met by the whole and not by a part of it.
        (_, Err(Refusal::EndlessRules | Refusal::TooManyCombinations)) => seen.refused += 1,
        (Err(some), Err(all)) if some == all => seen.refused += 1,
        (some, all) => return Some(format!("selected {some:?}\neverything {all:?}")),
    }
    None
}

/// Stores the commits the kernel accepts.
fn stored(text: &str) -> Option<Store> {
    let mut store = Store::in_memory();
    for (note, records) in script::parse(text).ok()?.commits {
        let _ = store.commit(&note, records);
    }
    Some(store)
}

/// Leaves out every line without which the answers still differ.
fn smallest(text: &str, differs: impl Fn(&str) -> Option<String>) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    loop {
        let before = lines.len();
        for at in (0..lines.len()).rev() {
            let mut less = lines.clone();
            less.remove(at);
            if differs(&less.join("\n")).is_some() {
                lines = less;
            }
        }
        if lines.len() == before {
            let text = lines.join("\n");
            let difference = differs(&text).expect("the answers differed before");
            return format!("{text}\n{difference}");
        }
    }
}

fn compare_random(seed: u64, rounds: usize) {
    let seed = std::env::var("IVORY_SEED").map_or(seed, |other| {
        seed.wrapping_add(other.parse().expect("IVORY_SEED is a number"))
    });
    let mut mixed = Mixed::new(seed);
    let mut seen = Seen::default();
    for round in 0..rounds {
        let mut text = String::new();
        mixed.begin();
        for _ in 0..3 {
            text += &mixed.commits();
            let store = stored(&text).unwrap_or_else(|| panic!("this is no script\n{text}"));
            for _ in 0..3 {
                let asked = mixed.question();
                let question =
                    parse_question(&asked).unwrap_or_else(|error| panic!("{error}\n{asked}"));
                let (perspective, without) = mixed.view();
                let view = View::without(store.state(), &perspective, &without);
                if difference(&view, &question, &mut seen).is_some() {
                    let example = smallest(&text, |text| {
                        let store = stored(text)?;
                        let view = View::without(store.state(), &perspective, &without);
                        difference(&view, &question, &mut Seen::default())
                    });
                    panic!(
                        "round {round}, {perspective:?} without {without:?}\n{asked}\n{example}"
                    );
                }
            }
        }
    }
    println!("{seen:?}");
    let (part, few) = (seen.answers / 40, seen.answers / 200);
    assert!(
        seen.partly > seen.answers / 2
            && seen.divided > part
            && seen.contradictions > few
            && seen.gaps > part
            && seen.grounds > part
            && seen.refused < part,
        "{seen:?}"
    );
}

#[test]
fn literal_rules_visit_only_matching_text_after_indexing() {
    let run = |extra| {
        let mut text = String::from(
            r#"on 2026-12-30
agent A machine "Register"
claim Labels by A assumed because "Fields"
  first role "zeuge"
  second role "zeuge"
  third role "zeuge rekogneszent"
  fourth role zeuge
  fifth role "Zeuge"
  sixth role "zeuge "
  not seventh role "zeuge"
"#,
        );
        for n in 0..extra {
            text += &format!("  other{n} role \"petent\"\n");
        }
        text += r#"claim Index by A assumed because "Two spellings"
  ?i matched yes if ?i role "zeuge"
  ?i matched yes if ?i role "zeuge rekogneszent"
commit "Index""#;
        let mut store = Store::in_memory();
        script::parse(&text).unwrap().store(&mut store).unwrap();
        let view = View::new(store.state(), &Perspective::Open);
        let question = parse_question("find ?i where ?i matched yes").unwrap();
        let answer = ask_everything(&view, &question).unwrap();
        let selected = ask(&view, &question).unwrap();
        assert_eq!(answer.outcomes, selected.outcomes);
        assert_eq!(answer.outcomes[0].found.len(), 3);
        let shown = show_answer(&answer, false);
        for id in ["first", "second", "third"] {
            assert!(shown.contains(&format!("?i = {id}")), "{shown}");
        }
        answer
    };
    let small = run(0);
    let large = run(250);
    assert_eq!(small.outcomes, large.outcomes);
    assert_eq!(small.effort.steps, large.effort.steps);
    assert_eq!(small.effort.search, large.effort.search);
}

#[test]
fn absent_property_costs_no_visits_for_literal_rules() {
    let run = |rules: &str| {
        let text = format!(
            r#"on 2026-12-30
agent A machine "Register"
claim Labels by A assumed because "Fields"
  a result yes
{rules}commit "Read""#
        );
        let mut store = Store::in_memory();
        script::parse(&text).unwrap().store(&mut store).unwrap();
        let view = View::new(store.state(), &Perspective::Open);
        let question = parse_question("find ?i where ?i result yes").unwrap();
        ask_everything(&view, &question).unwrap().effort
    };
    assert_eq!(
        run(""),
        run("  ?i result yes if ?i role \"zeuge\"\n  ?i result yes if ?i role \"petent\"\n")
    );
}

#[test]
fn literal_rules_keep_alternatives_derived_labels_and_denials() {
    let mut seen = Seen::default();
    for seed in 0..24 {
        let mut mixed = Mixed::new(seed);
        mixed.begin();
        let mut store = stored(&mixed.commits()).unwrap();
        let text = r#"on 2026-12-30
claim RegisterX by A assumed because "Entries"
  entryX is aliasX
  entryX printedX "zeuge"
  not otherX roleX "zeuge"
  not lastX roleX "petent"
  sourceX roleX "petent"
claim LiteralX by A assumed because "Read the entry"
  ?x roleX ?v if ?x printedX ?v
claim RevisedX by A assumed because "Alternative"
  aliasX roleX "zeuge rekogneszent"
choice ReadX by A one of LiteralX, RevisedX because "Two readings"
claim RulesX by A assumed because "Search terms"
  ?x foundX exactX if ?x roleX "zeuge"
  ?x foundX combinedX if ?x roleX "zeuge rekogneszent"
  ?x foundX deniedX if not ?x roleX "zeuge"
  ?x foundX excludedX if not ?x roleX "petent"
commit "Index""#;
        script::parse(text).unwrap().store(&mut store).unwrap();
        let view = View::new(store.state(), &Perspective::Open);
        for q in [
            "find ?x, ?k where ?x foundX ?k",
            "find ?k where aliasX foundX ?k",
        ] {
            let question = parse_question(q).unwrap();
            if let Some(diff) = difference(&view, &question, &mut seen) {
                panic!("seed {seed}\n{diff}");
            }
            let answer = ask(&view, &question).unwrap();
            assert_eq!(answer.outcomes.len(), 2);
            let shown = show_answer(&answer, false);
            for label in ["exactX", "combinedX"] {
                assert!(shown.contains(label), "{shown}");
            }
            if q.starts_with("find ?x") {
                assert!(
                    shown.contains("deniedX") && shown.contains("excludedX"),
                    "{shown}"
                );
                assert!(!shown.contains("sourceX"), "{shown}");
            }
        }
    }
    assert_eq!(seen.answers, 48);
}

#[test]
fn one_binding_under_competing_readings_and_aliases() {
    let mut seen = Seen::default();
    for seed in 0..24 {
        let mut mixed = Mixed::new(seed);
        mixed.begin();
        let mut store = stored(&mixed.commits()).unwrap();
        let op = ["+", "-", "*", "/"][seed as usize % 4];
        let comparison = ["<=", "=", ">="][seed as usize % 3];
        let claims = format!(
            r#"on 2026-12-30
claim LinkX by A assumed because "Two names"
  ledgerX is entryX
claim FirstX by A assumed because "First"
  entryX amountX 2 | 5
claim SecondX by A assumed because "Second"
  entryX amountX -3..2
choice ReadX by A one of FirstX, SecondX because "Readings"
claim RuleX by A assumed because "Calculation"
  ledgerX resultX ?n {op} ?n if ledgerX amountX ?n, ?n {comparison} ?n
commit "Compare""#
        );
        for (note, records) in script::parse(&claims).unwrap().commits {
            store.commit(&note, records).unwrap();
        }
        let view = View::new(store.state(), &Perspective::Open);
        let question = parse_question("find ?v where entryX resultX ?v").unwrap();
        let before = seen.divided;
        if let Some(diff) = difference(&view, &question, &mut seen) {
            panic!("seed {seed}\n{diff}");
        }
        // Only subtraction gives the same answer under both readings.
        assert_eq!(seen.divided - before, usize::from(op != "-"), "{op}");
    }
    assert_eq!(seen.answers, 24);
    assert_eq!(seen.gaps, 6);
    assert!(seen.partly > 0);
}

#[test]
fn many_ways_with_aliases_choices_and_mixed_records() {
    let mut seen = Seen::default();
    let question = parse_question("whether item marker label").unwrap();
    for seed in 0..24 {
        let mut mixed = Mixed::new(seed);
        mixed.begin();
        let mut store = stored(&mixed.commits()).unwrap();
        let mut claims = String::from(
            "on 2026-12-30\nclaim Base by A assumed because \"alias\"\n  item is alias\n  alias marker label\n",
        );
        for i in 0..30 + seed % 6 {
            claims += &format!(
                "claim Path{i} by A given Base because \"reading\"\n  item dispute result\n"
            );
        }
        claims += "claim Denial by A assumed because \"opposite\"\n  not alias dispute result\nclaim Z by A given Base because \"last path\"\n  item dispute result\n";
        if seed % 2 == 0 {
            claims += "  alias marker label\n";
        }
        claims += "claim Other by A assumed because \"another reading\"\n  item marker alternative\nchoice CX by A one of Z, Other because \"compare\"\ncommit \"paths\"\n";
        for (note, records) in script::parse(&claims).unwrap().commits {
            store.commit(&note, records).unwrap();
        }
        let view = View::new(store.state(), &Perspective::Open);
        if let Some(diff) = difference(&view, &question, &mut seen) {
            panic!("seed {seed}\n{diff}");
        }
    }
    assert_eq!(seen.answers, 24);
    assert!(seen.contradictions > 0 && seen.partly > 0);
}

#[test]
fn random_collections_first() {
    compare_random(1, 1000);
}

#[test]
fn random_collections_second() {
    compare_random(2_000_003, 1000);
}

#[test]
fn random_collections_third() {
    compare_random(3_000_017, 1000);
}

#[test]
fn random_collections_fourth() {
    compare_random(4_000_037, 1000);
}

/// Persons with two disputed births, a second name, a father and a denied father, and
/// a rule that depends on the birth. Everyone is connected with everyone by descent.
fn register(count: usize) -> Store {
    let mut text = String::from(
        "on 2026-12-27\nagent A person \"A\"\ncontext s \"Julian\"\n\
         source R synthetic \"Register\"\n  t \"1\" wording \"entry\"\n\
         claim Style by A assumed because \"g\"\n  s calendar \"julian\"\n  s year_begins \"01-01\"\n\
         claim One by A assumed because \"g\"\n  single born\n  single father\n\
         claim Adult by A assumed because \"g\"\n  ?x adult \"yes\" if ?x born ?d, ?d <= 1605 @s\n",
    );
    for at in 0..count {
        let (next, other) = (at + 1, at + 2);
        text += &format!(
            "claim X{at} by A from t because \"g\"\n  p{at} born 1600 @s\n\
             claim Y{at} by A from t because \"g\"\n  p{at} born 1610 @s\n\
             choice C{at} by A one of X{at}, Y{at} because \"g\"\n\
             claim N{at} by A from t because \"g\"\n  p{at} is q{at}\n\
             claim F{at} by A from t because \"g\"\n  q{at} father p{next}\n\
             claim D{at} by A from t because \"g\"\n  not p{at} father p{other}\n"
        );
    }
    stored(&(text + "commit \"all\"\n")).unwrap()
}

#[test]
fn a_larger_collection_costs_a_question_about_one_thing_nothing() {
    let stores = [register(20), register(400)];
    for question in [
        "find ?when where p1 born ?when",
        "whether p1 adult \"yes\"",
        "find ?who where p1 father ?who",
        "whether p1 father p3",
        "find ?who where ?who father p1",
    ] {
        let question = parse_question(question).unwrap();
        let [small, large] = [&stores[0], &stores[1]].map(|store| {
            let view = View::new(store.state(), &Perspective::Open);
            ask(&view, &question).unwrap()
        });
        assert!(!small.outcomes[0].found.is_empty(), "{small:?}");
        assert_eq!(small, large);
        assert!(small.effort.selected < 40, "{:?}", small.effort);
    }
}

/// Every question of every case, in its own view, in the open view and without some
/// of the interpretations it rests on.
#[test]
fn the_cases_give_the_same_from_a_selection() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
    let files = fs::read_dir(folder)
        .unwrap()
        .map(|file| file.unwrap().path());
    let files: Vec<PathBuf> = files
        .filter(|file| file.extension().is_some_and(|end| end == "ivory"))
        .collect();
    let next = AtomicUsize::new(0);
    let compare = || {
        let mut seen = Seen::default();
        while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
            compare_case(file, &mut seen);
        }
        (seen.answers, seen.partly)
    };
    let seen = thread::scope(|scope| {
        let workers: Vec<_> = (0..4).map(|_| scope.spawn(compare)).collect();
        let seen = workers.into_iter().map(|worker| worker.join().unwrap());
        seen.fold((0, 0), |all, one| (all.0 + one.0, all.1 + one.1))
    });
    assert!(seen.0 > 1000 && seen.1 > 500, "{seen:?}");
}

fn compare_case(file: &Path, seen: &mut Seen) {
    let script = script::parse(&fs::read_to_string(file).unwrap()).unwrap();
    let mut store = Store::in_memory();
    script.store(&mut store).unwrap();
    for asked in &script.questions {
        let commits = store.commits();
        let revision = commits.iter().rposition(|one| one.note == asked.at);
        let state = store.at(revision.map_or(0, |at| at + 1)).unwrap();
        let mut compare = |view: &View| {
            if let Some(difference) = difference(view, &asked.question, seen) {
                panic!("{}: {}\n{difference}", file.display(), asked.title);
            }
        };
        compare(&View::without(&state, &asked.perspective, &asked.without));
        let open = View::new(&state, &Perspective::Open);
        compare(&open);
        let Ok(answer) = ask(&open, &asked.question) else {
            continue;
        };
        for id in answer.relevant.iter().take(4) {
            let set_aside = BTreeSet::from([id.clone()]);
            compare(&View::without(&state, &Perspective::Open, &set_aside));
        }
    }
}

/// Each claim leads to the next one, and none of these steps may use up the stack.
#[test]
fn a_long_chain_of_claims_is_followed_to_its_end() {
    let length = 3000;
    let mut text = String::from("on 2026-12-27\nagent A person \"A\"\n");
    for at in 0..=length {
        text += &format!("context a{at} \"a\"\ncontext b{at} \"b\"\n");
    }
    text += "claim First by A assumed because \"g\"\n  x p y within a0\n  x p z within b0\n";
    for at in 0..length {
        let next = at + 1;
        text += &format!(
            "claim I{at} by A assumed because \"g\"\n  disjoint a{at}, b{at}\n  \
             t{at} q u within a{next}\n  t{at} q v within b{next}\n"
        );
    }
    let store = stored(&(text + "commit \"all\"\n")).unwrap();
    let view = View::new(store.state(), &Perspective::Open);
    let question = parse_question("find ?y where x p ?y").unwrap();
    let answer = ask(&view, &question).unwrap();
    assert_eq!(answer.outcomes[0].found.len(), 2);
    assert_eq!(answer.effort.selected, length + 1);
}

/// Collections for which an earlier version selected too little.
const FOUND: &[(&str, &str)] = &[
    // Two things of one claim of difference come into question one after the other.
    (
        r#"claim F by A assumed because "g"
  a p b
claim O by A assumed because "g"
  single p
claim D by A assumed because "g"
  distinct b, c
claim E by A assumed because "g"
  e s f
choice C by A one of D, E because "g"
claim N by A assumed because "g"
  not e s f"#,
        "whether a p c",
    ),
    // What is missing in a record depends on a disputed second name.
    (
        r#"claim I1 by A assumed because "g"
  b is d
claim I2 by A assumed because "g"
  a s b
choice C by A one of I1, I2 because "g"
claim K by A assumed because "g"
  complete d p ?y
claim R by A assumed because "g"
  ?x r a if ?x q e, not b p c
claim F by A assumed because "g"
  f q e
claim N by A assumed because "g"
  not f r a"#,
        "find ?y where a s ?y",
    ),
    // A rule compares two names that no fact brings to it.
    (
        r#"claim I1 by A assumed because "g"
  distinct b, c
claim I2 by A assumed because "g"
  a p b
choice C by A one of I1, I2 because "g"
claim R by A assumed because "g"
  ?x r a if ?x q e, c != b
claim F by A assumed because "g"
  d q e
claim N by A assumed because "g"
  not d r a"#,
        "find ?y where a p ?y",
    ),
    // Someone contradicts a report that something does not apply.
    (
        r#"reported X a p absent not_applicable
claim I1 by A assumed because "g"
  a q b
  X reports_value 5"#,
        "find ?y where a q ?y",
    ),
    // Two say that a thing is not itself.
    (
        r#"claim I1 by A assumed because "g"
  not a is a
  a p b
claim I2 by A assumed because "g"
  not a is a
claim I3 by A assumed because "g"
  c s d
choice C by A one of I2, I3 because "g"
claim I4 by A assumed because "g"
  not c s d"#,
        "find ?y where a p ?y",
    ),
    // An open unit is compared.
    (
        r#"claim I1 by A assumed because "g"
  a n 1412 @st
claim I2 by A assumed because "g"
  distinct u1, u2"#,
        "find ?v where a n ?v [?u], ?u != u1",
    ),
    // A second name of a unit is disputed.
    (
        r#"claim I1 by A assumed because "g"
  distinct u1, u2
claim I2 by A assumed because "g"
  a p b
choice C by A one of I1, I2 because "g"
claim R by A assumed because "g"
  ?x r a if ?x n ?v [?u], ?u != u1
claim F by A assumed because "g"
  c n 5 [u2]
claim N by A assumed because "g"
  not c r a"#,
        "find ?y where a p ?y",
    ),
    // The same, where only a rule says which unit it looks for.
    (
        r#"claim I1 by A assumed because "g"
  u1 is u2
claim I2 by A assumed because "g"
  a s b
choice C by A one of I1, I2 because "g"
claim R by A assumed because "g"
  ?x r h if ?x n ?v [u1]
claim F by A assumed because "g"
  f n 3 [u2]
claim N by A assumed because "g"
  not f r h"#,
        "find ?y where a s ?y",
    ),
    // One of two contexts belongs to a wider one, which does not overlap with the other.
    (
        r#"context c3 "c" in c1
claim I1 by A assumed because "g"
  a p b within c3
claim I2 by A assumed because "g"
  b q d within c2
claim I3 by A assumed because "g"
  disjoint c1, c2"#,
        "find ?z where a p ?y, ?y q ?z",
    ),
    // Of a number nothing can be recorded, completely or not.
    (
        r#"claim I1 by A assumed because "g"
  complete ?x r ?y
claim I2 by A assumed because "g"
  a p 4"#,
        "find ?n where a p ?z, ?n := count ?w of (?z r ?w)",
    ),
    // Another value denies the one asked for, because of what is said about its names.
    (
        r#"claim I1 by A assumed because "g"
  b p d
  single p
  not b is a
claim I2 by A assumed because "g"
  d is a
claim I3 by A assumed because "g"
  e s f
claim I4 by A assumed because "g"
  not e s f
choice C by A one of I2, I3 because "g""#,
        "whether b p b",
    ),
    // The value of a complete record has a second name.
    (
        r#"claim I1 by A assumed because "g"
  complete ?x member dyers
claim I2 by A assumed because "g"
  tinctores is dyers
claim I3 by A assumed because "g"
  e s f
claim I4 by A assumed because "g"
  not e s f
choice C by A one of I2, I3 because "g""#,
        "find ?n where ?n := count ?x of (?x member tinctores)",
    ),
    // Two names meet a claim of difference only through other names.
    (
        r#"claim I1 by A assumed because "g"
  a is u
  d is c
claim I2 by A assumed because "g"
  distinct c, u
claim I3 by A assumed because "g"
  e s f
claim I4 by A assumed because "g"
  not e s f
choice C by A one of I2, I3 because "g""#,
        "whether a = d",
    ),
    // An open unit is also asked for as a thing, and one unit has a second name.
    (
        r#"claim I1 by A assumed because "g"
  u1 is c
claim I2 by A assumed because "g"
  complete c n ?y"#,
        "find ?x where not ?x n 1 [?x]",
    ),
    // A value that is missing is missing in every unit, whatever is said about them.
    (
        r#"claim I1 by A assumed because "g"
  not c1 is u1
claim I2 by A assumed because "g"
  complete ?x n ?y"#,
        "find ?w where ?w := count ?z of (st n 1 [?z] within c1)",
    ),
    // Whose names are said to be one and to differ contradicts itself in two contexts.
    (
        r#"claim I1 by A assumed because "g"
  single p
  c p a
claim I2 by A assumed because "g"
  c p a within c1
claim I3 by A assumed because "g"
  a is b
  not b is a"#,
        "find ?x where ?x is b",
    ),
    // A unit has two names.
    (
        r#"claim I1 by A assumed because "g"
  a n 5 [u2]
claim I2 by A assumed because "g"
  u1 is u2"#,
        "find ?v where a n ?v [u1]",
    ),
];

#[test]
fn what_was_once_overlooked_is_selected() {
    let start = "on 2026-12-27\nagent A person \"A\"\ncontext c1 \"c\"\ncontext c2 \"c\"\n\
        context u1 \"u\"\ncontext u2 \"u\"\ncontext st \"s\"\n";
    for (records, question) in FOUND {
        let store = stored(&format!("{start}{records}\ncommit \"1\"\n")).unwrap();
        assert_eq!(store.revision(), 1, "{records}");
        let view = View::new(store.state(), &Perspective::Open);
        let question = parse_question(question).unwrap();
        let found = difference(&view, &question, &mut Seen::default());
        assert_eq!(found, None, "{records}");
    }
}
