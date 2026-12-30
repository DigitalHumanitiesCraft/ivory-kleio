//! Compares the kernel with a second, deliberately simple evaluation for many
//! small random collections of records.

mod simple;

use std::collections::BTreeSet;

use ivory_kleio::answer::{Answer, ask, consequences};
use ivory_kleio::extent::Holds;
use ivory_kleio::record::Claim;
use ivory_kleio::script;
use ivory_kleio::store::Store;
use ivory_kleio::text::parse_question;
use ivory_kleio::value::Value;
use ivory_kleio::view::{Perspective, View};
use simple::{Dice, Fact, Question, Sample, covers, places, strongest};

fn stored(text: &str) -> Store {
    let mut store = Store::in_memory();
    let script = script::parse(text).unwrap_or_else(|error| panic!("{error}\n{text}"));
    script
        .store(&mut store)
        .unwrap_or_else(|error| panic!("{error}\n{text}"));
    store
}

/// For every combination of alternatives, the kernel derives the same facts from all
/// records, and finds a contradiction exactly where the simple evaluation does.
#[test]
fn the_same_follows_from_everything() {
    let mut dice = Dice::new(20_261_227);
    let (mut compared, mut contradictions) = (0, 0);
    for round in 0..6000 {
        let sample = Sample::random(&mut dice, round % 4 == 0);
        let text = sample.script();
        let store = stored(&text);
        for combination in sample.combinations() {
            let picks = &combination.picks;
            let given = consequences(store.state(), &combination.ids()).unwrap();
            let (world, facts) = match (sample.world(&combination), given) {
                (Some(world), Ok(facts)) => (world, facts),
                (None, Err(_)) => {
                    contradictions += 1;
                    continue;
                }
                (world, given) => panic!(
                    "round {round}, {picks:?}: consistent {} and {given:?}\n{text}",
                    world.is_some()
                ),
            };
            // What a count is limited to can depend on names.
            let plain = |mut fact: Fact| {
                if fact.property == "size" {
                    fact.within.clear();
                }
                fact
            };
            let found = facts.iter().filter_map(|fact| {
                let property = ["p", "q", "r", "s", "n", "date", "size"]
                    .into_iter()
                    .find(|name| *name == fact.property)?;
                Some(Fact {
                    subject: world.one[fact.subject.as_str()],
                    property,
                    worth: world.worth(&fact.value),
                    denied: fact.denied,
                    within: places(&fact.within),
                    certain: fact.holds == Holds::Yes,
                })
            });
            let found = strongest(found.map(plain).collect());
            let expected = strongest(world.facts.iter().cloned().map(plain).collect());
            assert!(
                found == expected,
                "round {round}, {picks:?}\nonly in the kernel {:?}\nonly in the simple one {:?}\n{text}",
                found.difference(&expected).collect::<Vec<_>>(),
                expected.difference(&found).collect::<Vec<_>>()
            );
            compared += 1;
        }
    }
    // The samples have to contain what they are meant to test.
    assert!(
        compared > 5000 && contradictions > 500,
        "{compared} {contradictions}"
    );
}

/// The kernel looks only at what matters for a question. That must not change the
/// answer of any combination that is consistent as a whole, and every combination it
/// excludes must be contradictory.
#[test]
fn answers_agree_although_only_a_part_is_looked_at() {
    let mut dice = Dice::new(7);
    let (mut compared, mut excluded, mut divided, mut failed) = (0, 0, 0, 0);
    // Exclusions are rare. The smaller sample missed the coverage
    // threshold with IVORY_SEED=30122026.
    for round in 0..5000 {
        let sample = Sample::random(&mut dice, round % 4 == 0);
        let text = sample.script();
        let store = stored(&text);
        let view = View::new(store.state(), &Perspective::Open);
        let combinations = sample.combinations();
        let worlds: Vec<_> = combinations.iter().map(|one| sample.world(one)).collect();
        for question in Question::all(&mut dice) {
            let asked = question.notation();
            let answer = ask(&view, &parse_question(&asked).unwrap()).unwrap();
            divided += usize::from(answer.outcomes.len() > 1);
            conflicts_are_real(&sample, &store, &answer, &text);
            for (combination, world) in combinations.iter().zip(&worlds) {
                let picks = &combination.picks;
                let outcome = answer.outcomes.iter().find(|outcome| {
                    let mut parts = outcome.combinations.iter();
                    parts.any(|part| part.is_subset(picks))
                });
                let (world, outcome) = match (world, outcome) {
                    (Some(world), Some(outcome)) => (world, outcome),
                    (Some(_), None) => {
                        panic!("round {round}, {asked}: {picks:?} is missing\n{text}\n{answer:?}")
                    }
                    (None, given) => {
                        excluded += usize::from(given.is_none());
                        continue;
                    }
                };
                let found = world.read(outcome.found.iter().map(|one| &one.0), question.is_count());
                let expected = world.answer(&question);
                assert!(
                    found == expected,
                    "round {round}, {asked}, {picks:?}\nkernel {found:?}\nsimple {expected:?}\n{text}"
                );
                failed += usize::from(found.iter().any(|one| one.3.is_none()));
                compared += 1;
            }
        }
    }
    assert!(
        compared > 10_000 && excluded > 500 && divided > 1000 && failed > 100,
        "compared {compared}, excluded {excluded}, divided {divided}, failed conditions {failed}"
    );
}

/// Every contradiction the kernel names also follows from these interpretations alone.
fn conflicts_are_real(sample: &Sample, store: &Store, answer: &Answer, text: &str) {
    for conflict in &answer.conflicts {
        // What counts, or concludes from what is missing, needs the whole.
        let mut claims = conflict
            .iter()
            .flat_map(|id| &store.state().interpretation(id).unwrap().claims);
        let whole = claims.any(|claim| match claim {
            Claim::Complete { .. } => true,
            Claim::Rule(rule) => rule.property == "size" || rule.property == "s",
            _ => false,
        });
        assert!(
            whole || sample.world_from(conflict).is_none(),
            "{conflict:?} is no contradiction\n{text}"
        );
    }
}

/// Every explanation is sufficient, and among facts about things, chains and
/// identity nothing in it is superfluous.
#[test]
fn explanations_are_sufficient_and_minimal() {
    let mut dice = Dice::new(42);
    let (mut checked, mut lessened) = (0, 0);
    for round in 0..3000 {
        let basic = round % 3 == 0;
        let sample = Sample::random(&mut dice, basic);
        if sample.depends_on_what_is_missing() {
            continue;
        }
        let text = sample.script();
        let store = stored(&text);
        let view = View::new(store.state(), &Perspective::Open);
        for question in Question::all(&mut dice) {
            // A count, and a no, rest on more than on what was found.
            if matches!(question, Question::Count(..) | Question::Since(_)) {
                continue;
            }
            let asked = question.notation();
            let answer = ask(&view, &parse_question(&asked).unwrap()).unwrap();
            for (found, reasons) in answer.outcomes.iter().flat_map(|one| &one.found) {
                for support in reasons.supports() {
                    let follows = |ids: &BTreeSet<_>| {
                        sample.world_from(ids).is_some_and(|world| {
                            let wanted = world.read([found].into_iter(), false);
                            let given = world.answer(&question);
                            wanted
                                .iter()
                                .all(|one| given.iter().any(|all| covers(all, one)))
                        })
                    };
                    assert!(
                        follows(support),
                        "round {round}, {asked}: {support:?} is not enough for {found:?}\n{text}"
                    );
                    checked += 1;
                    if !basic {
                        continue;
                    }
                    for id in support {
                        let mut less = support.clone();
                        less.retain(|other| !store.state().closure(other).contains(id));
                        // Asked by name, because one name of a thing can be found
                        // without the claim that another belongs to it as well.
                        let facts = consequences(store.state(), &less).unwrap();
                        let still = facts.unwrap_or_default().iter().any(|fact| {
                            found.denied == fact.denied
                                && asked.contains(&format!(" {} ", fact.property))
                                && found
                                    .values
                                    .get("x")
                                    .is_none_or(|x| *x == Value::Thing(fact.subject.clone()))
                                && found.values.get("y").is_none_or(|y| *y == fact.value)
                        });
                        let named = found.values.len() == 2;
                        assert!(
                            !(named && still),
                            "round {round}: {found:?} does not need {id} in {support:?}\n{text}"
                        );
                        lessened += 1;
                    }
                }
            }
        }
    }
    assert!(checked > 5000 && lessened > 1000, "{checked} {lessened}");
}
