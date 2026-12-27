//! Reading the database under a stated perspective.
//!
//! Every answer names the interpretations it rests on. Answers that rest on
//! interpretations which exclude each other are never combined.

use std::collections::{BTreeMap, BTreeSet};

use super::model::*;
use super::state::State;

/// Interpretations a finding rests on, including everything they presuppose.
pub type Support = BTreeSet<InterpretationId>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Perspective {
    /// Everything put forward and neither withdrawn nor replaced.
    Open,
    /// Only what this agent has adopted and not later rejected or withdrawn. What
    /// others withdraw or replace has no effect here.
    AdoptedBy(AgentId),
}

/// Why an interpretation plays no part in a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unusable {
    Withdrawn,
    NotAdopted,
    SupersededBy(InterpretationId),
    PremiseUnusable(InterpretationId),
    /// It presupposes interpretations that exclude each other.
    Contradictory,
}

/// A value with every separate set of interpretations that leads to it. Separate
/// sets can rest on the same trace, so they are no independent evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding<T> {
    pub value: T,
    pub supports: Vec<Support>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim<V> {
    pub value: V,
    pub denied: bool,
    /// Contexts to which the claim is limited.
    pub within: BTreeSet<ContextId>,
}

/// Joins equal values and drops supports that contain a smaller one.
pub fn group<T: PartialEq>(raw: impl IntoIterator<Item = (T, Support)>) -> Vec<Finding<T>> {
    let mut findings: Vec<Finding<T>> = Vec::new();
    for (value, support) in raw {
        match findings.iter_mut().find(|finding| finding.value == value) {
            None => findings.push(Finding {
                value,
                supports: vec![support],
            }),
            Some(finding) => {
                if !finding
                    .supports
                    .iter()
                    .any(|known| known.is_subset(&support))
                {
                    finding.supports.retain(|known| !support.is_subset(known));
                    finding.supports.push(support);
                }
            }
        }
    }
    findings
}

pub struct View<'a, V> {
    state: &'a State<V>,
    exclusions: Vec<&'a Exclusion>,
    unusable: BTreeMap<InterpretationId, Unusable>,
}

impl<'a, V: ValueKind> View<'a, V> {
    pub fn new(state: &'a State<V>, perspective: &Perspective) -> Self {
        let viewer = match perspective {
            Perspective::Open => None,
            Perspective::AdoptedBy(agent) => Some(agent),
        };
        let mut view = Self {
            state,
            exclusions: state.exclusions(viewer).collect(),
            unusable: BTreeMap::new(),
        };
        let mut verdicts: BTreeMap<&InterpretationId, Verdict> = BTreeMap::new();
        for decision in state.decisions() {
            match perspective {
                // Withdrawal is final here. Whoever returns to an interpretation
                // records it again, with new grounds.
                Perspective::Open if decision.verdict == Verdict::Withdraw => {
                    verdicts.insert(&decision.interpretation, decision.verdict);
                }
                Perspective::AdoptedBy(agent) if *agent == decision.agent => {
                    verdicts.insert(&decision.interpretation, decision.verdict);
                }
                _ => {}
            }
        }
        // Later interpretations supersede earlier ones, so a pass from the end
        // knows whether the superseding one stands. One that does not stand hands
        // on its own replacement, so that a chain leaves only its last version.
        // Premises are checked afterwards: a replacement that falls with a premise
        // still replaces, because deciding otherwise can lead to a circle.
        let mut replaced: BTreeMap<&InterpretationId, &InterpretationId> = BTreeMap::new();
        for interpretation in state.interpretations().rev() {
            let id = &interpretation.id;
            let reason = match (perspective, verdicts.get(id)) {
                (_, Some(Verdict::Withdraw)) => Some(Unusable::Withdrawn),
                (Perspective::AdoptedBy(_), verdict) if verdict != Some(&Verdict::Adopt) => {
                    Some(Unusable::NotAdopted)
                }
                _ => replaced
                    .get(id)
                    .map(|by| Unusable::SupersededBy((*by).clone())),
            };
            let standing = match reason {
                None => Some(id),
                Some(reason) => {
                    view.unusable.insert(id.clone(), reason);
                    replaced.get(id).copied()
                }
            };
            if let (Some(old), Some(standing)) = (&interpretation.supersedes, standing) {
                // The latest replacement comes first and is kept.
                replaced.entry(old).or_insert(standing);
            }
        }
        for interpretation in state.interpretations() {
            let id = &interpretation.id;
            if view.unusable.contains_key(id) {
                continue;
            }
            let fallen = interpretation
                .premises
                .iter()
                .find(|premise| view.unusable.contains_key(*premise));
            if let Some(premise) = fallen {
                view.unusable
                    .insert(id.clone(), Unusable::PremiseUnusable(premise.clone()));
            } else if !view.consistent(&state.closure(id)) {
                view.unusable.insert(id.clone(), Unusable::Contradictory);
            }
        }
        view
    }

    pub fn state(&self) -> &'a State<V> {
        self.state
    }

    /// The reason an interpretation is left out, or `None` if it is in use.
    pub fn unusable(&self, id: &InterpretationId) -> Option<&Unusable> {
        self.unusable.get(id)
    }

    /// Whether all these interpretations can hold together.
    pub fn consistent(&self, support: &Support) -> bool {
        !self.excluded(support) && !self.asserts_and_denies(support)
    }

    fn excluded(&self, support: &Support) -> bool {
        self.exclusions.iter().any(|exclusion| {
            // Which members each interpretation is or replaces.
            let found: Vec<(&InterpretationId, BTreeSet<_>)> = support
                .iter()
                .map(|id| {
                    let mut members = self.state.lineage(id);
                    members.retain(|member| exclusion.members.contains(*member));
                    (id, members)
                })
                .filter(|(_, members)| !members.is_empty())
                .collect();
            found.iter().enumerate().any(|(at, (left, first))| {
                found[at + 1..].iter().any(|(right, second)| {
                    let direct =
                        exclusion.members.contains(*left) && exclusion.members.contains(*right);
                    // A replacement may have come to agree with the other side.
                    let agree = || {
                        let (left, right) = (
                            self.state.statement_of(left),
                            self.state.statement_of(right),
                        );
                        left.subject == right.subject
                            && left.property == right.property
                            && left.value == right.value
                            && left.denied == right.denied
                    };
                    first.iter().any(|m| second.iter().any(|n| m != n)) && (direct || !agree())
                })
            })
        })
    }

    fn asserts_and_denies(&self, support: &Support) -> bool {
        let statements: Vec<_> = support
            .iter()
            .map(|id| self.state.statement_of(id))
            .collect();
        statements
            .iter()
            .filter(|statement| statement.denied)
            .any(|denial| {
                statements.iter().any(|other| {
                    !other.denied
                        && other.subject == denial.subject
                        && other.property == denial.property
                        && other.value == denial.value
                        && self.state.applies(&denial.within, &other.within)
                })
            })
    }

    /// Combines two supports, or `None` if they cannot hold together.
    pub fn join(&self, left: &Support, right: &Support) -> Option<Support> {
        let joined: Support = left.union(right).cloned().collect();
        self.consistent(&joined).then_some(joined)
    }

    /// Usable interpretations that state something about a property.
    pub fn readings(
        &self,
        subject: &Subject,
        property: &str,
    ) -> impl Iterator<Item = (&'a Statement<V>, &'a Interpretation)> {
        self.state
            .interpretations()
            .filter(|interpretation| !self.unusable.contains_key(&interpretation.id))
            .map(|interpretation| (self.state.statement_of(&interpretation.id), interpretation))
            .filter(move |(statement, _)| {
                statement.subject == *subject && statement.property == property
            })
    }

    /// Usable statements about a property, each with what it rests on.
    pub fn statements(
        &self,
        subject: &Subject,
        property: &str,
    ) -> Vec<(&'a Statement<V>, Support)> {
        self.readings(subject, property)
            .map(|(statement, interpretation)| (statement, self.state.closure(&interpretation.id)))
            .collect()
    }

    /// Everything claimed about a property. Several findings mean that the
    /// database holds several answers. None means that nothing usable is recorded
    /// in this view, which says nothing about the past.
    pub fn claims(&self, subject: &Subject, property: &str) -> Vec<Finding<Claim<V>>> {
        group(
            self.statements(subject, property)
                .into_iter()
                .map(|(statement, support)| {
                    let claim = Claim {
                        value: statement.value.clone(),
                        denied: statement.denied,
                        within: statement.within.clone(),
                    };
                    (claim, support)
                }),
        )
    }

    /// The traces on which a finding ultimately rests.
    pub fn evidence(&self, support: &Support) -> BTreeSet<TraceId> {
        support
            .iter()
            .filter_map(|id| self.state.interpretation(id))
            .flat_map(|interpretation| interpretation.traces.iter().cloned())
            .collect()
    }
}
