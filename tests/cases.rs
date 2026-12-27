//! The ten acceptance cases. Expected answers are written out by hand from the
//! case descriptions in `knowledge/core-model.md`.

use std::collections::BTreeSet;

use ivory_kleio::cases::{self, SCHOLAR_A, SCHOLAR_B, lsd};
use ivory_kleio::kernel::*;
use ivory_kleio::values::amount::{Amount, RATE, Rate, Refusal, compare, total};
use ivory_kleio::values::identity::{Identity, same};
use ivory_kleio::values::term::{Classification, Term, classify};
use ivory_kleio::values::time::{Calendar, Order, Possibility, Span, falls_in, order};
use ivory_kleio::values::transmission::attestation;
use ivory_kleio::values::{Absence, Gap, Value};
use num_rational::Ratio;

fn database() -> Store<Value> {
    let mut store = Store::in_memory();
    for case in cases::all() {
        let title = case.title;
        store
            .commit(title, case.records)
            .unwrap_or_else(|error| panic!("{title}: {error}"));
    }
    store
}

fn open(store: &Store<Value>) -> View<'_, Value> {
    View::new(store.state(), &Perspective::Open)
}

fn ids(list: &[&str]) -> Support {
    list.iter().map(|id| (*id).into()).collect()
}

fn entity(id: &str) -> Subject {
    Subject::entity(id)
}

fn decision(id: &str, verdict: Verdict, agent: &str) -> Record<Value> {
    Record::Decision(Decision {
        interpretation: id.into(),
        verdict,
        agent: agent.into(),
        decided_on: "2026-12-27".into(),
        grounds: "test".into(),
    })
}

fn in_year(view: &View<'_, Value>, event: &str, year: i32) -> Possibility {
    let period = Span::years(year, year);
    let found = falls_in(view, &entity(event), "date", &period, Calendar::Julian).unwrap();
    assert_eq!(found.len(), 1);
    found[0].value.clone()
}

#[test]
fn dating_keeps_alternatives_spans_and_estimates_apart() {
    let store = database();
    let view = open(&store);
    assert_eq!(in_year(&view, "cloth-sale", 1480), Possibility::Certain);
    assert_eq!(in_year(&view, "cloth-sale", 1481), Possibility::Excluded);
    // "1700 or 1710" rules out 1705, "between 1700 and 1710" does not.
    assert_eq!(in_year(&view, "loan", 1700), Possibility::Possible);
    assert_eq!(in_year(&view, "loan", 1705), Possibility::Excluded);
    assert_eq!(in_year(&view, "loan", 1710), Possibility::Possible);
    assert_eq!(in_year(&view, "journey", 1705), Possibility::Possible);
    assert_eq!(in_year(&view, "fire", 1698), Possibility::Possible);
    assert_eq!(in_year(&view, "fire", 1706), Possibility::Excluded);
}

#[test]
fn dates_of_two_calendars_are_compared_as_days() {
    let mut store = database();
    // 20 February 1699 Julian is 2 March Gregorian, so the arrival on the 25th
    // came first although its number is higher.
    let ask = |store: &Store<Value>| {
        order(
            &open(store),
            (&entity("departure"), "date"),
            (&entity("arrival"), "date"),
        )
    };
    let found = ask(&store);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].value, Order::After);
    assert_eq!(
        found[0].supports,
        [ids(&[
            "r-old-style",
            "r-new-style",
            "r-ledger-day",
            "r-envoy-day"
        ])]
    );
    // Without a known calendar there is no order, and no calendar is guessed.
    store
        .commit(
            "",
            vec![decision("r-old-style", Verdict::Withdraw, SCHOLAR_A)],
        )
        .unwrap();
    assert_eq!(
        ask(&store)[0].value,
        Order::Unknown(Gap::NoCalendar("old-style".into()))
    );
}

const DESCRIBED: [&str; 4] = [
    "haxall-described",
    "inglis-described",
    "dunlop-described",
    "caldwell-described",
];
const COLUMNS: [&str; 4] = [
    "haxall-columns",
    "inglis-columns",
    "dunlop-columns",
    "caldwell-columns",
];

fn dollars(store: &Store<Value>, entries: &[&str]) -> Vec<(Ratio<i64>, usize)> {
    let subjects: Vec<_> = entries.iter().map(|id| entity(id)).collect();
    total(&open(store), &subjects, "amount", &"dollar".into())
        .unwrap()
        .into_iter()
        .map(|finding| (finding.value.quantity, finding.value.missing.len()))
        .collect()
}

fn shillings(pounds: i64, shillings: i64, pence: Ratio<i64>, rate: i64) -> Ratio<i64> {
    lsd(pounds, shillings, pence) / rate
}

fn n(value: i64) -> Ratio<i64> {
    Ratio::from_integer(value)
}

#[test]
fn money_is_added_only_across_a_stated_rate() {
    let store = database();
    // The page itself records 321.4.3 for the columns.
    assert_eq!(
        dollars(&store, &COLUMNS),
        [(shillings(321, 4, n(3), 10), 0)]
    );
    assert_eq!(
        dollars(&store, &DESCRIBED),
        [(shillings(192, 14, Ratio::new(13, 2), 6), 0)]
    );
    assert_eq!(
        dollars(&store, &["balance"]),
        [(shillings(48, 2, n(9), 6), 0)]
    );
}

#[test]
fn one_sum_written_in_two_units_is_not_added_twice() {
    let store = database();
    let both: Vec<_> = DESCRIBED
        .iter()
        .chain(&COLUMNS)
        .map(|id| entity(id))
        .collect();
    let refusal = total(&open(&store), &both, "amount", &"dollar".into()).unwrap_err();
    assert_eq!(
        refusal,
        Refusal::SameThingTwice {
            first: entity("haxall-described"),
            second: entity("haxall-columns"),
            identity: Identity {
                affirmed: vec![ids(&["haxall-once"])],
                denied: vec![],
            },
        }
    );
}

#[test]
fn exclusive_readings_of_an_amount_give_separate_totals() {
    let mut store = database();
    let (written, slip) = (shillings(198, 4, n(0), 10), shillings(198, 14, n(0), 10));
    assert_eq!(
        dollars(&store, &["tobacco-described"]),
        [(shillings(119, 4, n(4), 6), 0)]
    );
    assert_eq!(
        dollars(&store, &["tobacco-columns"]),
        [(written, 0), (slip, 0)]
    );
    store
        .commit("", vec![decision("as-slip", Verdict::Adopt, SCHOLAR_A)])
        .unwrap();
    // Adopting one reading does not remove the other from the open view.
    assert_eq!(dollars(&store, &["tobacco-columns"]).len(), 2);
}

#[test]
fn withdrawing_the_ditto_reading_leaves_a_visibly_incomplete_total() {
    let mut store = database();
    let affected = store.state().dependents(&"ditto".into());
    assert_eq!(
        affected,
        ids(&["inglis-unit", "dunlop-unit", "caldwell-unit"])
    );
    store
        .commit("", vec![decision("ditto", Verdict::Withdraw, SCHOLAR_A)])
        .unwrap();
    let subjects = DESCRIBED.map(entity);
    let found = total(&open(&store), &subjects, "amount", &"dollar".into()).unwrap();
    let missing: Vec<_> = subjects[1..]
        .iter()
        .map(|id| (id.clone(), Gap::NoUnit))
        .collect();
    assert_eq!(
        found[0].value.missing, missing,
        "the figures are still on the page"
    );
    let haxall = shillings(67, 14, Ratio::new(21, 2), 6);
    assert_eq!(dollars(&store, &DESCRIBED), [(haxall, 3)]);
    assert_eq!(
        dollars(&store, &COLUMNS),
        [(shillings(321, 4, n(3), 10), 0)]
    );
    assert_eq!(
        dollars(&store, &["balance"]),
        [(shillings(48, 2, n(9), 6), 0)]
    );
}

#[test]
fn another_rate_changes_only_what_depends_on_it() {
    let mut store = database();
    let rate = Value::Rate(Rate {
        count: n(8),
        base: "dollar".into(),
    });
    let records = cases::Reading::new("vcy-rate-8", Subject::context("vcy"), RATE, rate)
        .from(&["t-mark"])
        .instead_of("vcy-rate")
        .because("Counterfactual of the case description.");
    store.commit("", records.into()).unwrap();
    assert_eq!(
        dollars(&store, &DESCRIBED),
        [(shillings(192, 14, Ratio::new(13, 2), 8), 0)]
    );
    assert_eq!(
        dollars(&store, &["balance"]),
        [(shillings(48, 2, n(9), 8), 0)]
    );
    assert_eq!(
        dollars(&store, &COLUMNS),
        [(shillings(321, 4, n(3), 10), 0)]
    );
    // The two records of one sum now disagree, and that is visible.
    let view = open(&store);
    let (left, right) = (entity("haxall-described"), entity("haxall-columns"));
    let found = compare(
        &view,
        (&left, "amount"),
        (&right, "amount"),
        &"dollar".into(),
    )
    .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(
        found[0].value.left,
        Ok(shillings(67, 14, Ratio::new(21, 2), 8))
    );
    assert_eq!(found[0].value.right, Ok(shillings(112, 18, n(1), 10)));
    // The earlier answer can still be asked for.
    let before = store.at(store.revision() - 1).unwrap();
    let view = View::new(&before, &Perspective::Open);
    let old = total(&view, &[entity("balance")], "amount", &"dollar".into()).unwrap();
    assert_eq!(old[0].value.quantity, shillings(48, 2, n(9), 6));
}

#[test]
fn an_amount_without_an_established_unit_enters_no_sum() {
    let mut store = database();
    let amount = Value::Amount(Amount {
        quantity: n(5),
        unit: None,
    });
    let records = cases::Reading::new("bare", entity("bare"), "amount", amount)
        .from(&["t-balance"])
        .because("test");
    store.commit("", records.into()).unwrap();
    let found = total(
        &open(&store),
        &[entity("bare"), entity("balance")],
        "amount",
        &"dollar".into(),
    )
    .unwrap();
    assert_eq!(found[0].value.missing, [(entity("bare"), Gap::NoUnit)]);
    assert_eq!(found[0].value.included, BTreeSet::from([entity("balance")]));
}

#[test]
fn identity_stays_disputed_until_a_perspective_is_chosen() {
    let mut store = database();
    let (hans, johannes) = (entity("hans-weber"), entity("johannes-weber"));
    let found = same(&open(&store), &hans, &johannes);
    assert_eq!(found.affirmed, [ids(&["one-weber"])]);
    assert_eq!(found.denied, [ids(&["two-webers"])]);
    // Both positions cannot support one conclusion.
    assert!(!open(&store).consistent(&ids(&["one-weber", "two-webers"])));
    // A sum over both men is refused, and the refusal shows both positions.
    let refusal = total(
        &open(&store),
        &[hans.clone(), johannes.clone()],
        "amount",
        &"vcy".into(),
    );
    assert!(matches!(
        refusal,
        Err(Refusal::SameThingTwice { identity, .. }) if identity == found
    ));

    let records = vec![
        decision("one-weber", Verdict::Adopt, SCHOLAR_A),
        decision("two-webers", Verdict::Adopt, SCHOLAR_B),
    ];
    store.commit("", records).unwrap();
    for (scholar, affirmed, denied) in [(SCHOLAR_A, 1, 0), (SCHOLAR_B, 0, 1)] {
        let view = View::new(store.state(), &Perspective::AdoptedBy(scholar.into()));
        let found = same(&view, &hans, &johannes);
        assert_eq!(
            (found.affirmed.len(), found.denied.len()),
            (affirmed, denied)
        );
    }
}

#[test]
fn contradicting_sources_are_both_returned_with_their_evidence() {
    let store = database();
    let view = open(&store);
    let found = view.claims(&entity("johann-meier"), "described as");
    let evidence: Vec<_> = found
        .iter()
        .map(|f| view.evidence(&f.supports[0]))
        .collect();
    assert_eq!(found.len(), 2);
    assert_eq!(
        evidence,
        [
            BTreeSet::from(["t-honourable".into()]),
            BTreeSet::from(["t-quarrelsome".into()])
        ]
    );
}

#[test]
fn reasons_for_absence_stay_apart_from_an_empty_database() {
    let store = database();
    let view = open(&store);
    let born = |subject: &str| {
        let period = Span::years(1600, 1700);
        falls_in(&view, &entity(subject), "born", &period, Calendar::Julian).unwrap()[0].clone()
    };
    for (subject, reason) in [
        ("johann-meier", Absence::Destroyed),
        ("clara-meier", Absence::Illegible),
        ("anna-berger", Absence::NotRecorded),
        ("weavers-guild", Absence::NotApplicable),
    ] {
        let found = born(subject);
        assert_eq!(found.value, Possibility::Unknown(Gap::Absent(reason)));
        assert!(
            !found.supports[0].is_empty(),
            "the reason itself has evidence"
        );
    }
    let unknown = born("nobody");
    assert_eq!(unknown.value, Possibility::Unknown(Gap::NoStatement));
    assert!(unknown.supports[0].is_empty());
}

#[test]
fn a_term_is_translated_only_where_the_mapping_holds() {
    let store = database();
    let view = open(&store);
    let ask = |person: &str| -> Vec<_> {
        classify(&view, &entity(person), "occupation", &"words-today".into())
            .into_iter()
            .map(|finding| finding.value)
            .collect()
    };
    let today = |term| Classification::Term(Term::new(term, "words-today"));
    // The Fugger household lies in Augsburg, for which the mapping was made.
    assert_eq!(ask("hans-fugger"), [today("merchant"), today("banker")]);
    assert_eq!(
        ask("lübeck-trader"),
        [Classification::Unmapped(Term::new(
            "Kaufmann",
            "words-1480"
        ))]
    );
}

#[test]
fn copies_of_one_original_count_as_one_witness() {
    let mut store = database();
    let ask = |store: &Store<Value>| {
        let large = Value::Text("large".into());
        attestation(&open(store), &entity("market-fire"), "extent", &large)
    };
    let found = ask(&store);
    let related: BTreeSet<SourceId> = BTreeSet::from(["ms-a".into(), "ms-b".into()]);
    assert_eq!(found.groups.len(), 2);
    assert!(found.groups.contains(&related));
    assert_eq!(found.support, ids(&["a-from-x", "b-from-x"]));
    store
        .commit("", vec![decision("b-from-x", Verdict::Withdraw, SCHOLAR_A)])
        .unwrap();
    assert_eq!(ask(&store).groups.len(), 3);
}

#[test]
fn a_material_feature_is_evidence_like_wording() {
    let store = database();
    let view = open(&store);
    let ask = |year| {
        let period = Span::years(year, year + 9);
        falls_in(
            &view,
            &Subject::source("ms-b"),
            "written",
            &period,
            Calendar::Julian,
        )
        .unwrap()
    };
    assert_eq!(ask(1420)[0].value, Possibility::Possible);
    assert_eq!(ask(1430)[0].value, Possibility::Excluded);
    let traces = view.evidence(&ask(1420)[0].supports[0]);
    assert!(traces.contains(&"t-watermark".into()));
    let mark = store.state().trace(&"t-watermark".into()).unwrap();
    assert!(matches!(mark.content, Content::Feature(_)));
}

#[test]
fn conclusions_are_never_combined_across_exclusive_hypotheses() {
    let store = database();
    let view = open(&store);
    let peter = entity("peter-meier");
    let grandfathers = view.claims(&peter, "maternal grandfather");
    assert_eq!(grandfathers.len(), 2);
    let mut pairs = Vec::new();
    for mother in view.claims(&peter, "mother") {
        for grandfather in &grandfathers {
            if view
                .join(&mother.supports[0], &grandfather.supports[0])
                .is_some()
            {
                pairs.push((mother.value.value.clone(), grandfather.value.value.clone()));
            }
        }
    }
    let person = |id: &str| Value::Entity(id.into());
    assert_eq!(
        pairs,
        [
            (person("anna-berger"), person("jörg-berger")),
            (person("anna-koch"), person("veit-koch"))
        ]
    );
}

#[test]
fn a_new_find_overturns_the_date_and_what_was_built_on_it() {
    let mut store = database();
    let before = store.revision();
    assert_eq!(
        store.state().dependents(&"death-1702".into()),
        ids(&["workshop-closed"])
    );
    store.commit("", cases::new_find().records).unwrap();
    let view = open(&store);
    let died = view.claims(&entity("johann-meier"), "died");
    assert_eq!(died.len(), 1);
    assert_eq!(died[0].supports, [ids(&["death-after-1705"])]);
    assert_eq!(
        view.unusable(&"death-1702".into()),
        Some(&Unusable::SupersededBy("death-after-1705".into()))
    );
    assert_eq!(
        view.unusable(&"workshop-closed".into()),
        Some(&Unusable::PremiseUnusable("death-1702".into()))
    );
    let old = store.at(before).unwrap();
    let view = View::new(&old, &Perspective::Open);
    assert_eq!(view.claims(&entity("workshop"), "closed").len(), 1);
}
