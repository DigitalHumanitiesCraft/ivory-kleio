//! Rules of the kernel, checked with the smallest value kind that exists. That
//! the kernel compiles and works with it shows that it knows no historical type.

use std::collections::BTreeSet;

use ivory_kleio::kernel::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Mark(u8);

impl ValueKind for Mark {
    fn validate(&self) -> Result<(), String> {
        if self.0 == 0 {
            Err("zero".into())
        } else {
            Ok(())
        }
    }
}

type R = Record<Mark>;

fn ids(list: &[&str]) -> Support {
    list.iter().map(|id| (*id).into()).collect()
}

fn statement(id: &str, value: u8) -> Statement<Mark> {
    Statement {
        id: id.into(),
        subject: Subject::entity("thing"),
        property: "mark".into(),
        value: Mark(value),
        denied: false,
        within: BTreeSet::new(),
    }
}

fn reading(id: &str, premises: &[&str]) -> Interpretation {
    Interpretation {
        id: id.into(),
        statement: id.into(),
        traces: BTreeSet::from(["trace".into()]),
        premises: ids(premises),
        agent: "person".into(),
        made_on: "2026-12-27".into(),
        grounds: "test".into(),
        supersedes: None,
    }
}

fn pair(id: &str, value: u8, premises: &[&str]) -> [R; 2] {
    [
        Record::Statement(statement(id, value)),
        Record::Interpretation(reading(id, premises)),
    ]
}

fn decide(id: &str, verdict: Verdict, agent: &str) -> R {
    Record::Decision(Decision {
        interpretation: id.into(),
        verdict,
        agent: agent.into(),
        decided_on: "2026-12-27".into(),
        grounds: "test".into(),
    })
}

fn exclude(members: &[&str]) -> R {
    Record::Exclusion(Exclusion {
        id: "x".into(),
        members: ids(members),
        agent: "person".into(),
        grounds: "test".into(),
    })
}

fn base() -> Store<Mark> {
    let agent = |id: &str, kind| {
        Record::Agent(Agent {
            id: id.into(),
            kind,
            name: id.into(),
        })
    };
    let context = |id: &str, wider: Option<&str>| {
        Record::Context(Context {
            id: id.into(),
            label: id.into(),
            part_of: wider.map(Into::into),
        })
    };
    let mut store = Store::in_memory();
    store
        .commit(
            "base",
            vec![
                agent("person", AgentKind::Person),
                agent("colleague", AgentKind::Person),
                agent("machine", AgentKind::Machine),
                context("land", None),
                context("town", Some("land")),
                Record::Source(Source {
                    id: "source".into(),
                    title: "Source".into(),
                    origin: Origin::Synthetic,
                }),
                Record::Trace(Trace {
                    id: "trace".into(),
                    source: "source".into(),
                    locator: "1".into(),
                    content: Content::Wording("  as written \n".into()),
                }),
            ],
        )
        .unwrap();
    store
}

fn with(records: impl IntoIterator<Item = R>) -> Store<Mark> {
    let mut store = base();
    store.commit("test", records.into_iter().collect()).unwrap();
    store
}

fn rejected(records: Vec<R>) -> Invalid {
    let mut store = base();
    let before = store.state().clone();
    let Err(StoreError::Rejected { reason, .. }) = store.commit("test", records) else {
        panic!("the commit should have been rejected");
    };
    assert_eq!(*store.state(), before, "a rejected commit changes nothing");
    assert_eq!(store.revision(), 1);
    reason
}

fn open(store: &Store<Mark>) -> View<'_, Mark> {
    View::new(store.state(), &Perspective::Open)
}

#[test]
fn wording_is_kept_exactly() {
    let store = base();
    let trace = store.state().trace(&"trace".into()).unwrap();
    assert_eq!(trace.content, Content::Wording("  as written \n".into()));
}

#[test]
fn records_must_be_complete_and_connected() {
    let mut ungrounded = reading("a", &[]);
    ungrounded.traces.clear();
    let mut bad_date = reading("a", &[]);
    bad_date.made_on = "2026-13-01".into();
    let mut silent = reading("a", &[]);
    silent.grounds = " ".into();
    let mut nowhere = statement("a", 1);
    nowhere.within = BTreeSet::from(["moon".into()]);
    let a = || Record::Statement(statement("a", 1));

    assert_eq!(
        rejected(vec![a(), Record::Interpretation(ungrounded)]),
        Invalid::Ungrounded { id: "a".into() }
    );
    assert_eq!(
        rejected(vec![a(), Record::Interpretation(bad_date)]),
        Invalid::Date {
            text: "2026-13-01".into()
        }
    );
    assert_eq!(
        rejected(vec![a(), Record::Interpretation(silent)]),
        Invalid::Blank { what: "grounds" }
    );
    assert_eq!(
        rejected(vec![a(), a()]),
        Invalid::Duplicate {
            kind: "statement",
            id: "a".into()
        }
    );
    assert_eq!(
        rejected(vec![Record::Statement(nowhere)]),
        Invalid::Unknown {
            kind: "context",
            id: "moon".into()
        }
    );
    assert_eq!(
        rejected(vec![Record::Statement(statement("a", 0))]),
        Invalid::Value {
            statement: "a".into(),
            reason: "zero".into()
        }
    );
    // References point backwards only, so premises can never form a circle.
    let late = pair("a", 1, &["b"])
        .into_iter()
        .chain(pair("b", 2, &[]))
        .collect();
    assert_eq!(
        rejected(late),
        Invalid::Unknown {
            kind: "interpretation",
            id: "b".into()
        }
    );
    let small = pair("a", 1, &[])
        .into_iter()
        .chain([exclude(&["a"])])
        .collect();
    assert_eq!(rejected(small), Invalid::ExclusionTooSmall);
}

fn by(agent: &str, id: &str, value: u8) -> [R; 2] {
    let interpretation = Interpretation {
        agent: agent.into(),
        ..reading(id, &[])
    };
    [
        Record::Statement(statement(id, value)),
        Record::Interpretation(interpretation),
    ]
}

#[test]
fn a_machine_can_propose_but_not_judge() {
    for verdict in [Verdict::Adopt, Verdict::Reject] {
        let mut records: Vec<_> = by("machine", "a", 1).into();
        records.push(decide("a", verdict, "machine"));
        assert_eq!(
            rejected(records),
            Invalid::MachineVerdict {
                agent: "machine".into()
            }
        );
    }
}

/// Withdrawing and replacing change the open view. A person can release any
/// exclusion, which another test limits to their own view.
#[test]
fn nobody_can_end_what_another_person_put_forward() {
    let release = |agent: &str| {
        Record::Release(Release {
            exclusion: "x".into(),
            agent: agent.into(),
            grounds: "test".into(),
        })
    };
    for (author, agent, allowed) in [
        ("person", "person", true),
        ("machine", "machine", true),
        ("machine", "person", true),
        ("person", "machine", false),
        ("person", "colleague", false),
    ] {
        let first = || -> Vec<R> { by(author, "a", 1).into() };
        let mut withdrawal = first();
        withdrawal.push(decide("a", Verdict::Withdraw, agent));

        let mut replacement = first();
        let mut later = reading("b", &[]);
        later.agent = agent.into();
        later.supersedes = Some("a".into());
        replacement.extend([
            Record::Statement(statement("b", 2)),
            Record::Interpretation(later),
        ]);

        let mut released = first();
        released.extend(by(author, "b", 2));
        let R::Exclusion(mut exclusion) = exclude(&["a", "b"]) else {
            unreachable!()
        };
        exclusion.agent = author.into();
        released.extend([Record::Exclusion(exclusion), release(agent)]);

        let releasable = allowed || agent == "colleague";
        for (records, allowed) in [
            (withdrawal, allowed),
            (replacement, allowed),
            (released, releasable),
        ] {
            if allowed {
                with(records);
            } else {
                assert_eq!(
                    rejected(records),
                    Invalid::NotTheirs {
                        agent: agent.into()
                    }
                );
            }
        }
    }
}

#[test]
fn a_released_exclusion_no_longer_separates() {
    let mut records: Vec<_> = pair("a", 1, &[])
        .into_iter()
        .chain(pair("b", 2, &[]))
        .collect();
    records.push(exclude(&["a", "b"]));
    let mut store = with(records);
    assert!(!open(&store).consistent(&ids(&["a", "b"])));
    let release = Release {
        exclusion: "x".into(),
        agent: "person".into(),
        grounds: "test".into(),
    };
    store.commit("", vec![Record::Release(release)]).unwrap();
    assert!(open(&store).consistent(&ids(&["a", "b"])));
}

#[test]
fn withdrawal_reaches_everything_built_on_an_interpretation() {
    let records = [
        pair("a", 1, &[]),
        pair("b", 2, &["a"]),
        pair("c", 3, &["b"]),
        pair("d", 4, &[]),
    ];
    let mut store = with(records.into_iter().flatten());
    assert_eq!(store.state().dependents(&"a".into()), ids(&["b", "c"]));
    assert_eq!(store.state().closure(&"c".into()), ids(&["a", "b", "c"]));
    store
        .commit("", vec![decide("a", Verdict::Withdraw, "person")])
        .unwrap();
    let view = open(&store);
    assert_eq!(
        view.unusable(&"c".into()),
        Some(&Unusable::PremiseUnusable("b".into()))
    );
    assert_eq!(view.unusable(&"d".into()), None);
    assert_eq!(view.claims(&Subject::entity("thing"), "mark").len(), 1);
}

#[test]
fn withdrawing_a_replacement_restores_what_it_replaced() {
    let mut replacement = reading("b", &[]);
    replacement.supersedes = Some("a".into());
    let mut records: Vec<_> = pair("a", 1, &[]).into();
    records.extend([
        Record::Statement(statement("b", 2)),
        Record::Interpretation(replacement),
    ]);
    let mut store = with(records);
    assert_eq!(
        open(&store).unusable(&"a".into()),
        Some(&Unusable::SupersededBy("b".into()))
    );
    store
        .commit("", vec![decide("b", Verdict::Withdraw, "person")])
        .unwrap();
    assert_eq!(open(&store).unusable(&"a".into()), None);
}

#[test]
fn only_the_same_matter_can_be_superseded_and_not_ones_own_premise() {
    let mut elsewhere = statement("b", 2);
    elsewhere.property = "colour".into();
    let mut replacement = reading("b", &[]);
    replacement.supersedes = Some("a".into());
    let expected = Invalid::Supersession { id: "b".into() };
    let mut records: Vec<_> = pair("a", 1, &[]).into();
    records.extend([
        Record::Statement(elsewhere),
        Record::Interpretation(replacement.clone()),
    ]);
    assert_eq!(rejected(records), expected);

    replacement.premises = ids(&["a"]);
    let mut records: Vec<_> = pair("a", 1, &[]).into();
    records.extend([
        Record::Statement(statement("b", 2)),
        Record::Interpretation(replacement),
    ]);
    assert_eq!(rejected(records), expected);
}

#[test]
fn a_perspective_contains_only_what_its_agent_adopted_last() {
    let records = [pair("a", 1, &[]), pair("b", 2, &["a"])];
    let mut store = with(records.into_iter().flatten());
    let usable = |store: &Store<Mark>| {
        let view = View::new(store.state(), &Perspective::AdoptedBy("person".into()));
        ["a", "b"].map(|id| view.unusable(&id.into()).is_none())
    };
    assert_eq!(usable(&store), [false, false]);
    store
        .commit("", vec![decide("b", Verdict::Adopt, "person")])
        .unwrap();
    assert_eq!(
        usable(&store),
        [false, false],
        "a premise has to be adopted as well"
    );
    store
        .commit("", vec![decide("a", Verdict::Adopt, "person")])
        .unwrap();
    assert_eq!(usable(&store), [true, true]);
    store
        .commit("", vec![decide("a", Verdict::Reject, "person")])
        .unwrap();
    assert_eq!(usable(&store), [false, false]);
    // Rejection is one agent's judgement and leaves the open view alone.
    assert_eq!(open(&store).unusable(&"a".into()), None);
}

#[test]
fn an_interpretation_built_on_exclusive_ones_is_unusable() {
    let mut records: Vec<_> = [
        pair("a", 1, &[]),
        pair("b", 2, &[]),
        pair("c", 3, &["a", "b"]),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert_eq!(open(&with(records.clone())).unusable(&"c".into()), None);
    records.push(exclude(&["a", "b"]));
    assert_eq!(
        open(&with(records)).unusable(&"c".into()),
        Some(&Unusable::Contradictory)
    );
}

#[test]
fn a_denial_contradicts_only_where_it_applies() {
    let build = |claimed: Option<&str>, denied: Option<&str>| {
        let mut claim = statement("a", 1);
        claim.within = claimed.into_iter().map(Into::into).collect();
        let mut denial = statement("b", 1);
        denial.denied = true;
        denial.within = denied.into_iter().map(Into::into).collect();
        let store = with([
            Record::Statement(claim),
            Record::Interpretation(reading("a", &[])),
            Record::Statement(denial),
            Record::Interpretation(reading("b", &[])),
        ]);
        open(&store).consistent(&ids(&["a", "b"]))
    };
    assert!(!build(None, None));
    assert!(
        !build(Some("town"), Some("land")),
        "denied for the land, so also for the town"
    );
    assert!(
        build(Some("land"), Some("town")),
        "an exception for the town leaves the rest"
    );
}

#[test]
fn equal_values_keep_every_independent_support() {
    let found = group([
        ('x', ids(&["a", "b"])),
        ('y', ids(&["d"])),
        ('x', ids(&["a"])),
        ('x', ids(&["c"])),
        ('x', ids(&["a", "c"])),
    ]);
    assert_eq!(
        found,
        [
            Finding {
                value: 'x',
                supports: vec![ids(&["a"]), ids(&["c"])]
            },
            Finding {
                value: 'y',
                supports: vec![ids(&["d"])]
            },
        ]
    );
}

/// Every graph of three premises links and every exclusion among four
/// interpretations is compared with a reference that works on bit masks.
#[test]
fn usability_agrees_with_a_reference_for_all_small_graphs() {
    const NAMES: [&str; 4] = ["a", "b", "c", "d"];
    const EDGES: [(usize, usize); 6] = [(1, 0), (2, 0), (2, 1), (3, 0), (3, 1), (3, 2)];
    let mut checked = 0;
    for edges in 0_u8..64 {
        let mut premises = [0_u8; 4];
        for (bit, (from, to)) in EDGES.iter().enumerate() {
            premises[*from] |= (edges >> bit & 1) << to;
        }
        let mut closure = [0_u8; 4];
        for at in 0..4 {
            closure[at] = 1 << at;
            for before in 0..at {
                if premises[at] >> before & 1 == 1 {
                    closure[at] |= closure[before];
                }
            }
        }
        let graph: Vec<R> = (0..4)
            .flat_map(|at| {
                let links: Vec<_> = (0..at)
                    .filter(|to| premises[at] >> to & 1 == 1)
                    .map(|to| NAMES[to])
                    .collect();
                pair(NAMES[at], at as u8 + 1, &links)
            })
            .collect();
        let pairs = (0..4).flat_map(|left| (left + 1..4).map(move |right| (left, right)));
        for (left, right) in pairs {
            if closure[right] >> left & 1 == 1 {
                let mut records = graph.clone();
                records.push(exclude(&[NAMES[left], NAMES[right]]));
                assert_eq!(
                    rejected(records),
                    Invalid::ExclusionOfPremise { id: "x".into() }
                );
                continue;
            }
            for (withdrawn, name) in NAMES.iter().enumerate() {
                let mut records = graph.clone();
                records.push(exclude(&[NAMES[left], NAMES[right]]));
                records.push(decide(name, Verdict::Withdraw, "person"));
                let store = with(records);
                let view = open(&store);
                let excluded = 1 << left | 1 << right;
                for at in 0..4 {
                    let expected =
                        closure[at] >> withdrawn & 1 == 0 && closure[at] & excluded != excluded;
                    let usable = view.unusable(&NAMES[at].into()).is_none();
                    assert_eq!(
                        usable, expected,
                        "edges {edges:06b}, {left}-{right}, {withdrawn}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0);
}

fn replacing(id: &str, value: u8, old: &str, premises: &[&str]) -> [R; 2] {
    let interpretation = Interpretation {
        supersedes: Some(old.into()),
        ..reading(id, premises)
    };
    [
        Record::Statement(statement(id, value)),
        Record::Interpretation(interpretation),
    ]
}

#[test]
fn of_a_chain_of_replacements_only_the_last_holds() {
    let mut store = with(
        [
            pair("a", 1, &[]),
            replacing("b", 2, "a", &[]),
            replacing("c", 3, "b", &[]),
        ]
        .into_iter()
        .flatten(),
    );
    let usable = |store: &Store<Mark>| {
        let view = open(store);
        ["a", "b", "c"].map(|id| view.unusable(&id.into()).is_none())
    };
    assert_eq!(usable(&store), [false, false, true]);
    store
        .commit("", vec![decide("b", Verdict::Withdraw, "person")])
        .unwrap();
    assert_eq!(usable(&store), [false, false, true]);
    store
        .commit("", vec![decide("c", Verdict::Withdraw, "person")])
        .unwrap();
    assert_eq!(usable(&store), [true, false, false]);
}

#[test]
fn a_replacement_that_falls_with_its_premise_still_replaces() {
    let mut store = with(
        [
            pair("p", 9, &[]),
            pair("a", 1, &[]),
            replacing("b", 2, "a", &["p"]),
        ]
        .into_iter()
        .flatten(),
    );
    store
        .commit("", vec![decide("p", Verdict::Withdraw, "person")])
        .unwrap();
    let view = open(&store);
    assert_eq!(
        view.unusable(&"b".into()),
        Some(&Unusable::PremiseUnusable("p".into()))
    );
    assert_eq!(
        view.unusable(&"a".into()),
        Some(&Unusable::SupersededBy("b".into()))
    );
}

#[test]
fn what_an_agent_adopted_stays_when_the_author_gives_it_up() {
    let records = [
        pair("a", 1, &[]),
        replacing("b", 2, "a", &[]),
        pair("c", 3, &[]),
    ];
    let mut records: Vec<_> = records.into_iter().flatten().collect();
    records.extend([
        decide("a", Verdict::Adopt, "colleague"),
        decide("c", Verdict::Adopt, "colleague"),
        decide("c", Verdict::Withdraw, "person"),
    ]);
    let store = with(records);
    let view = View::new(store.state(), &Perspective::AdoptedBy("colleague".into()));
    for id in ["a", "c"] {
        assert_eq!(view.unusable(&id.into()), None);
        assert!(open(&store).unusable(&id.into()).is_some());
    }
}

#[test]
fn an_exclusion_cannot_be_aimed_at_a_premise() {
    let mut records: Vec<_> = [pair("a", 1, &[]), pair("b", 2, &["a"])]
        .into_iter()
        .flatten()
        .collect();
    records.push(exclude(&["a", "b"]));
    assert_eq!(
        rejected(records),
        Invalid::ExclusionOfPremise { id: "x".into() }
    );
}

#[test]
fn another_person_can_set_an_exclusion_aside_only_for_themselves() {
    let mut records: Vec<_> = [pair("a", 1, &[]), pair("b", 2, &[])]
        .into_iter()
        .flatten()
        .collect();
    records.push(exclude(&["a", "b"]));
    records.push(Record::Release(Release {
        exclusion: "x".into(),
        agent: "colleague".into(),
        grounds: "test".into(),
    }));
    let store = with(records);
    let both = ids(&["a", "b"]);
    let holds = |perspective| View::new(store.state(), &perspective).consistent(&both);
    assert!(!holds(Perspective::Open));
    assert!(!holds(Perspective::AdoptedBy("person".into())));
    assert!(holds(Perspective::AdoptedBy("colleague".into())));
}

#[test]
fn a_replacement_is_excluded_in_place_of_what_it_replaces() {
    let build = |value| {
        let records = [pair("a", 1, &[]), pair("b", 2, &[])];
        let mut records: Vec<_> = records.into_iter().flatten().collect();
        records.push(exclude(&["a", "b"]));
        records.extend(replacing("c", value, "a", &[]));
        open(&with(records)).consistent(&ids(&["b", "c"]))
    };
    assert!(
        !build(3),
        "a corrected reading is still an alternative to b"
    );
    assert!(build(2), "a reading that now agrees with b is none");
}

#[test]
fn claims_keep_the_contexts_they_are_limited_to() {
    let mut records = Vec::new();
    for (id, place) in [("a", "town"), ("b", "land")] {
        let mut limited = statement(id, 1);
        limited.within = BTreeSet::from([place.into()]);
        records.extend([
            Record::Statement(limited),
            Record::Interpretation(reading(id, &[])),
        ]);
    }
    let store = with(records);
    let found = open(&store).claims(&Subject::entity("thing"), "mark");
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].value.within, BTreeSet::from(["town".into()]));
}
