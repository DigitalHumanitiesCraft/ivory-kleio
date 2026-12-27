//! Follows the conditions of questions and rules from one fact to the next.

use super::*;

impl<'a> Search<'a> {
    pub(super) fn plan(
        &mut self,
        name: Name,
        conditions: Vec<(&'a Condition, bool)>,
        end: End<'a>,
    ) -> usize {
        if let Some(known) = self.named.get(&name) {
            return *known;
        }
        let at = self.add_plan(conditions, end);
        self.named.insert(name, at);
        at
    }

    fn add_plan(&mut self, conditions: Vec<(&'a Condition, bool)>, end: End<'a>) -> usize {
        self.plans.push(Plan { conditions, end });
        let at = self.plans.len() - 1;
        self.local.push(local(&self.plans[at].conditions));
        let mut terms = Vec::new();
        for (condition, _) in &self.plans[at].conditions {
            terms_of(std::slice::from_ref(*condition), &mut |term| {
                terms.push(term)
            });
        }
        let conditions = &self.plans[at].conditions;
        if !self.asks_what_differs && asks_what_differs(conditions) {
            self.asks_what_differs = true;
            // What has been looked for without this question is looked for again. The
            // order must not depend on the map, or the effort would vary.
            let again = self
                .wanted
                .extract_if(|spot, _| spot.property == IS && spot.denied);
            let again: BTreeMap<_, _> = again.collect();
            self.queue.extend(
                again
                    .into_iter()
                    .map(|(spot, accepts)| Step::Want(spot, accepts)),
            );
        }
        if let End::Conclude(rule) = &self.plans[at].end {
            rule.terms(&mut |term| terms.push(term));
            for context in &rule.within {
                self.meet_context(context);
            }
        }
        if self.asks_what_differs {
            for (things, mark) in std::mem::take(&mut self.distinct) {
                self.tell_apart(things, mark);
            }
        }
        self.meet_terms(terms);
        at
    }

    pub(super) fn start(&mut self, plan: usize, row: Row<'a>, mark: Mark, accepts: bool) {
        self.start_asked(plan, row, Vec::new(), mark, accepts);
    }

    fn start_asked(
        &mut self,
        plan: usize,
        row: Row<'a>,
        asked: Vec<&'a str>,
        mark: Mark,
        accepts: bool,
    ) {
        let task = Task {
            plan,
            at: 0,
            row,
            asked,
            failed: false,
            mark,
            accepts,
        };
        self.queue.push(Step::Run(task));
    }

    /// Follows a rule whose variables may already have a value from a fact.
    pub(super) fn start_rule(&mut self, place: &Place, row: Row<'a>, mark: Mark, accepts: bool) {
        if let Some((plan, row, mark)) = self.prepare(place, row, mark) {
            self.start(plan, row, mark, accepts);
        }
    }

    /// Follows a rule to what is looked for.
    pub(super) fn ask_rule(&mut self, place: &Place, row: Row<'a>, accepts: bool) {
        if let Some((plan, row, mark)) = self.prepare(place, row, Mark::NONE) {
            let asked = row.keys().copied().collect();
            self.start_asked(plan, row, asked, mark, accepts);
        }
    }

    fn prepare(
        &mut self,
        place: &Place,
        mut row: Row<'a>,
        mark: Mark,
    ) -> Option<(usize, Row<'a>, Mark)> {
        let rule = self.rule(place)?;
        let name = Name::Rule(std::ptr::from_ref(rule).addr());
        let conditions = rule.conditions.iter().map(|one| (one, false)).collect();
        let plan = self.plan(name, conditions, End::Conclude(rule));
        row.retain(|name, _| !self.local[plan].contains(name));
        let mark = Mark {
            accepted: self.accepted.contains(&place.0),
            contested: mark.contested || self.contested.contains(&place.0),
        };
        Some((plan, row, mark))
    }

    /// Follows a rule for everything it can find, if this can lead to a dispute.
    pub(super) fn start_whole(&mut self, place: &Place) {
        let Some(Claim::Rule(rule)) = self.state.claim(place) else {
            return;
        };
        if self.disputes.contains(rule.property.as_str()) {
            self.pick(&place.0, false);
            self.start_rule(place, Row::new(), Mark::CONTESTED, false);
        }
    }

    /// Follows a rule from a fact it can use.
    pub(super) fn forward(&mut self, place: &Place, fact: &Fact<'a>, contested: bool) {
        let Some(Claim::Rule(rule)) = self.state.claim(place) else {
            return;
        };
        if !self.disputes.contains(rule.property.as_str()) {
            return;
        }
        self.pick(&place.0, false);
        if !self.standing.uses(&place.0) {
            return;
        }
        let mark = Mark {
            accepted: false,
            contested,
        };
        for site in self.sites(place, rule).iter() {
            if site.property != fact.property {
                continue;
            }
            // Names that seem to differ can turn out to be one, so a mismatch does not
            // end the search here.
            let mut row = Row::new();
            if let Term::Variable(name) = site.subject {
                row.insert(name, Key::Thing(fact.subject.clone()));
            }
            match site.stated {
                Some((value, denied)) if denied == fact.denied => {
                    if let Expression::Term(Term::Variable(name)) = value
                        && matches!(fact.value, Key::Thing(_) | Key::Text(_))
                    {
                        row.entry(name).or_insert_with(|| fact.value.clone());
                    }
                }
                // A failed condition counts, and so does what keeps something from
                // being denied.
                Some((_, denied)) if !denied && !site.both => continue,
                _ => {}
            }
            match site.path {
                None => self.start_rule(place, row, mark, false),
                Some(plan) => {
                    row.retain(|name, _| !self.local[plan].contains(name));
                    self.start(plan, row, mark, false);
                }
            }
        }
    }

    pub(super) fn sites(&mut self, place: &Place, rule: &'a Rule) -> Rc<Vec<Site<'a>>> {
        if let Some(known) = self.sites.get(place) {
            return known.clone();
        }
        let mut sites = Vec::new();
        self.add_sites(place, &[], &rule.conditions, false, &mut sites);
        let sites = Rc::new(sites);
        self.sites.insert(place.clone(), sites.clone());
        sites
    }

    fn add_sites(
        &mut self,
        place: &Place,
        before: &[(&'a Condition, bool)],
        conditions: &'a [Condition],
        both: bool,
        sites: &mut Vec<Site<'a>>,
    ) {
        let path = (!before.is_empty() || both).then(|| {
            let within = conditions.iter().map(|one| (one, both));
            let path = before.iter().copied().chain(within).collect();
            self.add_plan(path, End::Restart(place.clone()))
        });
        for (at, condition) in conditions.iter().enumerate() {
            let earlier = conditions[..at].iter().map(|one| (one, both));
            let before: Vec<_> = before.iter().copied().chain(earlier).collect();
            match condition {
                Condition::Stated {
                    subject,
                    property,
                    value,
                    denied,
                    ..
                } => sites.push(Site {
                    property,
                    subject,
                    stated: Some((value, *denied)),
                    both,
                    path,
                }),
                Condition::Count { of, .. } => self.add_nested(place, &before, of, true, sites),
                Condition::Sum {
                    item, property, of, ..
                } => {
                    self.add_nested(place, &before, of, false, sites);
                    let within = of.iter().map(|one| (one, false));
                    let path = before.iter().copied().chain(within).collect();
                    let path = self.add_plan(path, End::Restart(place.clone()));
                    sites.push(Site {
                        property,
                        subject: item,
                        stated: None,
                        both: false,
                        path: Some(path),
                    });
                }
                Condition::Compared(..) | Condition::Named(..) => {}
            }
        }
    }

    fn add_nested(
        &mut self,
        place: &Place,
        before: &[(&'a Condition, bool)],
        of: &'a [Condition],
        both: bool,
        sites: &mut Vec<Site<'a>>,
    ) {
        let first = sites.len();
        self.add_sites(place, before, of, both, sites);
        // Without conditions before it, the place still lies within a count or sum.
        if sites[first..].iter().any(|site| site.path.is_none()) {
            let path = of.iter().map(|one| (one, both)).collect();
            let path = self.add_plan(path, End::Restart(place.clone()));
            for site in &mut sites[first..] {
                site.path.get_or_insert(path);
            }
        }
    }

    /// The key of a term, or `None` if the variable has no value yet.
    pub(super) fn term(&self, term: &Term, row: &Row) -> Option<Key> {
        match term {
            Term::Fixed(value) => Some(Key::of(value)),
            Term::Variable(name) => row.get(name.as_str()).cloned(),
        }
    }

    // The following four have a counterpart in the evaluation with the same or a similar
    // name (`compute`, `is_like` and `equal`, `unify`, `unify_expression`). Each may
    // allow more than its counterpart and never less.

    /// `None` if a value is missing.
    fn compute(&self, expression: &Expression, row: &Row) -> Option<Key> {
        match expression {
            Expression::Term(term) => self.term(term, row),
            Expression::InUnit(number, unit) => {
                let number = self.compute(number, row)?;
                Some(match self.term(unit, row)? {
                    Key::Thing(unit) if matches!(number, Key::Unknown | Key::Amount(None)) => {
                        Key::Amount(Some(unit))
                    }
                    _ => Key::Unknown,
                })
            }
            Expression::Apply(_, arguments) => {
                let mut arguments = arguments.iter();
                arguments
                    .all(|one| self.compute(one, row).is_some())
                    .then_some(Key::Unknown)
            }
        }
    }

    /// Whether two values can be equal.
    pub(super) fn fits(&self, a: &Key, b: &Key) -> bool {
        match (a, b) {
            (Key::Thing(a), Key::Thing(b)) => self.lead(a) == self.lead(b),
            (Key::Unit, Key::Thing(_) | Key::Unit) | (Key::Thing(_), Key::Unit) => true,
            (Key::Unknown, Key::Unknown | Key::Amount(_)) | (Key::Amount(_), Key::Unknown) => true,
            _ => a == b,
        }
    }

    fn unify<'t: 'a>(&self, term: &'t Term, key: &Key, row: &mut Row<'a>) -> bool {
        let known = self.term(term, row);
        if let Term::Variable(name) = term
            && matches!(known, None | Some(Key::Unit))
        {
            if known.is_some_and(|known| !self.fits(&known, key)) {
                return false;
            }
            row.insert(name, key.clone());
            return true;
        }
        known.is_some_and(|known| self.fits(&known, key))
    }

    fn unify_expression(&self, value: &'a Expression, key: &Key, row: &mut Row<'a>) -> bool {
        match value {
            Expression::Term(term) => self.unify(term, key, row),
            Expression::InUnit(number, unit) => match key {
                Key::Unknown => self.unify_expression(number, key, row),
                Key::Amount(Some(counted)) => {
                    // A unit can have two names. Whoever says so has not been looked
                    // for yet.
                    let named = matches!(self.term(unit, row), Some(Key::Thing(_)))
                        && self.index.has_property(IS);
                    (named || self.unify(unit, &Key::Thing(counted.clone()), row))
                        && self.unify_expression(number, &Key::Amount(None), row)
                }
                _ => false,
            },
            Expression::Apply(..) => self.fits(&Key::Unknown, key),
        }
    }

    pub(super) fn offer(&mut self, task: &Task<'a>, fact: &Fact<'a>) {
        self.steps += 1;
        if self.steps > self.limit {
            return;
        }
        let (condition, _) = self.plans[task.plan].conditions[task.at];
        let Condition::Stated {
            subject,
            value,
            denied,
            ..
        } = condition
        else {
            return;
        };
        let mut row = task.row.clone();
        let found = Key::Thing(fact.subject.clone());
        let known = self.term(subject, &row).is_some();
        // Both places can name one thing without anyone having said so yet.
        let twice = !known
            && fact.value.thing().is_some()
            && matches!(value, Expression::Term(term) if term == subject);
        if self.unify(subject, &found, &mut row)
            && (twice || self.unify_expression(value, &fact.value, &mut row))
        {
            if let Key::Amount(Some(unit)) = &fact.value {
                self.meet(unit);
                if let Expression::InUnit(_, asked) = value {
                    let asked = self.term(asked, &task.row);
                    // An open unit stands for every context, also for one that is the
                    // same as this one.
                    let other = asked.filter(|asked| asked.thing() != Some(unit));
                    if let Some(Key::Thing(asked)) = &other {
                        self.meet(asked);
                    }
                    if task.accepts && other.is_some() {
                        self.accept_names(unit);
                    }
                }
            }
            if task.accepts {
                // Two names for one thing have been taken as one.
                for (term, key) in [(Some(subject), &found), (value.term(), &fact.value)] {
                    let asked = term.and_then(|term| self.term(term, &task.row));
                    if let (Some(Key::Thing(asked)), Key::Thing(id)) = (&asked, key)
                        && asked != id
                    {
                        self.accept_names(id);
                    }
                }
                if fact.property == IS || twice {
                    self.accept_names(&fact.subject);
                }
            }
            let mut task = task.clone();
            task.mark.accepted &= self.facts[fact].accepted;
            for (term, key) in [(Some(subject), &found), (value.term(), &fact.value)] {
                if let Some(Term::Variable(name)) = term
                    && let Some(at) = task.asked.iter().position(|asked| asked == name)
                {
                    task.asked.remove(at);
                    row.insert(name, key.clone());
                }
            }
            let failed = task.failed || fact.denied != *denied;
            self.next(&task, row, failed);
        }
    }

    pub(super) fn listen(&mut self, spot: Spot<'a>, task: Task<'a>) {
        for fact in self.found.get(&spot).cloned().unwrap_or_default() {
            self.offer(&task, &fact);
        }
        self.note(&spot);
        self.waiting.entry(spot).or_default().push(task);
    }

    fn next(&mut self, task: &Task<'a>, row: Row<'a>, failed: bool) {
        let next = Task {
            at: task.at + 1,
            row,
            failed,
            ..task.clone()
        };
        if !self.seen.contains(&next) {
            self.queue.push(Step::Run(next));
        }
    }

    pub(super) fn run(&mut self, task: Task<'a>) {
        if !self.seen.insert(task.clone()) {
            return;
        }
        let plan = &self.plans[task.plan];
        // Within a count, whatever has come into question matters, even if a later
        // condition finds nothing.
        match &plan.end {
            End::Tell(counted) if task.accepts => {
                if let Some(Key::Thing(id)) = self.term(counted, &task.row) {
                    self.accept_names(&id);
                }
            }
            End::Restart(place) if task.at > 0 && plan.conditions[task.at - 1].1 => {
                let place = place.clone();
                self.start_rule(&place, task.row.clone(), task.mark, false);
            }
            _ => {}
        }
        let Some((condition, both)) = self.plans[task.plan].conditions.get(task.at).copied() else {
            return self.finish(&task);
        };
        if both && task.failed {
            // Once a condition has failed, silence about the others changes nothing.
            self.next(&task, task.row.clone(), true);
        }
        let mut row = task.row.clone();
        match condition {
            Condition::Stated { .. } => self.run_stated(task, condition, both),
            Condition::Compared(left, _, right) => {
                for side in [left, right] {
                    match self.compute(side, &row).filter(|_| task.accepts) {
                        Some(Key::Thing(id)) => self.accept_names(&id),
                        Some(Key::Unit) => self.accept_units(),
                        _ => {}
                    }
                }
                self.next(&task, row, task.failed || both);
            }
            Condition::Named(name, value) => {
                if let Some(key) = self.compute(value, &row) {
                    row.insert(name, key);
                    self.next(&task, row, task.failed);
                }
            }
            Condition::Count {
                result,
                counted,
                of,
            } => {
                self.run_within(of, true, End::Tell(counted), &task);
                if let [
                    Condition::Stated {
                        property, subject, ..
                    },
                ] = of.as_slice()
                {
                    // Whether the record is complete decides about zero.
                    let subject = self.term(subject, &row);
                    if subject.as_ref().is_none_or(|key| key.thing().is_some()) {
                        let subject = subject.as_ref().and_then(Key::thing);
                        self.push_want(property, true, subject, None, task.accepts);
                        if !self.index.complete(property).is_empty() {
                            self.push_want(property, false, subject, None, task.accepts);
                        }
                    }
                }
                row.insert(result, Key::Unknown);
                self.next(&task, row, task.failed);
            }
            Condition::Sum {
                result,
                item,
                property,
                of,
                ..
            } => {
                let end = End::Look(item, property);
                self.run_within(of, false, end, &task);
                row.insert(result, Key::Unknown);
                self.next(&task, row, task.failed);
            }
        }
    }

    fn run_within(&mut self, of: &'a [Condition], both: bool, end: End<'a>, task: &Task<'a>) {
        let name = Name::Within(of.as_ptr().addr());
        let conditions = of.iter().map(|one| (one, both)).collect();
        let plan = self.plan(name, conditions, end);
        self.start(plan, task.row.clone(), task.mark, task.accepts);
    }

    fn run_stated(&mut self, mut task: Task<'a>, condition: &'a Condition, both: bool) {
        let Condition::Stated {
            subject,
            property,
            value,
            denied,
            ..
        } = condition
        else {
            return;
        };
        if let Expression::InUnit(_, Term::Variable(unit)) = value {
            task.row.entry(unit).or_insert(Key::Unit);
        }
        let subject = self.term(subject, &task.row);
        let wanted = self.compute(value, &task.row);
        if task.accepts && [&subject, &wanted].contains(&&Some(Key::Unit)) {
            self.accept_units();
        }
        let subject = match &subject {
            Some(Key::Thing(id)) => Some(self.lead(id)),
            None | Some(Key::Unit) => None,
            // A number or a date is no subject.
            Some(_) => return,
        };
        let key = match (&wanted, value) {
            (Some(key @ (Key::Thing(_) | Key::Text(_))), Expression::Term(_)) => {
                Some(self.lead_key(key))
            }
            _ => None,
        };
        if task.accepts {
            // Whether something is found, missing or another value can rest on claims
            // about the names that are asked for.
            let value = wanted.as_ref().and_then(Key::thing);
            for id in subject.iter().chain(value) {
                self.accept_names(id);
            }
        }
        for side in [*denied, !*denied] {
            if side != *denied && !both {
                continue;
            }
            // Nothing is said to be missing, or to be another value, unless both the
            // subject and the value are known.
            let known = wanted.is_some()
                && (subject.is_some() || task.row.values().any(|key| *key == Key::Unit));
            if side
                && known
                && !(self.index.single(property).is_empty()
                    && self.index.complete(property).is_empty())
            {
                if task.accepts && task.row.values().any(|key| *key == Key::Unit) {
                    self.accept_units();
                }
                // What is recorded decides whether it is missing or another value.
                self.push_want(property, false, subject.as_ref(), None, task.accepts);
                self.next(&task, task.row.clone(), task.failed || side != *denied);
            }
            let spot = Spot {
                property,
                denied: side,
                subject: subject.clone(),
                value: key.clone(),
            };
            let accepts = task.accepts;
            self.push_want(property, side, subject.as_ref(), key.clone(), accepts);
            self.listen(spot, task.clone());
        }
    }

    fn finish(&mut self, task: &Task<'a>) {
        let row = &task.row;
        match self.plans[task.plan].end.clone() {
            End::Nothing | End::Tell(_) => {}
            End::Conclude(rule) => {
                let (Some(subject), Some(value)) = (
                    self.term(&rule.subject, row),
                    self.compute(&rule.value, row),
                ) else {
                    return;
                };
                for subject in self.each(subject) {
                    for value in self.each(value.clone()) {
                        if let Key::Thing(subject) = &subject {
                            let fact = Fact {
                                property: &rule.property,
                                denied: rule.denied,
                                subject: subject.clone(),
                                value,
                            };
                            self.queue.push(Step::Fact(fact, task.mark));
                        }
                    }
                }
            }
            End::Look(item, property) => match self.term(item, row) {
                Some(Key::Thing(id)) => {
                    self.push_want(property, false, Some(&id), None, task.accepts);
                    if task.accepts {
                        self.accept_names(&id);
                    }
                }
                None | Some(Key::Unit) => {
                    self.push_want(property, false, None, None, task.accepts);
                }
                Some(_) => {}
            },
            End::Restart(place) => self.start_rule(&place, row.clone(), task.mark, false),
        }
    }

    fn accept_units(&mut self) {
        if !std::mem::replace(&mut self.units_matter, true) {
            for unit in self.state.contexts() {
                self.accept_names(unit);
            }
        }
    }

    /// An open unit stands for every context.
    pub(super) fn each(&self, key: Key) -> Vec<Key> {
        match key {
            Key::Unit => self.state.contexts().cloned().map(Key::Thing).collect(),
            other => vec![other],
        }
    }
}

/// Variables that are used within a count or sum before anything outside gives them
/// a value. There they stand for everything that is counted.
fn local<'a>(conditions: &[(&'a Condition, bool)]) -> BTreeSet<&'a str> {
    fn name<'a>(term: &'a Term, names: &mut BTreeSet<&'a str>) {
        if let Term::Variable(name) = term {
            names.insert(name);
        }
    }
    let (mut given, mut local) = (BTreeSet::new(), BTreeSet::new());
    for (condition, _) in conditions {
        match condition {
            Condition::Stated { subject, value, .. } => {
                name(subject, &mut given);
                value.terms(&mut |term| name(term, &mut given));
                if let Expression::InUnit(_, unit) = value {
                    name(unit, &mut given);
                }
            }
            Condition::Named(result, _) => {
                given.insert(result);
            }
            Condition::Count { result, of, .. } | Condition::Sum { result, of, .. } => {
                let mut within = BTreeSet::new();
                terms_of(of, &mut |term| name(term, &mut within));
                units_of(of, &mut |term| name(term, &mut within));
                local.extend(within.difference(&given));
                given.insert(result);
            }
            Condition::Compared(..) => {}
        }
    }
    local
}

fn asks_what_differs(conditions: &[(&Condition, bool)]) -> bool {
    let mut conditions = conditions.iter();
    conditions.any(|(one, _)| needed(std::slice::from_ref(*one)).contains(IS))
}
