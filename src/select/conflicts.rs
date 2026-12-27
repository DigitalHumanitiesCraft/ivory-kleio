//! Goes on from what is accepted to what might contradict it, and from the members of an
//! open choice to everything that could rule one of them out.

use super::*;

impl<'a> Search<'a> {
    /// Whoever says that this is another thing than some others is part of any
    /// contradiction that rests on the difference.
    pub(super) fn mark_apart(&mut self, id: &Id) {
        self.meet(id);
        let leader = self.lead(id);
        if !self.told_apart.insert(leader.clone()) {
            return;
        }
        for property in self.disputable.clone() {
            if !self.index.single(property).is_empty() {
                self.look(property, false, None, Some(Key::Thing(leader.clone())));
            }
        }
        self.check_again(&leader);
    }

    /// Whoever says that two names belong together is part of any contradiction between
    /// what is said about the one and about the other. If the claim is contested, it
    /// also matters for whatever follows from facts about the names.
    pub(super) fn mark_joined(&mut self, id: &Id, mark: Mark) {
        self.meet(id);
        let leader = self.lead(id);
        let known = self.joined.entry(leader.clone()).or_default();
        let new = known.or(mark);
        if new == *known {
            return;
        }
        *known = new;
        let contested = new.contested;
        let properties: Vec<&str> = if contested {
            self.disputes.iter().copied().collect()
        } else {
            self.disputable.clone()
        };
        for property in properties {
            for denied in [false, true] {
                self.look(property, denied, Some(&leader), None);
                self.look(property, denied, None, Some(Key::Thing(leader.clone())));
            }
        }
        if contested {
            for fact in self.facts_naming(&leader) {
                self.queue.push(Step::Fact(fact, Mark::CONTESTED));
            }
            // A rule can compare a name that no fact brings to it.
            for name in self.names(&leader) {
                for place in self.index.naming(&name) {
                    self.start_whole(place);
                }
            }
            if self.state.has_context(id) {
                for place in self.index.measuring() {
                    self.start_whole(place);
                }
            }
        }
        self.check_again(&leader);
        self.check_names(&leader);
    }

    fn facts_naming(&self, leader: &Id) -> Vec<Fact<'a>> {
        let spots = self.spots.get(leader).into_iter().flatten();
        let facts = spots.filter_map(|spot| self.found.get(spot)).flatten();
        facts.cloned().collect()
    }

    fn check_again(&mut self, leader: &Id) {
        let facts = self.facts_naming(leader);
        self.queue.extend(facts.into_iter().map(Step::Check));
    }

    /// Whether a claim that names belong together contradicts one that they differ.
    pub(super) fn check_names(&mut self, leader: &Id) {
        let names = self.names(leader);
        if names.len() < 2 {
            return;
        }
        let index = self.index;
        let mut met: BTreeMap<&Id, usize> = BTreeMap::new();
        for claim in names.iter().flat_map(|name| index.distinct(name)) {
            *met.entry(claim).or_default() += 1;
        }
        let joined = self.joined.get(leader).copied().unwrap_or_default();
        for (claim, count) in met {
            if count > 1 && (joined.any() || self.mark_of(claim).any()) {
                self.queue.push(Step::Pick(claim, true));
                self.accept_names(leader);
            }
        }
    }

    /// The answer can rest on it that these names belong together, or on it that they
    /// do not belong to another thing.
    pub(super) fn accept_names(&mut self, id: &Id) {
        let leader = self.lead(id);
        if !self.names_matter.insert(leader.clone()) {
            return;
        }
        self.meet(id);
        if self.index.has_property(IS) {
            for denied in [false, true] {
                self.push_want(IS, denied, Some(id), None, true);
                self.push_want(IS, denied, None, Some(Key::Thing(id.clone())), true);
            }
        }
        let index = self.index;
        for name in self.names(&leader) {
            for claim in index.distinct(&name) {
                self.apart_matters.insert(claim);
                // Otherwise it follows once another of its things has been met.
                if self.apart.get(claim).is_some_and(|met| *met > 1) {
                    self.queue.push(Step::Pick(claim, true));
                }
            }
        }
    }

    /// Accepts what contradicts a fact, and all that leads to the fact, if one of them
    /// matters.
    pub(super) fn check(&mut self, fact: &Fact<'a>) {
        if !self.index.disputable(fact.property) {
            return;
        }
        if self.facts[fact].any() {
            let subject = self.lead(&fact.subject);
            self.look(fact.property, false, Some(&subject), None);
            self.look(fact.property, true, Some(&subject), None);
        }
        if !fact.denied {
            self.check_values(fact);
        }
        self.check_denials(fact);
        let itself = fact.value.thing() == Some(&fact.subject);
        if fact.property == IS && fact.denied && itself && self.facts[fact].any() {
            // That a thing is not itself needs nobody else to contradict it, but others
            // can say the same.
            self.accept_names(&fact.subject);
        }
    }

    /// Whether other values of the same property contradict this one.
    fn check_values(&mut self, fact: &Fact<'a>) {
        let property = fact.property;
        let subject = self.lead(&fact.subject);
        let all = Spot {
            property,
            denied: false,
            subject: Some(subject.clone()),
            value: None,
        };
        let joined = self.joined.contains_key(&subject);
        let absent = |fact: &Fact| matches!(fact.value, Key::Absent(_));
        let none = |fact: &Fact| fact.value == Key::Absent(Absence::NotApplicable);
        let others = self.found.get(&all).cloned().unwrap_or_default();
        self.steps += others.len();
        let single = !self.index.single(property).is_empty() && !absent(fact);
        let excluded = others
            .iter()
            .any(|other| none(fact) && !absent(other) || none(other) && !absent(fact));
        let apart = |fact: &Fact| {
            let thing = fact.value.thing();
            thing.is_some_and(|id| self.told_apart.contains(&self.lead(id)))
        };
        let told_apart = single && apart(fact);
        // If a thing is said to differ from itself, or from another of its names, a value
        // even contradicts itself, namely when it is stated for two contexts.
        let itself = fact.value.thing().map(|id| self.lead(id));
        let itself = itself.is_some_and(|id| {
            let denied = Spot {
                property: IS,
                denied: true,
                subject: Some(id.clone()),
                value: Some(Key::Thing(id.clone())),
            };
            self.joined.contains_key(&id) || self.found.contains_key(&denied)
        });
        let two_apart = told_apart
            && others
                .iter()
                .any(|one| (one != fact || itself) && apart(one));
        let several_names = others.iter().any(|other| other.subject != fact.subject);
        let matters = self.marked.contains(&all) || joined && several_names || two_apart;
        if told_apart {
            self.look(property, false, Some(&subject), None);
        }
        if (single || excluded) && matters {
            self.push_want(property, false, Some(&subject), None, true);
            if several_names {
                self.accept_names(&subject);
            }
            // Even one value can deny another one that is asked for, or contradict
            // itself in a second context.
            if single {
                for id in others.iter().filter_map(|other| other.value.thing()) {
                    self.accept_names(id);
                }
            }
        }
    }

    /// Whether someone denies what this fact states, or states what it denies.
    fn check_denials(&mut self, fact: &Fact<'a>) {
        let property = fact.property;
        let subject = self.lead(&fact.subject);
        let marked = self.facts[fact].any();
        let joined = self.joined.contains_key(&subject);
        // Without a name, every number and date comes into question.
        let value = self.name_of(&fact.value);
        let opposite = Spot {
            property,
            denied: !fact.denied,
            subject: Some(subject.clone()),
            value: value.clone(),
        };
        let others = self.found.get(&opposite).cloned().unwrap_or_default();
        self.steps += others.len();
        for other in others {
            if !self.fits(&fact.value, &other.value) {
                continue;
            }
            let named = |fact: &Fact| fact.value.thing().cloned();
            let (one, two) = (named(fact), named(&other));
            let two_values = one != two;
            let value_joined = one
                .as_ref()
                .is_some_and(|id| self.joined.contains_key(&self.lead(id)));
            let two_names = fact.subject != other.subject;
            if marked
                || self.facts[&other].any()
                || two_names && joined
                || two_values && value_joined
            {
                for denied in [false, true] {
                    self.push_want(property, denied, Some(&subject), value.clone(), true);
                }
                if two_names {
                    self.accept_names(&subject);
                }
                if let (Some(id), true) = (&one, two_values) {
                    self.accept_names(id);
                }
            }
        }
    }

    // What an open choice affects

    /// Follows what rests on a member of a choice that matters.
    pub(super) fn contest(&mut self, member: &Id) {
        let mut open = vec![member.clone()];
        while let Some(id) = open.pop() {
            if !self.contested.insert(id.clone()) {
                continue;
            }
            for one in self.state.uses(&id) {
                if let Use::Interpretation(by) = one
                    && self.interpretation(by).premises.contains(&id)
                {
                    open.push(by.clone());
                }
            }
            let matters = |claim: &Claim| match claim {
                Claim::Statement(one) => self.disputes.contains(one.property.as_str()),
                Claim::Rule(one) => self.disputes.contains(one.property.as_str()),
                _ => true,
            };
            if id != *member && !self.interpretation(&id).claims.iter().any(matters) {
                continue;
            }
            self.pick(&id, false);
            if self.standing.uses(&id) {
                self.admit(&id, self.mark_of(&id));
            }
        }
    }

    pub(super) fn contest_style(&mut self, style: &Id) {
        for place in self.index.dated(style) {
            match self.state.claim(place) {
                Some(Claim::Statement(statement))
                    if self.disputes.contains(statement.property.as_str()) =>
                {
                    self.pick(&place.0, false);
                    if self.standing.uses(&place.0) {
                        let fact = Fact::stated(statement);
                        self.queue.push(Step::Fact(fact, Mark::CONTESTED));
                    }
                }
                Some(Claim::Rule(_)) => self.start_whole(place),
                None if self.disputes.contains(REPORTS[2]) => {
                    self.want_reported(Some(&self.lead(&place.0)));
                    let fact = Fact {
                        property: REPORTS[2],
                        denied: false,
                        subject: place.0.clone(),
                        value: Key::Unknown,
                    };
                    self.queue.push(Step::Fact(fact, Mark::CONTESTED));
                }
                _ => {}
            }
        }
    }

    /// Looks again at facts that may now be contested.
    pub(super) fn renew(&mut self, which: impl Fn(&Fact) -> bool) {
        // The order must not depend on the map, or the effort would vary.
        let facts: BTreeSet<_> = self.facts.keys().filter(|fact| which(fact)).collect();
        let facts: Vec<_> = facts.into_iter().cloned().collect();
        for fact in facts {
            self.queue.push(Step::Fact(fact, Mark::NONE));
        }
    }

    pub(super) fn is_contested(&self, fact: &Fact) -> bool {
        let named = |id: &Id| {
            let joined = self.joined.get(&self.lead(id));
            joined.is_some_and(|mark| mark.contested)
        };
        self.all_contested
            || named(&fact.subject)
            || fact.value.thing().is_some_and(named)
            || self.contested_properties.contains(fact.property)
    }
}
