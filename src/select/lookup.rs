//! Looks things up in the indexes and selects what is found.

use super::*;

impl<'a> Search<'a> {
    /// Looks something up without accepting it.
    pub(super) fn look(
        &mut self,
        property: &'a str,
        denied: bool,
        subject: Option<&Id>,
        value: Option<Key>,
    ) {
        self.push_want(property, denied, subject, value, false);
    }

    pub(super) fn push_want(
        &mut self,
        property: &'a str,
        denied: bool,
        subject: Option<&Id>,
        value: Option<Key>,
        accepts: bool,
    ) {
        let spot = Spot {
            property,
            denied,
            subject: subject.map(|id| self.lead(id)),
            value: value.map(|key| self.lead_key(&key)),
        };
        if self.wanted.get(&spot).is_none_or(|known| accepts && !known) {
            self.queue.push(Step::Want(spot, accepts));
        }
    }

    pub(super) fn note(&mut self, spot: &Spot<'a>) {
        let value = spot.value.as_ref().and_then(Key::thing);
        for id in spot.subject.iter().chain(value) {
            self.spots
                .entry(id.clone())
                .or_default()
                .insert(spot.clone());
        }
    }

    /// Selects everything that states or concludes what is looked for.
    pub(super) fn want(&mut self, spot: Spot<'a>, accepts: bool) {
        // The name that stands for others can have changed.
        let spot = Spot {
            subject: spot.subject.as_ref().map(|id| self.lead(id)),
            value: spot.value.as_ref().map(|key| self.lead_key(key)),
            ..spot
        };
        if self
            .wanted
            .get(&spot)
            .is_some_and(|known| *known || !accepts)
        {
            return;
        }
        self.wanted.insert(spot.clone(), accepts);
        self.note(&spot);
        self.load(&spot, None, accepts);
        if accepts && !self.index.single(spot.property).is_empty() {
            let facts = self.found.get(&spot).cloned().unwrap_or_default();
            self.queue.extend(facts.into_iter().map(Step::Check));
        }
        for place in self.index.rules_for(spot.property, spot.denied) {
            self.pick(&place.0, accepts);
            let Some(rule) = self.rule(place) else {
                continue;
            };
            let mut row = Row::new();
            if let (Term::Variable(name), Some(id)) = (&rule.subject, &spot.subject) {
                row.insert(name, Key::Thing(id.clone()));
            }
            match (&rule.value, &spot.value) {
                (Expression::Term(Term::Variable(name)), Some(key)) => {
                    row.insert(name, key.clone());
                }
                // What is calculated is neither a thing nor a text.
                (Expression::Apply(..) | Expression::InUnit(..), Some(_)) => continue,
                _ => {}
            }
            self.ask_rule(place, row, accepts);
        }
        for id in self.index.single(spot.property) {
            self.pick(id, accepts);
        }
    }

    /// Selects the statements at a spot. If some names have just turned out to belong
    /// to it, only those with one of them are new.
    pub(super) fn load(&mut self, spot: &Spot<'a>, only: Option<&[Id]>, accepts: bool) {
        let Spot {
            property,
            denied,
            subject,
            value,
        } = spot;
        let subjects: Vec<Option<Id>> = match subject {
            Some(id) => self.names(id).into_iter().map(Some).collect(),
            None => vec![None],
        };
        let values: Vec<Option<Value>> = match value {
            Some(Key::Thing(id)) => {
                let names = self.names(id).into_iter();
                names.map(|id| Some(Value::Thing(id))).collect()
            }
            Some(Key::Text(text)) => vec![Some(Value::Text(text.clone()))],
            _ => vec![None],
        };
        let is_new =
            |id: Option<&Id>| only.is_none_or(|only| id.is_some_and(|id| only.contains(id)));
        for name in &subjects {
            for value in &values {
                let thing = match value {
                    Some(Value::Thing(id)) => Some(id),
                    _ => None,
                };
                if !is_new(name.as_ref()) && !is_new(thing) {
                    continue;
                }
                let pattern = Pattern {
                    property: Some((*property).into()),
                    denied: Some(*denied),
                    subject: name.clone(),
                    value: value.clone(),
                };
                for (id, _) in self.state.statements(&pattern) {
                    self.steps += 1;
                    self.pick(&id, accepts);
                }
                if let Some(probes) = &mut self.probes {
                    probes.insert(pattern);
                }
            }
        }
        if REPORTS.contains(property) && !denied {
            self.want_reported(subject.as_ref());
        }
        if !denied {
            return;
        }
        if *property == IS && self.asks_what_differs {
            self.want_what_differs(subject.as_ref(), value.as_ref(), accepts);
        }
        for id in self.index.complete(property) {
            let claims = &self.interpretation(id).claims;
            let covers = claims.iter().any(|claim| {
                matches!(claim, Claim::Complete { subject: covered, property: of, .. }
                if of == property && match (covered, subject) {
                    (Term::Fixed(Value::Thing(covered)), Some(id)) => self.lead(covered) == *id,
                    _ => true,
                })
            });
            if covers {
                self.pick(id, accepts);
                if let (Some(id), true) = (subject, accepts) {
                    self.accept_names(id);
                }
            }
        }
    }

    pub(super) fn want_reported(&mut self, subject: Option<&Id>) {
        let ids: Vec<&'a Id> = match subject {
            Some(id) => {
                let names = self.names(id);
                let known = names
                    .iter()
                    .filter_map(|id| self.state.reported().get_key_value(id));
                known.map(|(id, _)| id).collect()
            }
            None => self.state.reported().keys().collect(),
        };
        for id in ids {
            if !self.reported.insert(id.clone()) {
                continue;
            }
            let statement = &self.state.reported()[id];
            if let Value::Dates { style, .. } = &statement.value {
                self.meet_style(style);
            }
            for (property, value) in report(statement) {
                let fact = Fact {
                    property,
                    denied: false,
                    subject: id.clone(),
                    value: Key::of(&value),
                };
                // Nobody vouches for a report, so it counts for every answer.
                self.queue.push(Step::Fact(fact, Mark::ACCEPTED));
            }
        }
    }

    /// A question about what differs is also answered by claims that several things
    /// are different ones.
    fn want_what_differs(&mut self, subject: Option<&Id>, value: Option<&Key>, accepts: bool) {
        let ids: Vec<Id> = match subject.or(value.and_then(Key::thing)) {
            Some(id) => self
                .names(id)
                .iter()
                .flat_map(|name| self.index.distinct(name))
                .cloned()
                .collect(),
            None => self.index.all_distinct().cloned().collect(),
        };
        for id in ids {
            self.pick(&id, accepts);
        }
    }
}
