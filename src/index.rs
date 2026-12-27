//! Finds records without reading all of them.
//!
//! Everything here is derived from the records and grows with them. It never decides
//! what counts in a view, so a search also finds what has been withdrawn.

use std::collections::{BTreeMap, BTreeSet};

use crate::evaluate::{CALENDAR, IS, REPORTS, YEAR_BEGINS};
use crate::record::*;
use crate::value::{Absence, Value};

#[cfg(test)]
mod tests;

/// A claim, named by its interpretation and its place in it.
pub type Place = (Id, usize);

/// What uses a record, in the order in which it was recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Use {
    /// A trace of this source.
    Trace(Id),
    /// It rests on the trace or the premise, or replaces the interpretation.
    Interpretation(Id),
    /// The interpretation is a member.
    Alternatives(Id),
    /// Positions in the lists of releases and decisions, which have no id.
    Release(usize),
    Decision(usize),
}

/// Which statements are looked for. What is `None` can be anything.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Pattern {
    pub property: Option<String>,
    pub denied: Option<bool>,
    pub subject: Option<Id>,
    /// A thing or a text. Nothing is found by a number or a date, because these can
    /// be uncertain or written in another way.
    pub value: Option<Value>,
}

/// Lists by whether the statement is a denial.
type Sides<T> = [T; 2];

#[derive(Clone, Debug, Default, PartialEq)]
struct OfProperty {
    subjects: Sides<BTreeMap<Id, Vec<Place>>>,
    /// Only things and texts. Numbers can contradict each other, so nobody may leave
    /// one out because of its value.
    values: Sides<BTreeMap<Value, Vec<Place>>>,
    /// Rules that conclude the property.
    concluded: Sides<Vec<Place>>,
    /// Rules with a condition about it.
    used: Vec<Place>,
    single: Vec<Id>,
    complete: Vec<Id>,
    /// Somebody says that it does not apply to something.
    inapplicable: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Index {
    /// Every name that a statement, a rule or a question can mean.
    names: BTreeSet<String>,
    properties: BTreeMap<String, OfProperty>,
    distinct: BTreeMap<Id, Vec<Id>>,
    disjoint: BTreeMap<Id, Vec<Id>>,
    /// Statements, reported ones included, and rules with a date in this style.
    dated: BTreeMap<Id, Vec<Place>>,
    uses: BTreeMap<Id, Vec<Use>>,
    /// Rules that look for amounts in a unit.
    measuring: Vec<Place>,
    /// Rules that name a thing themselves.
    naming: BTreeMap<Id, Vec<Place>>,
}

impl Index {
    pub(crate) fn add(&mut self, interpretation: &Interpretation) {
        let id = &interpretation.id;
        let grounds = interpretation.traces.iter().chain(&interpretation.premises);
        for used in grounds.chain(&interpretation.supersedes) {
            self.used_by(used, Use::Interpretation(id.clone()));
        }
        for (at, claim) in interpretation.claims.iter().enumerate() {
            let place = (id.clone(), at);
            match claim {
                Claim::Statement(statement) => self.add_statement(statement, place),
                Claim::Rule(rule) => self.add_rule(rule, place),
                Claim::Single(property) => add(&mut self.property(property).single, id.clone()),
                Claim::Distinct(things) => {
                    for thing in things {
                        self.names.insert(thing.to_string());
                        push(&mut self.distinct, thing, id.clone());
                    }
                }
                Claim::Disjoint(contexts) => {
                    for context in contexts {
                        push(&mut self.disjoint, context, id.clone());
                    }
                }
                Claim::Complete {
                    subject,
                    property,
                    value,
                } => {
                    self.name_term(subject);
                    self.name_term(value);
                    add(&mut self.property(property).complete, id.clone());
                }
            }
        }
    }

    pub(crate) fn used_by(&mut self, id: &Id, by: Use) {
        push(&mut self.uses, id, by);
    }

    pub(crate) fn add_reported(&mut self, id: &Id, statement: &Statement) {
        if let Value::Dates { style, .. } = &statement.value {
            push(&mut self.dated, style, (id.clone(), 0));
        }
        self.name_statement(statement);
        self.names.extend(REPORTS.map(String::from));
        if statement.value == NOT_APPLICABLE {
            // Whoever claims that something else was reported contradicts this.
            self.property(REPORTS[2]).inapplicable = true;
        }
    }

    fn add_statement(&mut self, statement: &Statement, place: Place) {
        self.name_statement(statement);
        let side = usize::from(statement.denied);
        if let Value::Dates { style, .. } = &statement.value {
            push(&mut self.dated, style, place.clone());
        }
        let found = self.property(&statement.property);
        push(&mut found.subjects[side], &statement.subject, place.clone());
        match &statement.value {
            Value::Thing(_) | Value::Text(_) => {
                push(&mut found.values[side], &statement.value, place);
            }
            value => found.inapplicable |= *value == NOT_APPLICABLE,
        }
    }

    fn add_rule(&mut self, rule: &Rule, place: Place) {
        self.names.extend(names(&rule.conditions));
        let mut inapplicable = false;
        rule.terms(&mut |term| {
            self.name_term(term);
            if let Term::Fixed(value) = term {
                inapplicable |= *value == NOT_APPLICABLE;
                match value {
                    Value::Dates { style, .. } => push(&mut self.dated, style, place.clone()),
                    Value::Thing(id) => push(&mut self.naming, id, place.clone()),
                    _ => {}
                }
            }
        });
        units_of(&rule.conditions, &mut |_| {
            add(&mut self.measuring, place.clone());
        });
        let found = self.property(&rule.property);
        found.concluded[usize::from(rule.denied)].push(place.clone());
        found.inapplicable |= inapplicable;
        for property in needed(&rule.conditions) {
            self.property(property).used.push(place.clone());
        }
    }

    fn property(&mut self, property: &str) -> &mut OfProperty {
        if !self.properties.contains_key(property) {
            self.names.insert(property.into());
            self.properties
                .insert(property.into(), OfProperty::default());
        }
        self.properties.get_mut(property).expect("it was added")
    }

    fn name_statement(&mut self, statement: &Statement) {
        self.names.insert(statement.subject.to_string());
        self.names.insert(statement.property.clone());
        self.name_value(&statement.value);
    }

    fn name_value(&mut self, value: &Value) {
        if let Value::Thing(id) = value {
            self.names.insert(id.to_string());
        }
    }

    fn name_term(&mut self, term: &Term) {
        if let Term::Fixed(value) = term {
            self.name_value(value);
        }
    }

    /// Whether a statement or a rule uses this name, or every record can be asked
    /// about it.
    pub(crate) fn mentions(&self, name: &str) -> bool {
        name == IS || self.names.contains(name)
    }

    /// The statements that fit a pattern, each once.
    pub(crate) fn statements(
        &self,
        wanted: &Pattern,
        value_of: impl Fn(&Place) -> Option<Value>,
    ) -> Vec<Place> {
        let mut found = Vec::new();
        if wanted.value.as_ref().is_some_and(|value| !value.is_name()) {
            return found;
        }
        let properties: Vec<&OfProperty> = match &wanted.property {
            Some(property) => self.properties.get(property).into_iter().collect(),
            None => self.properties.values().collect(),
        };
        let denied = [false, true].into_iter();
        let sides: Vec<usize> = denied
            .filter(|side| wanted.denied.is_none_or(|denied| denied == *side))
            .map(usize::from)
            .collect();
        for (of_property, side) in properties
            .into_iter()
            .flat_map(|one| sides.iter().map(move |side| (one, *side)))
        {
            let subjects = &of_property.subjects[side];
            let values = &of_property.values[side];
            match (&wanted.subject, &wanted.value) {
                (None, None) => found.extend(subjects.values().flatten().cloned()),
                (None, Some(value)) => {
                    found.extend(values.get(value).into_iter().flatten().cloned())
                }
                (Some(subject), value) => {
                    let about = subjects.get(subject).into_iter().flatten();
                    let fits = |place: &&Place| value.is_none() || value_of(place) == *value;
                    found.extend(about.filter(fits).cloned());
                }
            }
        }
        found
    }

    pub(crate) fn rules_for(&self, property: &str, denied: bool) -> &[Place] {
        self.list(property, |found| &found.concluded[usize::from(denied)])
    }

    pub(crate) fn rules_about(&self, property: &str) -> &[Place] {
        self.list(property, |found| &found.used)
    }

    pub(crate) fn single(&self, property: &str) -> &[Id] {
        self.list(property, |found| &found.single)
    }

    pub(crate) fn complete(&self, property: &str) -> &[Id] {
        self.list(property, |found| &found.complete)
    }

    /// Claims that this is another thing than others.
    pub(crate) fn distinct(&self, thing: &Id) -> &[Id] {
        self.distinct.get(thing).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn all_distinct(&self) -> impl Iterator<Item = &Id> {
        self.distinct.values().flatten()
    }

    /// Claims that this context overlaps with none of some others.
    pub(crate) fn disjoint(&self, context: &Id) -> &[Id] {
        self.disjoint.get(context).map_or(&[], Vec::as_slice)
    }

    /// Statements, reported ones included, and rules with a date in this style.
    pub(crate) fn dated(&self, style: &Id) -> &[Place] {
        self.dated.get(style).map_or(&[], Vec::as_slice)
    }

    /// Rules that name this thing themselves.
    pub(crate) fn naming(&self, thing: &Id) -> &[Place] {
        self.naming.get(thing).map_or(&[], Vec::as_slice)
    }

    /// Rules that look for amounts in a unit.
    pub(crate) fn measuring(&self) -> &[Place] {
        &self.measuring
    }

    pub(crate) fn uses(&self, id: &Id) -> &[Use] {
        self.uses.get(id).map_or(&[], Vec::as_slice)
    }

    pub(crate) fn has_property(&self, property: &str) -> bool {
        self.properties.contains_key(property)
    }

    /// Whether two statements about this property can contradict each other.
    pub(crate) fn disputable(&self, property: &str) -> bool {
        self.properties.get(property).is_some_and(|found| {
            property == IS
                || !found.single.is_empty()
                || found.inapplicable
                || !found.subjects[1].is_empty()
                || !found.concluded[1].is_empty()
        })
    }

    pub(crate) fn properties(&self) -> impl Iterator<Item = &String> {
        self.properties.keys()
    }

    fn list<T>(&self, property: &str, which: impl Fn(&OfProperty) -> &Vec<T>) -> &[T] {
        self.properties
            .get(property)
            .map_or(&[], |found| which(found))
    }
}

/// Dates are read with the help of these.
pub(crate) const STYLE: [&str; 2] = [CALENDAR, YEAR_BEGINS];

const NOT_APPLICABLE: Value = Value::Absent(Absence::NotApplicable);

fn push<K: Clone + Ord, T: PartialEq>(lists: &mut BTreeMap<K, Vec<T>>, key: &K, item: T) {
    match lists.get_mut(key) {
        Some(list) => add(list, item),
        None => {
            lists.insert(key.clone(), vec![item]);
        }
    }
}

/// One record can fit in two ways and is listed once.
fn add<T: PartialEq>(list: &mut Vec<T>, item: T) {
    if list.last() != Some(&item) {
        list.push(item);
    }
}

/// The properties that conditions look at.
pub(crate) fn needed(conditions: &[Condition]) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    for condition in conditions {
        match condition {
            Condition::Stated { property, .. } => {
                found.insert(property.as_str());
            }
            Condition::Count { of, .. } => found.extend(needed(of)),
            Condition::Sum { property, of, .. } => {
                found.insert(property.as_str());
                found.extend(needed(of));
            }
            Condition::Compared(..) | Condition::Named(..) => {}
        }
    }
    found
}

/// The names and properties that conditions mention.
pub(crate) fn names(conditions: &[Condition]) -> BTreeSet<String> {
    let mut found: BTreeSet<String> = needed(conditions).into_iter().map(String::from).collect();
    terms_of(conditions, &mut |term| {
        if let Term::Fixed(Value::Thing(id)) = term {
            found.insert(id.to_string());
        }
    });
    found
}
