//! Collects the interpretations that can affect the answer to a question, by
//! looking things up instead of reading everything.
//!
//! The search follows the rules backwards from the question. Whatever it meets on the
//! way is *accepted*: the answer can rest on it. From accepted interpretations it goes
//! on to what might contradict them. For that it also looks at others, and accepts
//! these only if there is something to contradict. Without this difference a search in
//! a parish register would run from every person to all their relatives.
//!
//! The search knows things and texts. A number or a date can be any other one,
//! contexts are ignored, and every comparison may hold or fail. It therefore finds too
//! much and must never find too little: the reach evaluation that follows has to
//! select the same from the result as it would from the whole collection.

mod conditions;
mod conflicts;
mod lookup;
mod names;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use crate::answer::Question;
use crate::evaluate::{IS, REPORTS, report};
use crate::index::{Index, Pattern, Place, STYLE, Use, needed};
use crate::record::*;
use crate::state::State;
use crate::value::{Absence, Value};
use crate::view::{Choice, Standing, View};

/// Above this the search costs more than it saves. In a small collection little can be
/// saved, so the search may take the less time the less there is to evaluate.
fn worthwhile(interpretations: usize) -> usize {
    (20_000 + 200 * interpretations).min(2_000_000)
}

pub(crate) struct Selection {
    pub usable: BTreeSet<Id>,
    /// Reported statements the question or a rule looks at. `None` means all.
    pub reported: Option<BTreeSet<Id>>,
    /// Those on which the answer can rest. `None` means all.
    pub accepted: Option<HashSet<Id>>,
    /// Open choices among the selected interpretations.
    pub choices: Vec<Choice>,
    pub steps: usize,
}

impl Selection {
    /// Repeat only the indexed search for an evidence report. Candidates include
    /// records that were inspected but did not contribute to any finding.
    pub(crate) fn candidates(
        view: &View,
        question: &Question,
    ) -> (Standing, BTreeSet<Id>, BTreeSet<Id>, bool) {
        let limit = worthwhile(view.state().interpretations().count());
        let mut search = Search::new(view, limit);
        let probes = question.probes();
        search.ask(&probes);
        let rules = search
            .accepted
            .iter()
            .filter(|id| {
                search
                    .interpretation(id)
                    .claims
                    .iter()
                    .any(|claim| matches!(claim, Claim::Rule(_)))
            })
            .cloned()
            .collect();
        (
            search.standing,
            search.reported,
            rules,
            search.steps > limit,
        )
    }

    pub fn everything(view: &View) -> Self {
        let whole = view.whole();
        Self {
            usable: whole.usable(),
            reported: None,
            accepted: None,
            choices: whole.choices(),
            steps: 0,
        }
    }

    pub fn of(view: &View, question: &Question) -> Self {
        let limit = worthwhile(view.state().interpretations().count());
        Self::within(view, question, limit)
    }

    fn within(view: &View, question: &Question, limit: usize) -> Self {
        let mut search = Search::new(view, limit);
        let probes = question.probes();
        search.ask(&probes);
        Self::finish(search)
    }

    /// Also remember unsuccessful probes. Ordinary one-shot questions do not
    /// allocate a read set. A fallback depends on the entire collection.
    pub(crate) fn tracked(view: &View, question: &Question) -> (Self, Reads) {
        let mut search = Search::new(view, worthwhile(view.state().interpretations().count()));
        search.probes = Some(BTreeSet::new());
        let probes = question.probes();
        search.ask(&probes);
        let reads = Reads {
            probes: search.probes.take().unwrap(),
            excluded: search.standing.exclusions().keys().cloned().collect(),
            contested: std::mem::take(&mut search.contested),
        };
        (Self::finish(search), reads)
    }

    fn finish(search: Search<'_>) -> Self {
        if search.steps > search.limit {
            return Self {
                steps: search.steps,
                ..Self::everything(search.view)
            };
        }
        Self {
            usable: search.standing.usable(),
            reported: Some(search.reported),
            accepted: Some(search.accepted),
            choices: search.standing.choices(),
            steps: search.steps,
        }
    }
}

pub(crate) struct Reads {
    probes: BTreeSet<Pattern>,
    excluded: BTreeSet<Id>,
    contested: BTreeSet<Id>,
}

impl Reads {
    /// Ordinary additions and decisions can be tested against exact probes and
    /// the records inspected by Standing. Changes to other indexes (rules,
    /// possible conflicts, names, calendars, contexts) repeat selection.
    pub(crate) fn touched(&self, selected: &Selection, state: &State, record: &Record) -> bool {
        if selected.accepted.is_none() {
            return true;
        }
        let visited = |id: &Id| selected.usable.contains(id) || self.excluded.contains(id);
        match record {
            Record::Source(_) | Record::Agent(_) | Record::Trace(_) => false,
            Record::Decision(d) => visited(&d.about) || state.choice(&d.about).is_some(),
            Record::Alternatives(choice) => choice.members.iter().any(visited),
            Record::Interpretation(item) => {
                item.supersedes.as_ref().is_some_and(visited)
                    || !self.contested.is_disjoint(&item.premises)
                    || item.claims.iter().any(|claim| match claim {
                        Claim::Statement(s)
                            if !s.denied
                                && s.property != IS
                                && !matches!(
                                    s.value,
                                    Value::Dates { .. } | Value::Absent(Absence::NotApplicable)
                                ) =>
                        {
                            [None, Some(s.subject.clone())].into_iter().any(|subject| {
                                let mut probe = Pattern {
                                    property: Some(s.property.clone()),
                                    denied: Some(false),
                                    subject,
                                    value: None,
                                };
                                if self.probes.contains(&probe) {
                                    return true;
                                }
                                if !matches!(s.value, Value::Thing(_) | Value::Text(_)) {
                                    return false;
                                }
                                probe.value = Some(s.value.clone());
                                self.probes.contains(&probe)
                            })
                        }
                        _ => true,
                    })
            }
            Record::Reported { .. } | Record::Context(_) | Record::Release(_) => true,
        }
    }
}

/// What the search knows of a value.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Key {
    Thing(Id),
    Text(String),
    /// Some number of this unit, or of none.
    Amount(Option<Id>),
    /// Some date, or a number of unknown unit.
    Unknown,
    /// Some context, as the unit of an unknown number.
    Unit,
    Absent(Absence),
}

impl Key {
    fn of(value: &Value) -> Self {
        match value {
            Value::Thing(id) => Self::Thing(id.clone()),
            Value::Text(text) => Self::Text(text.clone()),
            Value::Quantity { unit, .. } => Self::Amount(unit.clone()),
            Value::Absent(reason) => Self::Absent(*reason),
            Value::Dates { .. } | Value::Days { .. } | Value::Unknown => Self::Unknown,
        }
    }

    fn thing(&self) -> Option<&Id> {
        match self {
            Self::Thing(id) => Some(id),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Fact<'a> {
    property: &'a str,
    denied: bool,
    subject: Id,
    value: Key,
}

/// Where a condition looks. Of several names of a thing one stands for all. A value
/// is given only if it is a thing or a text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Spot<'a> {
    property: &'a str,
    denied: bool,
    subject: Option<Id>,
    value: Option<Key>,
}

type Row<'a> = BTreeMap<&'a str, Key>;

/// Conditions to be met one after the other.
struct Plan<'a> {
    /// The flag says that a failed condition counts as well, as in a question.
    conditions: Vec<(&'a Condition, bool)>,
    end: End<'a>,
}

/// What to do once all conditions have been met.
#[derive(Clone)]
enum End<'a> {
    Nothing,
    /// Tells apart the things that a count has found.
    Tell(&'a Term),
    Conclude(&'a Rule),
    /// Looks at a property of what a sum adds.
    Look(&'a Term, &'a str),
    /// Starts the rule again with what has been found for it. A new fact within a count
    /// does not say for which things the rule counts. The conditions before the count
    /// find these.
    Restart(Place),
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Name {
    Question,
    Rule(usize),
    /// The conditions within the count or sum at this address.
    Within(usize),
}

/// Why something matters beyond being looked at.
///
/// An interpretation is accepted if the answer can rest on it ([`Search::accepted`]).
/// A fact is accepted if it follows from such interpretations alone. A task or a
/// [`Step::Want`] that accepts makes every interpretation it meets an accepted one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Mark {
    /// It follows from accepted interpretations alone.
    accepted: bool,
    /// It rests on a member of an open choice that matters. Then even a contradiction
    /// that needs the help of others matters, because it can rule the member out.
    contested: bool,
}

impl Mark {
    const NONE: Self = Self {
        accepted: false,
        contested: false,
    };
    const ACCEPTED: Self = Self {
        accepted: true,
        contested: false,
    };
    const CONTESTED: Self = Self {
        accepted: false,
        contested: true,
    };

    fn any(self) -> bool {
        self.accepted || self.contested
    }

    fn or(self, other: Self) -> Self {
        Self {
            accepted: self.accepted || other.accepted,
            contested: self.contested || other.contested,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Task<'a> {
    plan: usize,
    at: usize,
    row: Row<'a>,
    /// Variables for something that was looked for. They stand for all of its names
    /// until a fact says which of them it uses.
    asked: Vec<&'a str>,
    failed: bool,
    mark: Mark,
    /// Whether whatever is met on the way is accepted.
    accepts: bool,
}

/// One place where a rule looks at a property.
struct Site<'a> {
    property: &'a str,
    /// The subject and, for a statement, the value and whether it is denied.
    subject: &'a Term,
    stated: Option<(&'a Expression, bool)>,
    /// Whether a failed condition counts here.
    both: bool,
    /// For a place within a count or sum: all conditions on the way there.
    path: Option<usize>,
}

enum Step<'a> {
    Fact(Fact<'a>, Mark),
    /// The flag says that whatever is found is accepted.
    Want(Spot<'a>, bool),
    /// Selects an interpretation. The flag says that it is accepted.
    Pick(&'a Id, bool),
    Run(Task<'a>),
    /// Looks for contradictions with a fact.
    Check(Fact<'a>),
}

struct Search<'a> {
    probes: Option<BTreeSet<Pattern>>,
    view: &'a View<'a>,
    state: &'a State,
    index: &'a Index,
    standing: Standing,
    reported: BTreeSet<Id>,
    steps: usize,
    /// Beyond this number of steps the search gives up.
    limit: usize,
    queue: Vec<Step<'a>>,

    plans: Vec<Plan<'a>>,
    named: BTreeMap<Name, usize>,
    /// Variables that a start must not give a value, by plan.
    local: Vec<BTreeSet<&'a str>>,
    sites: HashMap<Place, Rc<Vec<Site<'a>>>>,
    seen: HashSet<Task<'a>>,

    facts: HashMap<Fact<'a>, Mark>,
    /// Spots with a fact that is marked.
    marked: HashSet<Spot<'a>>,
    found: HashMap<Spot<'a>, Vec<Fact<'a>>>,
    waiting: HashMap<Spot<'a>, Vec<Task<'a>>>,
    /// The flag says that whatever was found there is accepted.
    wanted: HashMap<Spot<'a>, bool>,
    /// Spots that name a thing.
    spots: HashMap<Id, BTreeSet<Spot<'a>>>,

    /// The name that stands for others, and the others.
    leader: HashMap<Id, Id>,
    group: HashMap<Id, Vec<Id>>,
    met: HashSet<Id>,
    met_contexts: BTreeSet<&'a Id>,
    /// How many of its things or contexts have been met, by interpretation.
    apart: HashMap<Id, usize>,
    /// Claims that some things differ, if it matters for one of them.
    apart_matters: HashSet<&'a Id>,
    /// Things of which every claim about their names is accepted.
    names_matter: HashSet<Id>,
    /// Whether an open unit was met that matters. It stands for every context.
    units_matter: bool,
    distinct: Vec<(&'a BTreeSet<Id>, Mark)>,
    asks_what_differs: bool,

    /// Properties whose facts can contradict each other.
    disputable: Vec<&'a str>,
    /// These, and the properties from which a rule leads there.
    disputes: BTreeSet<&'a str>,
    accepted: HashSet<Id>,
    /// Members of open choices that matter, and what rests on them.
    contested: BTreeSet<Id>,
    /// Names that a marked claim joins with others.
    joined: HashMap<Id, Mark>,
    /// Things that a marked claim tells apart from others.
    told_apart: HashSet<Id>,
    contested_properties: BTreeSet<&'a str>,
    all_contested: bool,
}

impl<'a> Search<'a> {
    fn new(view: &'a View<'a>, limit: usize) -> Self {
        let state = view.state();
        Self {
            probes: None,
            view,
            state,
            index: state.index(),
            standing: Standing::default(),
            reported: BTreeSet::new(),
            steps: 0,
            limit,
            queue: Vec::new(),
            plans: Vec::new(),
            named: BTreeMap::new(),
            local: Vec::new(),
            sites: HashMap::new(),
            seen: HashSet::new(),
            facts: HashMap::new(),
            marked: HashSet::new(),
            found: HashMap::new(),
            waiting: HashMap::new(),
            wanted: HashMap::new(),
            spots: HashMap::new(),
            leader: HashMap::new(),
            group: HashMap::new(),
            met: HashSet::new(),
            met_contexts: BTreeSet::new(),
            apart: HashMap::new(),
            apart_matters: HashSet::new(),
            names_matter: HashSet::new(),
            units_matter: false,
            distinct: Vec::new(),
            asks_what_differs: false,
            disputable: disputable(state.index()).collect(),
            disputes: disputes(state.index(), state),
            accepted: HashSet::new(),
            contested: BTreeSet::new(),
            joined: HashMap::new(),
            told_apart: HashSet::new(),
            contested_properties: BTreeSet::new(),
            all_contested: false,
        }
    }

    fn ask(&mut self, conditions: &'a [Condition]) {
        let conditions = conditions.iter().map(|one| (one, true)).collect();
        let plan = self.plan(Name::Question, conditions, End::Nothing);
        self.start(plan, Row::new(), Mark::ACCEPTED, true);
        while let Some(step) = self.queue.pop() {
            self.steps += 1;
            if self.steps > self.limit {
                return;
            }
            match step {
                Step::Fact(fact, mark) => self.fact(fact, mark),
                Step::Want(spot, accepts) => self.want(spot, accepts),
                Step::Pick(id, accepts) => self.pick(id, accepts),
                Step::Run(task) => self.run(task),
                Step::Check(fact) => self.check(&fact),
            }
        }
    }

    // What is selected

    fn interpretation(&self, id: &Id) -> &'a Interpretation {
        self.state
            .interpretation(id)
            .expect("the index names records that exist")
    }

    fn rule(&self, place: &Place) -> Option<&'a Rule> {
        match self.state.claim(place)? {
            Claim::Rule(rule) if self.standing.uses(&place.0) => Some(rule),
            _ => None,
        }
    }

    /// Takes over an interpretation and everything on which its use depends.
    fn pick(&mut self, id: &Id, accepts: bool) {
        for id in self.standing.decide(self.view, [id]) {
            if self.standing.uses(&id) {
                self.admit(&id, Mark::NONE);
            }
        }
        if accepts && self.standing.uses(id) {
            self.accept(id);
        }
    }

    /// The answer can rest on this interpretation, and therefore on its premises. If
    /// it is a member of an open choice, the other members matter as well.
    fn accept(&mut self, id: &Id) {
        let mut open = vec![id.clone()];
        while let Some(id) = open.pop() {
            if !self.accepted.insert(id.clone()) {
                continue;
            }
            self.admit(&id, Mark::ACCEPTED);
            open.extend(self.interpretation(&id).premises.iter().cloned());
            for member in self.standing.rivals(&id) {
                self.contest(&member);
                open.push(member);
            }
        }
    }

    fn mark_of(&self, id: &Id) -> Mark {
        Mark {
            accepted: self.accepted.contains(id),
            contested: self.contested.contains(id),
        }
    }

    /// Takes over the claims of a selected interpretation.
    fn admit(&mut self, id: &Id, mark: Mark) {
        let interpretation = self.interpretation(id);
        for (at, claim) in interpretation.claims.iter().enumerate() {
            let place = (id.clone(), at);
            match claim {
                Claim::Statement(statement) => {
                    for context in &statement.within {
                        self.meet_context(context);
                    }
                    if let Value::Dates { style, .. } = &statement.value {
                        self.meet_style(style);
                    }
                    self.queue.push(Step::Fact(Fact::stated(statement), mark));
                }
                Claim::Rule(rule) if mark.any() => self.admit_rule(&place, rule, mark),
                Claim::Distinct(things) => self.admit_distinct(things, mark),
                Claim::Single(property) if mark.contested => {
                    self.contested_properties.insert(property);
                    self.look(property, false, None, None);
                    self.renew(|fact| fact.property == property);
                }
                Claim::Complete { property, .. } if mark.contested => {
                    for place in self.index.rules_about(property) {
                        self.start_whole(place);
                    }
                }
                // Which statements meet depends on the contexts of each of them.
                Claim::Disjoint(_) if mark.contested && !self.all_contested => {
                    self.all_contested = true;
                    for property in self.disputes.clone() {
                        self.look(property, false, None, None);
                        self.look(property, true, None, None);
                    }
                    self.renew(|_| true);
                }
                Claim::Rule(_) | Claim::Single(_) | Claim::Complete { .. } | Claim::Disjoint(_) => {
                }
            }
        }
    }

    fn admit_rule(&mut self, place: &Place, rule: &'a Rule, mark: Mark) {
        if mark.accepted {
            for site in self.sites(place, rule).iter() {
                if REPORTS.contains(&site.property) {
                    self.look(site.property, false, None, None);
                }
            }
        }
        if !self.disputes.contains(rule.property.as_str()) {
            return;
        }
        let needs_a_fact = rule
            .conditions
            .iter()
            .any(|one| matches!(one, Condition::Stated { denied: false, .. }));
        if mark.contested || !needs_a_fact {
            self.start_rule(place, Row::new(), mark, false);
        }
        if !mark.accepted {
            return;
        }
        let used: BTreeSet<&str> = self
            .sites(place, rule)
            .iter()
            .map(|site| site.property)
            .collect();
        for property in used {
            for denied in [false, true] {
                let spot = Spot {
                    property,
                    denied,
                    subject: None,
                    value: None,
                };
                for fact in self.found.get(&spot).cloned().unwrap_or_default() {
                    if self.facts[&fact].accepted {
                        self.forward(place, &fact, false);
                    }
                }
            }
        }
    }

    fn admit_distinct(&mut self, things: &'a BTreeSet<Id>, mark: Mark) {
        if self.asks_what_differs {
            self.tell_apart(things, mark);
        }
        self.distinct.push((things, mark));
        if mark.any() {
            for thing in things {
                self.mark_apart(thing);
            }
        }
        if mark.contested {
            for thing in things {
                self.mark_joined(thing, Mark::CONTESTED);
            }
        }
        let leaders: BTreeSet<Id> = things.iter().map(|thing| self.lead(thing)).collect();
        if leaders.len() < things.len() {
            for leader in leaders {
                self.check_names(&leader);
            }
        }
    }

    fn tell_apart(&mut self, things: &'a BTreeSet<Id>, mark: Mark) {
        for a in things {
            for b in things.range(a.clone()..).skip(1) {
                self.steps += 1;
                if self.steps > self.limit {
                    return;
                }
                let fact = Fact {
                    property: IS,
                    denied: true,
                    subject: a.clone(),
                    value: Key::Thing(b.clone()),
                };
                self.queue.push(Step::Fact(fact, mark));
            }
        }
    }

    // Facts

    fn name_of(&self, key: &Key) -> Option<Key> {
        matches!(key, Key::Thing(_) | Key::Text(_)).then(|| self.lead_key(key))
    }

    fn spots_of(&self, fact: &Fact<'a>) -> Vec<Spot<'a>> {
        let subject = self.lead(&fact.subject);
        let mut values = vec![None];
        values.extend(self.name_of(&fact.value).map(Some));
        let mut spots = Vec::new();
        for value in values {
            for subject in [None, Some(subject.clone())] {
                spots.push(Spot {
                    property: fact.property,
                    denied: fact.denied,
                    subject,
                    value: value.clone(),
                });
            }
        }
        spots
    }

    fn fact(&mut self, fact: Fact<'a>, mark: Mark) {
        let before = self.facts.get(&fact).copied();
        let mut mark = mark.or(before.unwrap_or_default());
        mark.contested |= self.is_contested(&fact);
        if before == Some(mark) {
            return;
        }
        self.facts.insert(fact.clone(), mark);
        if before.is_none() {
            self.meet(&fact.subject);
            if let Key::Thing(id) = &fact.value {
                self.meet(id);
            }
        }
        for spot in self.spots_of(&fact) {
            self.note(&spot);
            if before.is_none() {
                self.found
                    .entry(spot.clone())
                    .or_default()
                    .push(fact.clone());
            }
            for task in self.waiting.get(&spot).cloned().unwrap_or_default() {
                self.offer(&task, &fact);
            }
            if mark.any() {
                self.marked.insert(spot);
            }
        }
        if let (IS, Key::Thing(other)) = (fact.property, &fact.value) {
            // Sameness and difference can be read from either side.
            let mirrored = Fact {
                subject: other.clone(),
                value: Key::Thing(fact.subject.clone()),
                ..fact.clone()
            };
            self.queue.push(Step::Fact(mirrored, mark));
            if !fact.denied {
                self.join(&fact.subject, other);
                if mark.any() && fact.subject != *other {
                    self.mark_joined(other, mark);
                }
            } else if mark.any() {
                for id in [&fact.subject, other] {
                    self.mark_apart(id);
                    if mark.contested {
                        self.mark_joined(id, Mark::CONTESTED);
                    }
                }
            }
        }
        self.check(&fact);
        if !mark.any() {
            return;
        }
        for place in self.index.rules_about(fact.property) {
            if mark.contested || self.accepted.contains(&place.0) {
                self.forward(place, &fact, mark.contested);
            }
        }
        if mark.contested && STYLE.contains(&fact.property) {
            self.contest_style(&fact.subject);
        }
    }
}

impl<'a> Fact<'a> {
    fn stated(statement: &'a Statement) -> Self {
        Self {
            property: &statement.property,
            denied: statement.denied,
            subject: statement.subject.clone(),
            value: Key::of(&statement.value),
        }
    }
}

fn disputable(index: &Index) -> impl Iterator<Item = &str> {
    let properties = index.properties().map(String::as_str);
    properties.filter(|property| index.disputable(property))
}

/// The properties whose facts can contradict each other, and those from which a
/// rule leads there.
fn disputes<'a>(index: &'a Index, state: &'a State) -> BTreeSet<&'a str> {
    let mut found: BTreeSet<&str> = disputable(index).collect();
    if found.is_empty() {
        return found;
    }
    // Sameness and styles of dating can affect every fact.
    found.extend([IS, STYLE[0], STYLE[1]]);
    loop {
        let before = found.len();
        for property in index.properties() {
            let leads = |place: &Place| match state.claim(place) {
                Some(Claim::Rule(rule)) => found.contains(rule.property.as_str()),
                _ => false,
            };
            if !found.contains(property.as_str()) && index.rules_about(property).iter().any(leads) {
                found.insert(property);
            }
        }
        if found.len() == before {
            return found;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::script;
    use crate::store::Store;
    use crate::text::parse_question;
    use crate::view::Perspective;

    /// A search that reaches its limit leaves everything to the evaluation and still
    /// says what it did.
    #[test]
    fn whoever_gives_up_selects_everything() {
        let text = "on 2026-12-27\nagent A person \"A\"\n\
            claim I1 by A assumed because \"g\"\n  a p b\n\
            claim I2 by A assumed because \"g\"\n  c q d\ncommit \"1\"\n";
        let mut store = Store::in_memory();
        script::parse(text).unwrap().store(&mut store).unwrap();
        let view = View::new(store.state(), &Perspective::Open);
        let question = parse_question("find ?x where a p ?x").unwrap();
        let some = Selection::of(&view, &question);
        assert_eq!(some.usable, BTreeSet::from(["I1".into()]));
        let all = Selection::within(&view, &question, 1);
        assert_eq!(all.usable, BTreeSet::from(["I1".into(), "I2".into()]));
        assert!(all.reported.is_none() && all.steps > 1);
    }
}
