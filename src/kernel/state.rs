//! The content of the database at one revision, and the rules a record must meet.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use super::model::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Invalid {
    Blank {
        what: &'static str,
    },
    Duplicate {
        kind: &'static str,
        id: String,
    },
    Unknown {
        kind: &'static str,
        id: String,
    },
    Value {
        statement: StatementId,
        reason: String,
    },
    Date {
        text: String,
    },
    /// Neither a trace nor a premise supports the interpretation.
    Ungrounded {
        id: InterpretationId,
    },
    /// It replaces something it presupposes, or something about another matter.
    Supersession {
        id: InterpretationId,
    },
    ExclusionTooSmall,
    /// One member presupposes the other, so excluding both would only disable it.
    ExclusionOfPremise {
        id: ExclusionId,
    },
    /// Adopting and rejecting are reserved for persons.
    MachineVerdict {
        agent: AgentId,
    },
    /// Only its author can end a contribution, or a person if a machine made it.
    NotTheirs {
        agent: AgentId,
    },
}

impl fmt::Display for Invalid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blank { what } => write!(f, "{what} must not be blank"),
            Self::Duplicate { kind, id } => write!(f, "{kind} {id:?} already exists"),
            Self::Unknown { kind, id } => write!(f, "{kind} {id:?} does not exist"),
            Self::Value { statement, reason } => write!(f, "value of {statement}: {reason}"),
            Self::Date { text } => write!(f, "{text:?} is not a date of the form YYYY-MM-DD"),
            Self::Ungrounded { id } => {
                write!(f, "interpretation {id} names neither a trace nor a premise")
            }
            Self::Supersession { id } => write!(
                f,
                "interpretation {id} may only supersede one about the same subject and property that it does not presuppose"
            ),
            Self::ExclusionOfPremise { id } => {
                write!(
                    f,
                    "exclusion {id} names an interpretation and its own premise"
                )
            }
            Self::ExclusionTooSmall => write!(f, "an exclusion needs at least two members"),
            Self::MachineVerdict { agent } => {
                write!(f, "machine {agent} can neither adopt nor reject")
            }
            Self::NotTheirs { agent } => {
                write!(
                    f,
                    "{agent} cannot withdraw, replace or release what another person made"
                )
            }
        }
    }
}

impl std::error::Error for Invalid {}

#[derive(Clone, Debug, PartialEq)]
pub struct State<V> {
    sources: BTreeMap<SourceId, Source>,
    traces: BTreeMap<TraceId, Trace>,
    agents: BTreeMap<AgentId, Agent>,
    contexts: BTreeMap<ContextId, Context>,
    statements: BTreeMap<StatementId, Statement<V>>,
    interpretations: BTreeMap<InterpretationId, Interpretation>,
    /// Interpretations in the order they were recorded. Premises and superseded
    /// interpretations always precede what refers to them.
    order: Vec<InterpretationId>,
    exclusions: BTreeMap<ExclusionId, Exclusion>,
    releases: Vec<Release>,
    decisions: Vec<Decision>,
}

impl<V> Default for State<V> {
    fn default() -> Self {
        Self {
            sources: BTreeMap::new(),
            traces: BTreeMap::new(),
            agents: BTreeMap::new(),
            contexts: BTreeMap::new(),
            statements: BTreeMap::new(),
            interpretations: BTreeMap::new(),
            order: Vec::new(),
            exclusions: BTreeMap::new(),
            releases: Vec::new(),
            decisions: Vec::new(),
        }
    }
}

fn text(value: &str, what: &'static str) -> Result<(), Invalid> {
    if value.trim().is_empty() {
        Err(Invalid::Blank { what })
    } else {
        Ok(())
    }
}

fn date(value: &str) -> Result<(), Invalid> {
    let shape = value.len() == 10
        && value.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
    if shape
        && (1..=12).contains(&value[5..7].parse::<u8>().unwrap_or(0))
        && (1..=31).contains(&value[8..].parse::<u8>().unwrap_or(0))
    {
        Ok(())
    } else {
        Err(Invalid::Date { text: value.into() })
    }
}

fn known<K: Ord + fmt::Display, T>(
    map: &BTreeMap<K, T>,
    id: &K,
    kind: &'static str,
) -> Result<(), Invalid> {
    if map.contains_key(id) {
        Ok(())
    } else {
        Err(Invalid::Unknown {
            kind,
            id: id.to_string(),
        })
    }
}

fn add<K: Ord + fmt::Display, T>(
    map: &mut BTreeMap<K, T>,
    id: K,
    record: T,
    kind: &'static str,
) -> Result<(), Invalid> {
    text(&id.to_string(), "id")?;
    if map.contains_key(&id) {
        return Err(Invalid::Duplicate {
            kind,
            id: id.to_string(),
        });
    }
    map.insert(id, record);
    Ok(())
}

impl<V: ValueKind> State<V> {
    /// Checks one record against everything recorded before it and adds it.
    pub(super) fn apply(&mut self, record: Record<V>) -> Result<(), Invalid> {
        match record {
            Record::Source(source) => {
                text(&source.title, "title")?;
                add(&mut self.sources, source.id.clone(), source, "source")
            }
            Record::Trace(trace) => {
                known(&self.sources, &trace.source, "source")?;
                text(&trace.locator, "locator")?;
                match &trace.content {
                    Content::Wording(content) | Content::Feature(content) => {
                        text(content, "content")?;
                    }
                }
                add(&mut self.traces, trace.id.clone(), trace, "trace")
            }
            Record::Agent(agent) => {
                text(&agent.name, "name")?;
                add(&mut self.agents, agent.id.clone(), agent, "agent")
            }
            Record::Context(context) => {
                text(&context.label, "label")?;
                if let Some(wider) = &context.part_of {
                    known(&self.contexts, wider, "context")?;
                }
                add(&mut self.contexts, context.id.clone(), context, "context")
            }
            Record::Statement(statement) => self.add_statement(statement),
            Record::Interpretation(interpretation) => self.add_interpretation(interpretation),
            Record::Exclusion(exclusion) => {
                text(&exclusion.grounds, "grounds")?;
                known(&self.agents, &exclusion.agent, "agent")?;
                if exclusion.members.len() < 2 {
                    return Err(Invalid::ExclusionTooSmall);
                }
                for member in &exclusion.members {
                    known(&self.interpretations, member, "interpretation")?;
                }
                for member in &exclusion.members {
                    if self
                        .closure(member)
                        .intersection(&exclusion.members)
                        .count()
                        > 1
                    {
                        return Err(Invalid::ExclusionOfPremise { id: exclusion.id });
                    }
                }
                add(
                    &mut self.exclusions,
                    exclusion.id.clone(),
                    exclusion,
                    "exclusion",
                )
            }
            Record::Release(release) => {
                text(&release.grounds, "grounds")?;
                known(&self.agents, &release.agent, "agent")?;
                known(&self.exclusions, &release.exclusion, "exclusion")?;
                if self.agents[&release.agent].kind == AgentKind::Machine {
                    self.may_end(&release.agent, &self.exclusions[&release.exclusion].agent)?;
                }
                self.releases.push(release);
                Ok(())
            }
            Record::Decision(decision) => self.add_decision(decision),
        }
    }

    fn add_statement(&mut self, statement: Statement<V>) -> Result<(), Invalid> {
        text(&statement.property, "property")?;
        match &statement.subject {
            Subject::Entity(id) => text(id.as_str(), "entity")?,
            Subject::Source(id) => known(&self.sources, id, "source")?,
            Subject::Context(id) => known(&self.contexts, id, "context")?,
        }
        let (value, subject) = (&statement.value, &statement.subject);
        value
            .validate()
            .and_then(|()| value.fits(subject, &statement.property))
            .map_err(|reason| Invalid::Value {
                statement: statement.id.clone(),
                reason,
            })?;
        for context in statement.within.iter().chain(statement.value.contexts()) {
            known(&self.contexts, context, "context")?;
        }
        for source in statement.value.sources() {
            known(&self.sources, source, "source")?;
        }
        add(
            &mut self.statements,
            statement.id.clone(),
            statement,
            "statement",
        )
    }

    fn add_interpretation(&mut self, new: Interpretation) -> Result<(), Invalid> {
        text(&new.grounds, "grounds")?;
        date(&new.made_on)?;
        known(&self.agents, &new.agent, "agent")?;
        known(&self.statements, &new.statement, "statement")?;
        for trace in &new.traces {
            known(&self.traces, trace, "trace")?;
        }
        for premise in &new.premises {
            known(&self.interpretations, premise, "interpretation")?;
        }
        if new.traces.is_empty() && new.premises.is_empty() {
            return Err(Invalid::Ungrounded { id: new.id });
        }
        if let Some(old) = &new.supersedes {
            known(&self.interpretations, old, "interpretation")?;
            self.may_end(&new.agent, &self.interpretations[old].agent)?;
            let (before, after) = (self.statement_of(old), &self.statements[&new.statement]);
            let presupposed = new
                .premises
                .iter()
                .any(|premise| self.closure(premise).contains(old));
            if presupposed || before.subject != after.subject || before.property != after.property {
                return Err(Invalid::Supersession { id: new.id });
            }
        }
        let id = new.id.clone();
        add(&mut self.interpretations, id.clone(), new, "interpretation")?;
        self.order.push(id);
        Ok(())
    }

    fn add_decision(&mut self, decision: Decision) -> Result<(), Invalid> {
        text(&decision.grounds, "grounds")?;
        date(&decision.decided_on)?;
        known(&self.agents, &decision.agent, "agent")?;
        known(
            &self.interpretations,
            &decision.interpretation,
            "interpretation",
        )?;
        if decision.verdict == Verdict::Withdraw {
            let author = &self.interpretations[&decision.interpretation].agent;
            self.may_end(&decision.agent, author)?;
        } else if self.agents[&decision.agent].kind == AgentKind::Machine {
            return Err(Invalid::MachineVerdict {
                agent: decision.agent,
            });
        }
        self.decisions.push(decision);
        Ok(())
    }

    fn may_end(&self, agent: &AgentId, author: &AgentId) -> Result<(), Invalid> {
        let kind = |id: &AgentId| self.agents[id].kind;
        let overrules = kind(agent) == AgentKind::Person && kind(author) == AgentKind::Machine;
        if agent == author || overrules {
            Ok(())
        } else {
            Err(Invalid::NotTheirs {
                agent: agent.clone(),
            })
        }
    }

    pub fn source(&self, id: &SourceId) -> Option<&Source> {
        self.sources.get(id)
    }

    pub fn trace(&self, id: &TraceId) -> Option<&Trace> {
        self.traces.get(id)
    }

    pub fn agent(&self, id: &AgentId) -> Option<&Agent> {
        self.agents.get(id)
    }

    pub fn statement(&self, id: &StatementId) -> Option<&Statement<V>> {
        self.statements.get(id)
    }

    pub fn interpretation(&self, id: &InterpretationId) -> Option<&Interpretation> {
        self.interpretations.get(id)
    }

    /// Interpretations in the order they were recorded.
    pub fn interpretations(&self) -> impl DoubleEndedIterator<Item = &Interpretation> {
        self.order.iter().map(|id| &self.interpretations[id])
    }

    /// Exclusions that bind the given agent, or everyone if none is given.
    pub fn exclusions(&self, viewer: Option<&AgentId>) -> impl Iterator<Item = &Exclusion> {
        self.exclusions.values().filter(move |exclusion| {
            !self.releases.iter().any(|release| {
                release.exclusion == exclusion.id
                    && (viewer == Some(&release.agent)
                        || self.may_end(&release.agent, &exclusion.agent).is_ok())
            })
        })
    }

    /// The interpretation and everything it replaces, directly or indirectly.
    pub(super) fn lineage(&self, id: &InterpretationId) -> BTreeSet<&InterpretationId> {
        std::iter::successors(self.interpretations.get(id), |interpretation| {
            self.interpretations
                .get(interpretation.supersedes.as_ref()?)
        })
        .map(|interpretation| &interpretation.id)
        .collect()
    }

    pub fn decisions(&self) -> &[Decision] {
        &self.decisions
    }

    /// The statement of a recorded interpretation.
    pub(super) fn statement_of(&self, id: &InterpretationId) -> &Statement<V> {
        &self.statements[&self.interpretations[id].statement]
    }

    /// The interpretation together with everything it presupposes.
    pub fn closure(&self, id: &InterpretationId) -> BTreeSet<InterpretationId> {
        let mut found = BTreeSet::new();
        let mut open = vec![id];
        while let Some(next) = open.pop() {
            if let Some(interpretation) = self.interpretations.get(next)
                && found.insert(next.clone())
            {
                open.extend(&interpretation.premises);
            }
        }
        found
    }

    /// Interpretations that presuppose the given one, directly or indirectly.
    pub fn dependents(&self, id: &InterpretationId) -> BTreeSet<InterpretationId> {
        let mut found = BTreeSet::new();
        for interpretation in self.interpretations() {
            if interpretation
                .premises
                .iter()
                .any(|premise| premise == id || found.contains(premise))
            {
                found.insert(interpretation.id.clone());
            }
        }
        found
    }

    /// Whether a statement limited to `scope` applies to something in `place`.
    /// Every context of the scope must be one of the places or contain one.
    pub fn applies(&self, scope: &BTreeSet<ContextId>, place: &BTreeSet<ContextId>) -> bool {
        scope.iter().all(|wanted| {
            place.iter().any(|start| {
                let mut at = Some(start);
                while let Some(id) = at {
                    if id == wanted {
                        return true;
                    }
                    at = self
                        .contexts
                        .get(id)
                        .and_then(|context| context.part_of.as_ref());
                }
                false
            })
        })
    }
}
