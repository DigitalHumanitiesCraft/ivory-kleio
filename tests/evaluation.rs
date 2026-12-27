//! Compares answers with a second, deliberately simple evaluation for many small
//! random collections of records.

use std::collections::{BTreeMap, BTreeSet};

use ivory_kleio::answer::{Pick, ask, consequences};
use ivory_kleio::record::{Condition, Id};
use ivory_kleio::script;
use ivory_kleio::store::Store;
use ivory_kleio::text::parse_question;
use ivory_kleio::value::Value;
use ivory_kleio::view::{Perspective, View};

const NAMES: [&str; 4] = ["a", "b", "c", "d"];
const PROPERTIES: [&str; 3] = ["p", "q", "r"];

/// A linear congruential generator, so that every run tests the same records.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % sides
    }

    fn one<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.roll(of.len())]
    }
}

type Fact = (String, String, String, bool);

#[derive(Clone)]
enum Content {
    Fact(Fact),
    /// `?x first ?y, ?y second ?z` leads to `?x third ?z`, or to its denial.
    Chain([&'static str; 3], bool),
    Same(&'static str, &'static str),
}

struct Sample {
    contents: Vec<(Vec<usize>, Content)>,
    choices: Vec<(Vec<usize>, bool)>,
}

impl Sample {
    fn random(dice: &mut Dice) -> Self {
        let count = 4 + dice.roll(6);
        let contents = (0..count)
            .map(|at| {
                let premises = if at > 0 && dice.roll(4) == 0 {
                    vec![dice.roll(at)]
                } else {
                    vec![]
                };
                let content = match dice.roll(10) {
                    0..=1 => Content::Chain(
                        [
                            dice.one(&PROPERTIES),
                            dice.one(&PROPERTIES),
                            dice.one(&PROPERTIES),
                        ],
                        dice.roll(5) == 0,
                    ),
                    2 => Content::Same(dice.one(&NAMES[..2]), dice.one(&NAMES[2..])),
                    _ => Content::Fact((
                        dice.one(&NAMES).into(),
                        dice.one(&PROPERTIES).into(),
                        dice.one(&NAMES).into(),
                        dice.roll(6) == 0,
                    )),
                };
                (premises, content)
            })
            .collect();
        let choices = (0..dice.roll(3))
            .map(|_| {
                let first = dice.roll(count);
                let second = (first + 1 + dice.roll(count - 1)) % count;
                (vec![first, second], dice.roll(2) == 0)
            })
            .collect();
        Self { contents, choices }
    }

    fn script(&self) -> String {
        let mut text = String::from(
            "on 2026-12-27\nagent A person \"A\"\nsource S synthetic \"S\"\n  t \"1\" wording \"w\"\n",
        );
        for (at, (premises, content)) in self.contents.iter().enumerate() {
            let given: Vec<String> = premises
                .iter()
                .map(|premise| format!("R{premise}"))
                .collect();
            let given = if given.is_empty() {
                String::new()
            } else {
                format!(" given {}", given.join(", "))
            };
            let claim = match content {
                Content::Fact((a, p, b, denied)) => {
                    format!("{}{a} {p} {b}", if *denied { "not " } else { "" })
                }
                Content::Chain([p, q, r], denied) => {
                    format!(
                        "{}?x {r} ?z if ?x {p} ?y, ?y {q} ?z",
                        if *denied { "not " } else { "" }
                    )
                }
                Content::Same(a, b) => format!("{a} is {b}"),
            };
            text += &format!("claim R{at} by A from t{given} because \"g\"\n  {claim}\n");
        }
        // Every name and property is mentioned, so that no question is refused.
        text += "claim Names by A from t because \"g\"\n";
        for name in NAMES {
            text += &format!("  {name} named {name}\n");
        }
        for property in PROPERTIES {
            text += &format!("  x {property} y\n");
        }
        for (at, (members, exhaustive)) in self.choices.iter().enumerate() {
            let kind = if *exhaustive { "one" } else { "at most one" };
            text += &format!(
                "choice C{at} by A {kind} of R{}, R{} because \"g\"\n",
                members[0], members[1]
            );
        }
        text + "commit \"all\"\n"
    }

    fn falls(&self, at: usize, dropped: &BTreeSet<usize>) -> bool {
        dropped.contains(&at)
            || self.contents[at]
                .0
                .iter()
                .any(|premise| self.falls(*premise, dropped))
    }

    /// Every combination that can hold together, with the picks that lead to it.
    fn combinations(&self) -> Vec<(BTreeSet<Pick>, BTreeSet<usize>)> {
        let mut all: Vec<Vec<Option<usize>>> = vec![vec![]];
        for (members, _) in &self.choices {
            let picks = [Some(members[0]), Some(members[1]), None];
            all = all
                .iter()
                .flat_map(|before| picks.map(|pick| [&before[..], &[pick]].concat()))
                .collect();
        }
        let id = |at: &usize| Id::from(format!("R{at}").as_str());
        let mut found = Vec::new();
        for picks in all {
            let dropped: BTreeSet<usize> = self
                .choices
                .iter()
                .zip(&picks)
                .flat_map(|((members, _), pick)| {
                    members.iter().filter(move |member| Some(**member) != *pick)
                })
                .copied()
                .collect();
            let fits = self
                .choices
                .iter()
                .zip(&picks)
                .all(|((members, exhaustive), pick)| match pick {
                    Some(member) => !self.falls(*member, &dropped),
                    None => {
                        !exhaustive
                            || members.iter().all(|member| {
                                self.contents[*member]
                                    .0
                                    .iter()
                                    .any(|premise| self.falls(*premise, &dropped))
                            })
                    }
                });
            if fits {
                let named =
                    self.choices
                        .iter()
                        .zip(&picks)
                        .map(|((members, _), pick)| match pick {
                            Some(member) => Pick::Member(id(member)),
                            None => Pick::Neither(members.iter().map(id).collect()),
                        });
                let active = (0..self.contents.len())
                    .filter(|at| !self.falls(*at, &dropped))
                    .collect();
                found.push((named.collect(), active));
            }
        }
        found
    }

    /// All facts that follow, with one name for each thing, or `None` if they
    /// contradict each other.
    fn facts(
        &self,
        active: &BTreeSet<usize>,
    ) -> (BTreeMap<&'static str, &'static str>, Option<BTreeSet<Fact>>) {
        let mut one: BTreeMap<&str, &str> = NAMES.map(|name| (name, name)).into();
        for _ in 0..NAMES.len() {
            for at in active {
                if let Content::Same(a, b) = self.contents[*at].1 {
                    let least = one[a].min(one[b]);
                    let (x, y) = (one[a], one[b]);
                    for name in one.values_mut().filter(|name| **name == x || **name == y) {
                        *name = least;
                    }
                }
            }
        }
        let mut facts: BTreeSet<Fact> = active
            .iter()
            .filter_map(|at| match &self.contents[*at].1 {
                Content::Fact((a, p, b, denied)) => Some((
                    one[a.as_str()].into(),
                    p.clone(),
                    one[b.as_str()].into(),
                    *denied,
                )),
                _ => None,
            })
            .collect();
        loop {
            let mut next = facts.clone();
            for at in active {
                let Content::Chain([p, q, r], denied) = &self.contents[*at].1 else {
                    continue;
                };
                for (x, first, y, _) in facts.iter().filter(|fact| !fact.3) {
                    for (from, second, z, _) in facts.iter().filter(|fact| !fact.3) {
                        if first == p && second == q && y == from {
                            next.insert((x.clone(), r.to_string(), z.clone(), *denied));
                        }
                    }
                }
            }
            if next == facts {
                break;
            }
            facts = next;
        }
        let clash = facts.iter().any(|(a, p, b, denied)| {
            !denied && facts.contains(&(a.clone(), p.clone(), b.clone(), true))
        });
        (one, (!clash).then_some(facts))
    }
}

/// A combination that is consistent as a whole must give the same answer in both
/// evaluations, although the kernel looks only at what matters for the question.
#[test]
fn answers_agree_with_a_simple_evaluation_of_everything() {
    let mut dice = Dice(20_261_227);
    let (mut compared, mut contradictions, mut divided) = (0, 0, 0);
    for round in 0..1500 {
        let sample = Sample::random(&mut dice);
        let text = sample.script();
        let mut store = Store::in_memory();
        script::parse(&text).unwrap().store(&mut store).unwrap();
        let view = View::new(store.state(), &Perspective::Open);
        for property in PROPERTIES {
            let answer = ask(
                &view,
                &parse_question(&format!("find ?x, ?y where ?x {property} ?y")).unwrap(),
            )
            .unwrap();
            divided += usize::from(answer.outcomes.len() > 1);
            for (picks, active) in sample.combinations() {
                let (one, Some(facts)) = sample.facts(&active) else {
                    contradictions += 1;
                    continue;
                };
                let outcome = answer.outcomes.iter().find(|outcome| {
                    outcome
                        .combinations
                        .iter()
                        .any(|part| part.is_subset(&picks))
                });
                let Some(outcome) = outcome else {
                    panic!("round {round}, {property}: {picks:?} is missing\n{text}\n{answer:?}");
                };
                let found: BTreeSet<Fact> = outcome
                    .found
                    .iter()
                    .filter_map(|(found, _)| {
                        let name = |name: &str| match &found.values[name] {
                            Value::Thing(id) => one.get(id.as_str()).map(|one| one.to_string()),
                            other => panic!("{other:?}"),
                        };
                        Some((name("x")?, property.to_string(), name("y")?, found.denied))
                    })
                    .collect();
                let expected: BTreeSet<Fact> = facts
                    .into_iter()
                    .filter(|fact| fact.1 == property)
                    .collect();
                assert_eq!(
                    found, expected,
                    "round {round}, {property}, {picks:?}\n{text}"
                );
                compared += 1;
            }
        }
    }
    // The samples have to contain what they are meant to test.
    assert!(
        compared > 1000 && contradictions > 100 && divided > 100,
        "{compared} {contradictions} {divided}"
    );
}

/// Every explanation is sufficient, and nothing in it is superfluous.
#[test]
fn explanations_are_sufficient_and_minimal() {
    let mut dice = Dice(42);
    let mut checked = 0;
    for round in 0..400 {
        let sample = Sample::random(&mut dice);
        let text = sample.script();
        let mut store = Store::in_memory();
        script::parse(&text).unwrap().store(&mut store).unwrap();
        let view = View::new(store.state(), &Perspective::Open);
        for property in PROPERTIES {
            let question = parse_question(&format!("find ?x, ?y where ?x {property} ?y")).unwrap();
            assert!(matches!(question.conditions[0], Condition::Stated { .. }));
            for (found, reasons) in ask(&view, &question)
                .unwrap()
                .outcomes
                .iter()
                .flat_map(|outcome| &outcome.found)
            {
                for support in reasons.supports() {
                    let follows = |active: &BTreeSet<Id>| {
                        let facts = consequences(store.state(), active)
                            .unwrap()
                            .unwrap_or_default();
                        facts.iter().any(|fact| {
                            Value::Thing(fact.subject.clone()) == found.values["x"]
                                && fact.property == property
                                && fact.value == found.values["y"]
                                && fact.denied == found.denied
                        })
                    };
                    assert!(
                        follows(support),
                        "round {round}: {support:?} is not enough for {found:?}\n{text}"
                    );
                    for id in support {
                        let mut less = support.clone();
                        less.retain(|other| !store.state().closure(other).contains(id));
                        assert!(
                            !follows(&less),
                            "round {round}: {found:?} does not need {id} in {support:?}\n{text}"
                        );
                    }
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 1000, "{checked}");
}
