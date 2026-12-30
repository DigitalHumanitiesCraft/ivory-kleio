//! The content of the database at one revision, and the rules a record must meet.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use crate::calendar::Calendar;
use crate::evaluate::IS;
use crate::index::{Index, Pattern, Place, Use};
use crate::record::*;
use crate::value::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Invalid {
    Blank(&'static str),
    Duplicate(Id),
    Unknown {
        kind: &'static str,
        id: Id,
    },
    Value(String),
    Date(String),
    /// It names neither a trace nor a premise and does not say so.
    Ungrounded(Id),
    NoClaim(Id),
    ReplacesItsPremise(Id),
    TooFewMembers(Id),
    /// A variable is used before a condition gives it a value.
    Unbound(String),
    /// A result is given to a variable that already has a value.
    Rebound(String),
    /// Brackets, sums or counts are nested more deeply than can be read safely.
    TooDeep,
    /// The notation has no way to write it, for instance a name with a space.
    Unwritable,
    /// Two names belong to one thing everywhere or nowhere.
    LimitedIdentity,
    /// Something other than a thing stands where only a thing can.
    NotAThing(String),
    /// Adopting and rejecting are reserved for persons.
    MachineVerdict(Id),
    /// Only its author can end a contribution, or a person if a machine made it.
    NotTheirs(Id),
    /// Alternatives are adopted or released, and have no other verdict.
    NoVerdict(Id),
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blank(what) => write!(f, "{what} must not be blank"),
            Self::Duplicate(id) => write!(f, "{id} already exists"),
            Self::Unknown { kind, id } => write!(f, "{kind} {id} does not exist"),
            Self::Value(reason) => write!(f, "{reason}"),
            Self::Date(text) => write!(f, "{text:?} is not a date of the form YYYY-MM-DD"),
            Self::Ungrounded(id) => write!(
                f,
                "{id} names neither a trace nor a premise and is not marked as assumed"
            ),
            Self::NoClaim(id) => write!(f, "{id} claims nothing"),
            Self::ReplacesItsPremise(id) => write!(f, "{id} replaces what it presupposes"),
            Self::TooFewMembers(id) => write!(f, "{id} needs at least two members"),
            Self::Unbound(name) => write!(f, "?{name} is used before it has a value"),
            Self::Rebound(name) => write!(f, "?{name} already has a value"),
            Self::TooDeep => write!(f, "this is nested too deeply"),
            Self::Unwritable => write!(f, "this cannot be written in the notation"),
            Self::LimitedIdentity => write!(f, "identity cannot be limited to a context"),
            Self::NotAThing(what) => write!(f, "{what} must be a thing or a variable"),
            Self::MachineVerdict(id) => write!(f, "machine {id} can neither adopt nor reject"),
            Self::NoVerdict(id) => {
                write!(f, "{id} is a choice, which can only be adopted or released")
            }
            Self::NotTheirs(id) => write!(
                f,
                "{id} cannot withdraw, replace or release what another person made"
            ),
        }
    }
}

impl std::error::Error for Invalid {}

/// Place in the confirmed history, independent of any date supplied by an author.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct RecordLocation {
    pub revision: usize,
    pub position: usize,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    locations: BTreeMap<Id, RecordLocation>,
    sources: BTreeMap<Id, Source>,
    traces: BTreeMap<Id, Trace>,
    agents: BTreeMap<Id, Agent>,
    contexts: BTreeMap<Id, Context>,
    reported: BTreeMap<Id, Statement>,
    /// In the order they were recorded. Premises and replaced interpretations always
    /// precede what refers to them.
    interpretations: Vec<Interpretation>,
    /// Where each of them stands.
    positions: BTreeMap<Id, usize>,
    alternatives: BTreeMap<Id, Alternatives>,
    releases: Vec<Release>,
    decisions: Vec<Decision>,
    // Events have no IDs. The indexes used by Use distinguish even identical events.
    release_locations: Vec<RecordLocation>,
    decision_locations: Vec<RecordLocation>,
    index: Index,
}

fn text(value: &str, what: &'static str) -> Result<(), Invalid> {
    if value.trim().is_empty() {
        Err(Invalid::Blank(what))
    } else {
        Ok(())
    }
}

fn date(value: &str) -> Result<(), Invalid> {
    let number = |range: std::ops::Range<usize>| value.get(range)?.parse::<u8>().ok();
    let shape = value.len() == 10
        && value.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if shape
        && let (Ok(year), Some(month), Some(day)) =
            (value[..4].parse(), number(5..7), number(8..10))
        && (1..=12).contains(&month)
        && (1..=Calendar::Gregorian.days_in_month(year, month)).contains(&day)
    {
        Ok(())
    } else {
        Err(Invalid::Date(value.into()))
    }
}

fn known<T>(map: &BTreeMap<Id, T>, id: &Id, kind: &'static str) -> Result<(), Invalid> {
    if map.contains_key(id) {
        Ok(())
    } else {
        Err(Invalid::Unknown {
            kind,
            id: id.clone(),
        })
    }
}

impl State {
    /// Checks one record against everything recorded before it and adds it.
    pub(crate) fn apply(
        &mut self,
        record: Record,
        location: RecordLocation,
    ) -> Result<(), Invalid> {
        match record {
            Record::Source(source) => {
                text(&source.title, "title")?;
                self.claim_id(&source.id, location)?;
                self.sources.insert(source.id.clone(), source);
            }
            Record::Trace(trace) => {
                known(&self.sources, &trace.source, "source")?;
                text(&trace.locator, "locator")?;
                text(&trace.content, "content")?;
                self.claim_id(&trace.id, location)?;
                self.index
                    .used_by(&trace.source, Use::Trace(trace.id.clone()));
                self.traces.insert(trace.id.clone(), trace);
            }
            Record::Agent(agent) => {
                text(&agent.name, "name")?;
                self.claim_id(&agent.id, location)?;
                self.agents.insert(agent.id.clone(), agent);
            }
            Record::Context(context) => {
                text(&context.label, "label")?;
                if let Some(wider) = &context.part_of {
                    known(&self.contexts, wider, "context")?;
                }
                self.claim_id(&context.id, location)?;
                self.contexts.insert(context.id.clone(), context);
            }
            Record::Reported { id, statement } => {
                self.check_statement(&statement)?;
                self.claim_id(&id, location)?;
                self.index.add_reported(&id, &statement);
                self.reported.insert(id, statement);
            }
            Record::Interpretation(new) => {
                self.check_interpretation(&new)?;
                self.claim_id(&new.id, location)?;
                self.index.add(&new);
                self.positions
                    .insert(new.id.clone(), self.interpretations.len());
                self.interpretations.push(new);
            }
            Record::Alternatives(new) => {
                text(&new.grounds, "grounds")?;
                known(&self.agents, &new.agent, "agent")?;
                for member in &new.members {
                    known(&self.positions, member, "interpretation")?;
                }
                if new.members.len() < 2 {
                    return Err(Invalid::TooFewMembers(new.id));
                }
                self.claim_id(&new.id, location)?;
                for member in &new.members {
                    self.index
                        .used_by(member, Use::Alternatives(new.id.clone()));
                }
                self.alternatives.insert(new.id.clone(), new);
            }
            Record::Release(release) => {
                text(&release.grounds, "grounds")?;
                known(&self.agents, &release.agent, "agent")?;
                known(&self.alternatives, &release.alternatives, "choice")?;
                if self.agents[&release.agent].kind == AgentKind::Machine {
                    self.may_end(
                        &release.agent,
                        &self.alternatives[&release.alternatives].agent,
                    )?;
                }
                let place = Use::Release(self.releases.len());
                self.index.used_by(&release.alternatives, place);
                self.releases.push(release);
                self.release_locations.push(location);
            }
            Record::Decision(decision) => {
                self.check_decision(&decision)?;
                let place = Use::Decision(self.decisions.len());
                self.index.used_by(&decision.about, place);
                self.decisions.push(decision);
                self.decision_locations.push(location);
            }
        }
        Ok(())
    }

    fn claim_id(&mut self, id: &Id, location: RecordLocation) -> Result<(), Invalid> {
        text(id.as_str(), "id")?;
        if let std::collections::btree_map::Entry::Vacant(slot) = self.locations.entry(id.clone()) {
            slot.insert(location);
            Ok(())
        } else {
            Err(Invalid::Duplicate(id.clone()))
        }
    }

    fn check_value(&self, value: &Value) -> Result<(), Invalid> {
        value.validate().map_err(Invalid::Value)?;
        if let Value::Thing(id) = value {
            text(id.as_str(), "id")?;
        }
        value
            .context()
            .map_or(Ok(()), |id| known(&self.contexts, id, "context"))
    }

    fn check_statement(&self, statement: &Statement) -> Result<(), Invalid> {
        text(&statement.property, "property")?;
        text(statement.subject.as_str(), "subject")?;
        identity(&statement.property, &statement.within)?;
        self.check_value(&statement.value)?;
        for context in &statement.within {
            known(&self.contexts, context, "context")?;
        }
        Ok(())
    }

    fn check_interpretation(&self, new: &Interpretation) -> Result<(), Invalid> {
        text(&new.grounds, "grounds")?;
        date(&new.made_on)?;
        known(&self.agents, &new.agent, "agent")?;
        for trace in &new.traces {
            known(&self.traces, trace, "trace")?;
        }
        for premise in &new.premises {
            known(&self.positions, premise, "interpretation")?;
        }
        if new.traces.is_empty() && new.premises.is_empty() && !new.assumed {
            return Err(Invalid::Ungrounded(new.id.clone()));
        }
        if new.claims.is_empty() {
            return Err(Invalid::NoClaim(new.id.clone()));
        }
        for claim in &new.claims {
            match claim {
                Claim::Statement(statement) => self.check_statement(statement)?,
                Claim::Rule(rule) => self.check_rule(rule)?,
                Claim::Single(property) => text(property, "property")?,
                Claim::Distinct(things) if things.len() < 2 => {
                    return Err(Invalid::TooFewMembers(new.id.clone()));
                }
                Claim::Distinct(_) => {}
                Claim::Disjoint(contexts) => {
                    if contexts.len() < 2 {
                        return Err(Invalid::TooFewMembers(new.id.clone()));
                    }
                    for context in contexts {
                        known(&self.contexts, context, "context")?;
                    }
                }
                Claim::Complete {
                    subject,
                    property,
                    value,
                } => {
                    text(property, "property")?;
                    thing(subject, "the subject")?;
                    let mut any = BTreeSet::new();
                    self.bind(subject, &mut any)?;
                    self.bind(value, &mut any)?;
                }
            }
        }
        if let Some(old) = &new.supersedes {
            known(&self.positions, old, "interpretation")?;
            self.may_end(&new.agent, self.author(old))?;
            if self.closures(&new.premises).contains(old) {
                return Err(Invalid::ReplacesItsPremise(new.id.clone()));
            }
        }
        Ok(())
    }

    fn check_rule(&self, rule: &Rule) -> Result<(), Invalid> {
        // First, because the other checks go down as deep as the value does.
        if rule.value.depth() > MAX_DEPTH {
            return Err(Invalid::TooDeep);
        }
        let mut bound = BTreeSet::new();
        self.check_conditions(&rule.conditions, &mut bound)?;
        text(&rule.property, "property")?;
        thing(&rule.subject, "the subject")?;
        self.check_term(&rule.subject, &bound)?;
        self.check_expression(&rule.value, &bound)?;
        identity(&rule.property, &rule.within)?;
        for context in &rule.within {
            known(&self.contexts, context, "context")?;
        }
        Ok(())
    }

    /// Checks that every variable has a value where it is used. Conditions are
    /// evaluated in the order in which they are written.
    pub(crate) fn check_conditions(
        &self,
        conditions: &[Condition],
        bound: &mut BTreeSet<String>,
    ) -> Result<(), Invalid> {
        if depth_of(conditions) > MAX_DEPTH {
            return Err(Invalid::TooDeep);
        }
        let give = |name: &String, bound: &mut BTreeSet<String>| {
            if bound.insert(name.clone()) {
                Ok(())
            } else {
                Err(Invalid::Rebound(name.clone()))
            }
        };
        for condition in conditions {
            match condition {
                Condition::Stated {
                    subject,
                    property,
                    value,
                    within,
                    ..
                } => {
                    text(property, "property")?;
                    thing(subject, "the subject")?;
                    self.bind(subject, bound)?;
                    self.bind_expression(value, bound)?;
                    if let Some(context) = within {
                        known(&self.contexts, context, "context")?;
                    }
                }
                Condition::Compared(left, _, right) => {
                    self.check_expression(left, bound)?;
                    self.check_expression(right, bound)?;
                }
                Condition::Named(name, value) => {
                    self.check_expression(value, bound)?;
                    give(name, bound)?;
                }
                Condition::Count {
                    result,
                    counted,
                    of,
                } => {
                    if of.is_empty() {
                        return Err(Invalid::Blank("what is counted"));
                    }
                    let mut inner = bound.clone();
                    self.check_conditions(of, &mut inner)?;
                    self.check_term(counted, &inner)?;
                    give(result, bound)?;
                }
                Condition::Sum {
                    result,
                    item,
                    property,
                    within,
                    of,
                } => {
                    text(property, "property")?;
                    thing(item, "what is added")?;
                    if of.is_empty() {
                        return Err(Invalid::Blank("what is added"));
                    }
                    if let Some(context) = within {
                        known(&self.contexts, context, "context")?;
                    }
                    let mut inner = bound.clone();
                    self.check_conditions(of, &mut inner)?;
                    self.check_term(item, &inner)?;
                    give(result, bound)?;
                }
            }
        }
        Ok(())
    }

    fn check_term(&self, term: &Term, bound: &BTreeSet<String>) -> Result<(), Invalid> {
        match term {
            Term::Fixed(value) => self.check_value(value),
            Term::Variable(name) if bound.contains(name) => Ok(()),
            Term::Variable(name) => Err(Invalid::Unbound(name.clone())),
        }
    }

    fn check_expression(
        &self,
        expression: &Expression,
        bound: &BTreeSet<String>,
    ) -> Result<(), Invalid> {
        match expression {
            Expression::Term(term) => self.check_term(term, bound),
            Expression::Apply(function, arguments) => {
                let wanted = match function {
                    Function::From | Function::Until => 1,
                    _ => 2,
                };
                if arguments.len() != wanted {
                    return Err(Invalid::Value(format!(
                        "{function:?} needs {wanted} values"
                    )));
                }
                arguments
                    .iter()
                    .try_for_each(|argument| self.check_expression(argument, bound))
            }
            Expression::InUnit(number, unit) => {
                self.check_unit(unit)?;
                self.check_term(unit, bound)?;
                self.check_expression(number, bound)
            }
        }
    }

    fn check_unit(&self, unit: &Term) -> Result<(), Invalid> {
        match unit {
            Term::Fixed(Value::Thing(id)) => known(&self.contexts, id, "context"),
            Term::Fixed(_) => Err(Invalid::NotAThing("a unit".into())),
            Term::Variable(_) => Ok(()),
        }
    }

    fn bind(&self, term: &Term, bound: &mut BTreeSet<String>) -> Result<(), Invalid> {
        match term {
            Term::Fixed(value) => self.check_value(value),
            Term::Variable(name) => {
                bound.insert(name.clone());
                Ok(())
            }
        }
    }

    fn bind_expression(
        &self,
        expression: &Expression,
        bound: &mut BTreeSet<String>,
    ) -> Result<(), Invalid> {
        match expression {
            Expression::Term(term) => self.bind(term, bound),
            Expression::InUnit(number, unit) => {
                self.check_unit(unit)?;
                self.bind(unit, bound)?;
                self.bind_expression(number, bound)
            }
            Expression::Apply(..) => self.check_expression(expression, bound),
        }
    }

    fn check_decision(&self, decision: &Decision) -> Result<(), Invalid> {
        text(&decision.grounds, "grounds")?;
        date(&decision.decided_on)?;
        known(&self.agents, &decision.agent, "agent")?;
        let alternatives = self.alternatives.contains_key(&decision.about);
        if alternatives && decision.verdict != Verdict::Adopt {
            return Err(Invalid::NoVerdict(decision.about.clone()));
        }
        if !alternatives {
            known(&self.positions, &decision.about, "interpretation")?;
        }
        if decision.verdict == Verdict::Withdraw {
            self.may_end(&decision.agent, self.author(&decision.about))
        } else if self.agents[&decision.agent].kind == AgentKind::Machine {
            Err(Invalid::MachineVerdict(decision.agent.clone()))
        } else {
            Ok(())
        }
    }

    fn author(&self, id: &Id) -> &Id {
        &self.interpretations[self.positions[id]].agent
    }

    fn may_end(&self, agent: &Id, author: &Id) -> Result<(), Invalid> {
        let kind = |id: &Id| self.agents[id].kind;
        let overrules = kind(agent) == AgentKind::Person && kind(author) == AgentKind::Machine;
        if agent == author || overrules {
            Ok(())
        } else {
            Err(Invalid::NotTheirs(agent.clone()))
        }
    }

    /// Whether a record with this id exists.
    pub fn contains(&self, id: &Id) -> bool {
        self.locations.contains_key(id)
    }

    pub(crate) fn recorded_at(&self, id: &Id) -> RecordLocation {
        self.locations[id]
    }

    pub(crate) fn decision_location(&self, index: usize) -> RecordLocation {
        self.decision_locations[index]
    }

    pub(crate) fn release_location(&self, index: usize) -> RecordLocation {
        self.release_locations[index]
    }

    pub fn has_context(&self, id: &Id) -> bool {
        self.contexts.contains_key(id)
    }

    pub(crate) fn context(&self, id: &Id) -> Option<&Context> {
        self.contexts.get(id)
    }

    pub(crate) fn contexts(&self) -> impl Iterator<Item = &Id> {
        self.contexts.keys()
    }

    pub fn source(&self, id: &Id) -> Option<&Source> {
        self.sources.get(id)
    }

    pub fn trace(&self, id: &Id) -> Option<&Trace> {
        self.traces.get(id)
    }

    pub fn agent(&self, id: &Id) -> Option<&Agent> {
        self.agents.get(id)
    }

    pub fn interpretation(&self, id: &Id) -> Option<&Interpretation> {
        self.positions.get(id).map(|at| &self.interpretations[*at])
    }

    /// Interpretations in the order they were recorded.
    pub fn interpretations(&self) -> impl DoubleEndedIterator<Item = &Interpretation> {
        self.interpretations.iter()
    }

    /// These interpretations in the order they were recorded.
    pub(crate) fn in_order<'b>(
        &self,
        ids: impl IntoIterator<Item = &'b Id>,
    ) -> Vec<&Interpretation> {
        let found: BTreeSet<usize> = ids
            .into_iter()
            .filter_map(|id| self.positions.get(id).copied())
            .collect();
        let found = found.into_iter();
        found.map(|at| &self.interpretations[at]).collect()
    }

    pub(crate) fn index(&self) -> &Index {
        &self.index
    }

    /// The claim at a place that a search has found.
    pub fn claim(&self, (id, at): &Place) -> Option<&Claim> {
        self.interpretation(id)?.claims.get(*at)
    }

    /// The statements that fit a pattern, whether or not they still count.
    pub fn statements(&self, wanted: &Pattern) -> Vec<Place> {
        self.index
            .statements(wanted, |place| match self.claim(place) {
                Some(Claim::Statement(statement)) => Some(statement.value.clone()),
                _ => None,
            })
    }

    /// Everything that uses a record, in the order it was recorded.
    pub fn uses(&self, id: &Id) -> &[Use] {
        self.index.uses(id)
    }

    pub fn decisions(&self) -> &[Decision] {
        &self.decisions
    }

    pub fn releases(&self) -> &[Release] {
        &self.releases
    }

    /// Statements that nobody vouches for.
    pub fn reported(&self) -> &BTreeMap<Id, Statement> {
        &self.reported
    }

    pub fn choice(&self, id: &Id) -> Option<&Alternatives> {
        self.alternatives.get(id)
    }

    /// Whether a choice binds the given agent, or the open view if none is given.
    pub fn binds(&self, choice: &Alternatives, viewer: Option<&Id>) -> bool {
        let uses = self.index.uses(&choice.id);
        let released = |counts: &dyn Fn(&Id) -> bool| {
            uses.iter().any(|one| match one {
                Use::Release(at) => counts(&self.releases[*at].agent),
                _ => false,
            })
        };
        if let Some(viewer) = viewer {
            if released(&|agent| agent == viewer) {
                return false;
            }
            let adopted = |one: &Use| match one {
                Use::Decision(at) => self.decisions[*at].agent == *viewer,
                _ => false,
            };
            if uses.iter().any(adopted) {
                return true;
            }
            // A machine must not divide what a person has adopted.
            if self.agents[&choice.agent].kind == AgentKind::Machine {
                return false;
            }
        }
        !released(&|agent| self.may_end(agent, &choice.agent).is_ok())
    }

    /// The interpretation together with everything it presupposes.
    pub fn closure(&self, id: &Id) -> BTreeSet<Id> {
        self.closures([id])
    }

    fn closures<'a>(&'a self, ids: impl IntoIterator<Item = &'a Id>) -> BTreeSet<Id> {
        let mut found = BTreeSet::new();
        let mut open: Vec<&Id> = ids.into_iter().collect();
        while let Some(next) = open.pop() {
            if let Some(interpretation) = self.interpretation(next)
                && found.insert(next.clone())
            {
                open.extend(&interpretation.premises);
            }
        }
        found
    }

    /// Whether something limited to `scope` applies to something in `place`.
    /// Every context of the scope must be one of the places or contain one.
    pub fn applies(&self, scope: &BTreeSet<Id>, place: &BTreeSet<Id>) -> bool {
        scope
            .iter()
            .all(|wanted| place.iter().any(|start| self.belongs(start, wanted)))
    }

    /// Whether a context is another one or belongs to it.
    pub fn belongs(&self, context: &Id, wider: &Id) -> bool {
        self.widening(context).any(|id| id == wider)
    }

    /// The context and all to which it belongs.
    pub(crate) fn widening<'a>(&'a self, context: &'a Id) -> impl Iterator<Item = &'a Id> {
        std::iter::successors(Some(context), |id| {
            self.contexts
                .get(*id)
                .and_then(|context| context.part_of.as_ref())
        })
    }
}

/// Keeps a commit within what the reader of the file accepts.
const MAX_DEPTH: usize = 32;

fn depth_of(conditions: &[Condition]) -> usize {
    let deepest = conditions.iter().map(|condition| match condition {
        Condition::Stated { value, .. } | Condition::Named(_, value) => value.depth(),
        Condition::Compared(left, _, right) => left.depth().max(right.depth()),
        Condition::Count { of, .. } | Condition::Sum { of, .. } => 1 + depth_of(of),
    });
    deepest.max().unwrap_or(0)
}

fn identity(property: &str, within: &BTreeSet<Id>) -> Result<(), Invalid> {
    if property == IS && !within.is_empty() {
        Err(Invalid::LimitedIdentity)
    } else {
        Ok(())
    }
}

fn thing(term: &Term, what: &str) -> Result<(), Invalid> {
    match term {
        Term::Fixed(Value::Thing(_)) | Term::Variable(_) => Ok(()),
        Term::Fixed(_) => Err(Invalid::NotAThing(what.into())),
    }
}
