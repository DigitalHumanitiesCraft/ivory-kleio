//! Which names belong to one thing, and which claims say so or deny it.

use super::*;

impl<'a> Search<'a> {
    /// The name that stands for this one and all others of the same thing.
    pub(super) fn lead(&self, id: &Id) -> Id {
        self.leader.get(id).unwrap_or(id).clone()
    }

    pub(super) fn names(&self, leader: &Id) -> Vec<Id> {
        let group = self.group.get(leader);
        group.cloned().unwrap_or_else(|| vec![leader.clone()])
    }

    pub(super) fn lead_key(&self, key: &Key) -> Key {
        match key {
            Key::Thing(id) => Key::Thing(self.lead(id)),
            other => other.clone(),
        }
    }

    /// Looks for whatever says that this name and another belong together or apart.
    pub(super) fn meet(&mut self, id: &Id) {
        if !self.met.insert(id.clone()) {
            return;
        }
        if self.index.has_property(IS) {
            for denied in [false, true] {
                self.look(IS, denied, Some(id), None);
                self.look(IS, denied, None, Some(Key::Thing(id.clone())));
            }
        }
        let index = self.index;
        for claim in index.distinct(id) {
            self.meet_part(claim, false);
        }
    }

    pub(super) fn meet_context(&mut self, context: &'a Id) {
        let index = self.index;
        for wider in self.state.widening(context) {
            if self.met_contexts.insert(wider) {
                for claim in index.disjoint(wider) {
                    // Whether two statements can hold together matters for both.
                    self.meet_part(claim, true);
                }
            }
        }
    }

    /// A claim that things or contexts differ matters once two of them have been met.
    fn meet_part(&mut self, claim: &'a Id, accepts: bool) {
        let count = self.apart.entry(claim.clone()).or_default();
        *count += 1;
        if *count == 2 {
            // As a step of its own, so that a long chain of such claims cannot exhaust
            // the stack.
            let accepts = accepts || self.apart_matters.contains(claim);
            self.queue.push(Step::Pick(claim, accepts));
        }
    }

    pub(super) fn meet_terms(&mut self, terms: Vec<&'a Term>) {
        for term in terms {
            match term {
                Term::Fixed(Value::Thing(id)) => self.meet(id),
                Term::Fixed(Value::Dates { style, .. }) => self.meet_style(style),
                _ => {}
            }
        }
    }

    pub(super) fn meet_style(&mut self, style: &Id) {
        for property in STYLE {
            self.push_want(property, false, Some(style), None, true);
        }
    }

    /// Two names turn out to belong to one thing.
    pub(super) fn join(&mut self, a: &Id, b: &Id) {
        let (a, b) = (self.lead(a), self.lead(b));
        if a == b {
            return;
        }
        let (into, from) = if self.names(&a).len() < self.names(&b).len() {
            (b, a)
        } else {
            (a, b)
        };
        let moved = self.names(&from);
        let stayed = self.names(&into);
        self.group.remove(&from);
        for name in &moved {
            self.leader.insert(name.clone(), into.clone());
        }
        let group = stayed.iter().chain(&moved).cloned().collect();
        self.group.insert(into.clone(), group);
        // Whatever was looked for or found under the one name counts for the other.
        for spot in self.spots.get(&into).cloned().unwrap_or_default() {
            if let Some(accepts) = self.wanted.get(&spot).copied() {
                self.load(&spot, Some(&moved), accepts);
            }
        }
        for old in self.spots.remove(&from).unwrap_or_default() {
            let new = Spot {
                subject: old.subject.as_ref().map(|id| self.lead(id)),
                value: old.value.as_ref().map(|key| self.lead_key(key)),
                ..old.clone()
            };
            self.note(&new);
            let facts = self.found.remove(&old).unwrap_or_default();
            let tasks = self.waiting.remove(&old).unwrap_or_default();
            for task in self.waiting.get(&new).cloned().unwrap_or_default() {
                facts.iter().for_each(|fact| self.offer(&task, fact));
            }
            if self.marked.remove(&old) {
                self.marked.insert(new.clone());
            }
            self.queue.extend(facts.iter().cloned().map(Step::Check));
            self.found.entry(new.clone()).or_default().extend(facts);
            for task in tasks {
                self.listen(new.clone(), task);
            }
            if let Some(accepts) = self.wanted.remove(&old) {
                let known = self.wanted.entry(new.clone()).or_default();
                *known |= accepts;
                let accepts = *known;
                self.load(&new, None, accepts);
            }
        }
        // What held for the one group is worked out again for both together.
        let marks = [&from, &into].map(|name| self.joined.remove(name).unwrap_or_default());
        let mark = marks[0].or(marks[1]);
        if mark.any() {
            self.mark_joined(&into, mark);
        }
        if [&from, &into].map(|name| self.told_apart.remove(name)) != [false, false] {
            self.mark_apart(&into);
        }
        if [&from, &into].map(|name| self.names_matter.remove(name)) != [false, false] {
            self.accept_names(&into);
        }
        self.check_names(&into);
    }
}
