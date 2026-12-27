//! Compares every search with a plain pass over all records, at every revision.

use std::fs;
use std::path::Path;

use super::*;
use crate::script;
use crate::state::State;
use crate::store::Store;

#[path = "../../tests/mixed/mod.rs"]
mod mixed;

/// Everything a collection says, read from the records without an index.
struct Plain<'a> {
    records: Vec<&'a Record>,
}

impl Plain<'_> {
    fn claims(&self) -> Vec<(Place, &Claim)> {
        let mut found = Vec::new();
        for record in &self.records {
            if let Record::Interpretation(one) = record {
                let claims = one.claims.iter().enumerate();
                found.extend(claims.map(|(at, claim)| ((one.id.clone(), at), claim)));
            }
        }
        found
    }

    fn places(&self, fits: impl Fn(&Claim) -> bool) -> Vec<Place> {
        let claims = self.claims().into_iter();
        let found = claims.filter(|(_, claim)| fits(claim));
        found.map(|(place, _)| place).collect()
    }

    /// Each interpretation once, also if several of its claims fit.
    fn ids(&self, fits: impl Fn(&Claim) -> bool) -> Vec<Id> {
        let places = self.places(fits).into_iter();
        let mut ids: Vec<Id> = places.map(|(id, _)| id).collect();
        ids.dedup();
        ids
    }

    fn uses(&self, id: &Id) -> Vec<Use> {
        let (mut releases, mut decisions) = (0, 0);
        let mut found = Vec::new();
        for record in &self.records {
            match record {
                Record::Trace(one) if one.source == *id => found.push(Use::Trace(one.id.clone())),
                Record::Interpretation(one)
                    if one.traces.contains(id)
                        || one.premises.contains(id)
                        || one.supersedes.as_ref() == Some(id) =>
                {
                    found.push(Use::Interpretation(one.id.clone()));
                }
                Record::Alternatives(one) if one.members.contains(id) => {
                    found.push(Use::Alternatives(one.id.clone()));
                }
                Record::Release(one) => {
                    if one.alternatives == *id {
                        found.push(Use::Release(releases));
                    }
                    releases += 1;
                }
                Record::Decision(one) => {
                    if one.about == *id {
                        found.push(Use::Decision(decisions));
                    }
                    decisions += 1;
                }
                _ => {}
            }
        }
        found
    }

    fn dated(&self, style: &Id) -> Vec<Place> {
        let is = |value: &Value| matches!(value, Value::Dates { style: one, .. } if one == style);
        let mut found = Vec::new();
        for record in &self.records {
            match record {
                Record::Reported { id, statement } if is(&statement.value) => {
                    found.push((id.clone(), 0));
                }
                Record::Interpretation(one) => {
                    for (at, claim) in one.claims.iter().enumerate() {
                        let mut dated = false;
                        match claim {
                            Claim::Statement(one) => dated = is(&one.value),
                            Claim::Rule(rule) => rule.terms(&mut |term| {
                                dated |= matches!(term, Term::Fixed(value) if is(value));
                            }),
                            _ => {}
                        }
                        if dated {
                            found.push((one.id.clone(), at));
                        }
                    }
                }
                _ => {}
            }
        }
        found
    }
}

/// The properties in conditions, read from how the conditions are written, so that the
/// expectation does not come from the index.
fn looked_at(conditions: &[Condition]) -> Vec<&str> {
    let mut found = Vec::new();
    let mut open: Vec<&Condition> = conditions.iter().collect();
    while let Some(one) = open.pop() {
        if let Condition::Stated { property, .. } | Condition::Sum { property, .. } = one {
            found.push(property.as_str());
        }
        if let Condition::Count { of, .. } | Condition::Sum { of, .. } = one {
            open.extend(of);
        }
    }
    found
}

fn measures(conditions: &[Condition]) -> bool {
    conditions.iter().any(|one| match one {
        Condition::Stated { value, .. } => matches!(value, Expression::InUnit(..)),
        Condition::Count { of, .. } | Condition::Sum { of, .. } => measures(of),
        _ => false,
    })
}

fn fits(wanted: &Pattern, one: &Statement) -> bool {
    (wanted.property.as_ref()).is_none_or(|property| *property == one.property)
        && wanted.denied.is_none_or(|denied| denied == one.denied)
        && (wanted.subject.as_ref()).is_none_or(|subject| *subject == one.subject)
        && (wanted.value.as_ref()).is_none_or(|value| {
            matches!(value, Value::Thing(_) | Value::Text(_)) && *value == one.value
        })
}

/// Every pattern in which each part is one that occurs, another one or left open.
fn patterns(claims: &[(Place, &Claim)]) -> BTreeSet<Pattern> {
    let mut found = BTreeSet::from([Pattern::default()]);
    for (_, claim) in claims {
        let Claim::Statement(one) = claim else {
            continue;
        };
        for parts in 0..16 {
            let has = |part: usize| parts & 1 << part != 0;
            found.insert(Pattern {
                property: has(0).then(|| one.property.clone()),
                denied: has(1).then_some(one.denied),
                subject: has(2).then(|| one.subject.clone()),
                value: has(3).then(|| one.value.clone()),
            });
            found.insert(Pattern {
                property: has(0).then(|| one.property.clone()),
                denied: Some(has(1)),
                subject: Some("nobody".into()),
                value: None,
            });
        }
    }
    found
}

/// Compares everything and returns how many places were found.
fn compare(state: &State, plain: &Plain) -> usize {
    let index = state.index();
    let claims = plain.claims();
    let mut found = 0;
    for wanted in patterns(&claims) {
        let mut searched = state.statements(&wanted);
        searched.sort();
        let mut passed =
            plain.places(|claim| matches!(claim, Claim::Statement(one) if fits(&wanted, one)));
        passed.sort();
        assert_eq!(searched, passed, "{wanted:?}");
        found += passed.len();
    }

    let mut properties = BTreeSet::from(["unknown".to_string()]);
    let mut names = BTreeSet::from(["nobody".to_string()]);
    let mut name = |value: &Value| {
        if let Value::Thing(id) = value {
            names.insert(id.to_string());
        }
    };
    for record in &plain.records {
        let statement = match record {
            Record::Reported { statement, .. } => statement,
            _ => continue,
        };
        name(&Value::Thing(statement.subject.clone()));
        name(&Value::Thing(statement.property.as_str().into()));
        name(&statement.value);
        for one in REPORTS {
            name(&Value::Thing(one.into()));
        }
    }
    for (_, claim) in &claims {
        let mut term = |term: &Term| {
            if let Term::Fixed(value) = term {
                name(value);
            }
        };
        match claim {
            Claim::Statement(one) => {
                properties.insert(one.property.clone());
                term(&Term::Fixed(Value::Thing(one.subject.clone())));
                term(&Term::Fixed(one.value.clone()));
            }
            Claim::Rule(rule) => {
                properties.insert(rule.property.clone());
                properties.extend(looked_at(&rule.conditions).into_iter().map(String::from));
                rule.terms(&mut |one| term(one));
            }
            Claim::Single(property) => {
                properties.insert(property.clone());
            }
            Claim::Complete {
                subject,
                property,
                value,
            } => {
                properties.insert(property.clone());
                term(subject);
                term(value);
            }
            Claim::Distinct(things) => {
                let things = things.iter().cloned();
                things.for_each(|id| term(&Term::Fixed(Value::Thing(id))));
            }
            Claim::Disjoint(_) => {}
        }
    }
    let absent = |claim: &Claim, property: &str| {
        let mut absent = false;
        let mut look = |value: &Value| absent |= *value == Value::Absent(Absence::NotApplicable);
        match claim {
            Claim::Statement(one) if one.property == property => look(&one.value),
            Claim::Rule(rule) if rule.property == property => rule.terms(&mut |term| {
                if let Term::Fixed(value) = term {
                    look(value);
                }
            }),
            _ => {}
        }
        absent
    };
    let measures = |claim: &Claim| matches!(claim, Claim::Rule(rule) if measures(&rule.conditions));
    assert_eq!(index.measuring(), plain.places(measures));
    for name in names.iter().map(|name| Id::from(name.as_str())) {
        let named = |claim: &Claim| {
            let mut named = false;
            if let Claim::Rule(rule) = claim {
                rule.terms(&mut |term| named |= *term == Term::Fixed(Value::Thing(name.clone())));
            }
            named
        };
        assert_eq!(index.naming(&name), plain.places(named), "{name}");
    }
    // A report that something does not apply can be contradicted.
    let reported_none = plain.records.iter().any(|record| {
        matches!(record, Record::Reported { statement, .. }
            if statement.value == Value::Absent(Absence::NotApplicable))
    });
    if reported_none {
        properties.insert(REPORTS[2].into());
    }
    for property in &properties {
        let of = property.as_str();
        let reported_none = reported_none && of == REPORTS[2];
        for denied in [false, true] {
            let concludes = |claim: &Claim| matches!(claim, Claim::Rule(one) if one.property == of && one.denied == denied);
            assert_eq!(index.rules_for(of, denied), plain.places(concludes));
        }
        let uses = |claim: &Claim| matches!(claim, Claim::Rule(one) if looked_at(&one.conditions).contains(&of));
        assert_eq!(index.rules_about(of), plain.places(uses));
        let single = |claim: &Claim| matches!(claim, Claim::Single(one) if one == of);
        assert_eq!(index.single(of), plain.ids(single));
        let complete =
            |claim: &Claim| matches!(claim, Claim::Complete { property, .. } if property == of);
        assert_eq!(index.complete(of), plain.ids(complete));
        let mentioned = reported_none
            || claims.iter().any(|(_, claim)| {
                uses(claim)
                    || single(claim)
                    || complete(claim)
                    || matches!(claim, Claim::Statement(one) if one.property == of)
                    || matches!(claim, Claim::Rule(one) if one.property == of)
            });
        assert_eq!(index.has_property(of), mentioned, "{of}");
        assert_eq!(index.properties().any(|one| one == of), mentioned, "{of}");
        let denies = |claim: &Claim| match claim {
            Claim::Statement(one) => one.property == of && one.denied,
            Claim::Rule(one) => one.property == of && one.denied,
            _ => false,
        };
        let disputable = reported_none
            || claims
                .iter()
                .any(|(_, one)| single(one) || denies(one) || absent(one, of));
        assert_eq!(
            index.disputable(of),
            mentioned && (of == IS || disputable),
            "{of}"
        );
    }
    names.extend(
        properties
            .iter()
            .filter(|one| index.has_property(one))
            .cloned(),
    );
    for name in index.names.iter().chain(&names).chain(&properties) {
        assert_eq!(
            index.mentions(name),
            name == IS || (names.contains(name) && name != "nobody"),
            "{name}"
        );
        let id = Id::from(name.as_str());
        let distinct = |claim: &Claim| matches!(claim, Claim::Distinct(all) if all.contains(&id));
        assert_eq!(index.distinct(&id), plain.ids(distinct));
        assert!(
            plain
                .ids(distinct)
                .iter()
                .all(|one| index.all_distinct().any(|all| all == one))
        );
    }
    for record in &plain.records {
        let id = match record {
            Record::Source(one) => &one.id,
            Record::Trace(one) => &one.id,
            Record::Agent(one) => &one.id,
            Record::Interpretation(one) => &one.id,
            Record::Alternatives(one) => &one.id,
            Record::Reported { id, .. } => id,
            Record::Context(one) => {
                let disjoint =
                    |claim: &Claim| matches!(claim, Claim::Disjoint(all) if all.contains(&one.id));
                assert_eq!(index.disjoint(&one.id), plain.ids(disjoint));
                assert_eq!(index.dated(&one.id), plain.dated(&one.id));
                &one.id
            }
            Record::Release(_) | Record::Decision(_) => continue,
        };
        assert_eq!(state.uses(id), plain.uses(id), "{id}");
        found += plain.uses(id).len();
    }
    found
}

fn compare_all(text: &str) -> usize {
    let script = script::parse(text).unwrap();
    let mut store = Store::in_memory();
    let mut found = 0;
    for (note, records) in &script.commits {
        // The kernel refuses some random commits. Nothing may remain of them.
        let _ = store.commit(note, records.clone());
        let plain = Plain {
            records: (store.commits().iter())
                .flat_map(|commit| &commit.records)
                .collect(),
        };
        found += compare(store.state(), &plain);
        let again = store.at(store.revision()).unwrap();
        assert!(*store.state().index() == *again.index(), "after {note}");
    }
    found
}

#[test]
fn a_search_finds_what_a_plain_pass_finds_in_the_cases() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("cases");
    let mut found = 0;
    for file in fs::read_dir(folder).unwrap() {
        let file = file.unwrap().path();
        if file.extension().is_some_and(|end| end == "ivory") {
            found += compare_all(&fs::read_to_string(file).unwrap());
        }
    }
    assert!(found > 1000, "{found}");
}

#[test]
fn a_search_finds_what_a_plain_pass_finds_in_random_collections() {
    let mut mixed = mixed::Mixed::new(5_000_011);
    let mut found = 0;
    for _ in 0..60 {
        mixed.begin();
        let commits: String = (0..3).map(|_| mixed.commits()).collect();
        found += compare_all(&commits);
        // The generator also serves the comparison of answers.
        let _ = (mixed.question(), mixed.view());
    }
    assert!(found > 1000, "{found}");
}
