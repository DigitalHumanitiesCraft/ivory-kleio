//! Decides which interpretations count in a stated perspective.

use std::collections::{BTreeMap, BTreeSet};

use crate::record::*;
use crate::state::State;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Perspective {
    /// Everything put forward and neither withdrawn nor replaced.
    Open,
    /// Only what this agent has adopted and not later rejected or withdrawn. What
    /// others withdraw or replace has no effect here.
    AdoptedBy(Id),
}

/// Why an interpretation plays no part in a view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unusable {
    Withdrawn,
    /// The question asks what follows without it.
    SetAside,
    NotAdopted,
    SupersededBy(Id),
    PremiseUnusable(Id),
}

/// Interpretations of which no two hold together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub members: BTreeSet<Id>,
    pub exhaustive: bool,
}

pub struct View<'a> {
    state: &'a State,
    unusable: BTreeMap<Id, Unusable>,
    choices: Vec<Choice>,
    unknown: Option<Id>,
}

impl<'a> View<'a> {
    pub fn new(state: &'a State, perspective: &Perspective) -> Self {
        Self::without(state, perspective, &BTreeSet::new())
    }

    /// The view that would result if these interpretations had been withdrawn.
    pub fn without(state: &'a State, perspective: &Perspective, set_aside: &BTreeSet<Id>) -> Self {
        let mut unusable: BTreeMap<Id, Unusable> = BTreeMap::new();
        let mut verdicts: BTreeMap<&Id, Verdict> = BTreeMap::new();
        for decision in state.decisions() {
            let counts = match perspective {
                // Withdrawal is final here. Whoever returns to an interpretation
                // records it again, with new grounds.
                Perspective::Open => decision.verdict == Verdict::Withdraw,
                Perspective::AdoptedBy(agent) => *agent == decision.agent,
            };
            if counts {
                verdicts.insert(&decision.interpretation, decision.verdict);
            }
        }
        // Later interpretations supersede earlier ones, so a pass from the end
        // knows whether the superseding one stands. One that does not stand hands
        // on its own replacement, so that a chain leaves only its last version.
        // Premises are checked afterwards: a replacement that falls with a premise
        // still replaces, because deciding otherwise can lead to a circle.
        let mut replaced: BTreeMap<&Id, &Id> = BTreeMap::new();
        for interpretation in state.interpretations().rev() {
            let id = &interpretation.id;
            let reason = match (perspective, verdicts.get(id)) {
                _ if set_aside.contains(id) => Some(Unusable::SetAside),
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
                    unusable.insert(id.clone(), reason);
                    replaced.get(id).copied()
                }
            };
            if let (Some(old), Some(standing)) = (&interpretation.supersedes, standing) {
                // The latest replacement comes first and is kept.
                replaced.entry(old).or_insert(standing);
            }
        }
        for interpretation in state.interpretations() {
            let fallen = interpretation
                .premises
                .iter()
                .find(|premise| unusable.contains_key(*premise));
            if let (false, Some(premise)) = (unusable.contains_key(&interpretation.id), fallen) {
                unusable.insert(
                    interpretation.id.clone(),
                    Unusable::PremiseUnusable(premise.clone()),
                );
            }
        }
        let viewer = match perspective {
            Perspective::Open => None,
            Perspective::AdoptedBy(agent) => Some(agent),
        };
        let choices = state
            .alternatives(viewer)
            .map(|choice| Choice {
                members: choice
                    .members
                    .iter()
                    .map(|member| match unusable.get(member) {
                        Some(Unusable::SupersededBy(by)) => by,
                        _ => member,
                    })
                    .filter(|member| !unusable.contains_key(*member))
                    .cloned()
                    .collect(),
                exhaustive: choice.exhaustive,
            })
            // The last one left of an open list may still not hold, except for
            // someone who has adopted it.
            .filter(|choice| {
                let open = !choice.exhaustive && viewer.is_none();
                choice.members.len() > usize::from(!open)
            })
            .collect();
        let unknown = viewer
            .filter(|agent| state.agent(agent).is_none())
            .or_else(|| {
                set_aside
                    .iter()
                    .find(|id| state.interpretation(id).is_none())
            })
            .cloned();
        Self {
            state,
            unusable,
            choices,
            unknown,
        }
    }

    pub fn state(&self) -> &'a State {
        self.state
    }

    /// A name in the perspective that no record introduces. Its view would be empty
    /// and look like silence of the sources.
    pub fn unknown(&self) -> Option<&Id> {
        self.unknown.as_ref()
    }

    /// The reason an interpretation is left out, or `None` if it is in use.
    pub fn unusable(&self, id: &Id) -> Option<&Unusable> {
        self.unusable.get(id)
    }

    pub fn usable(&self) -> BTreeSet<Id> {
        self.state
            .interpretations()
            .map(|interpretation| &interpretation.id)
            .filter(|id| !self.unusable.contains_key(*id))
            .cloned()
            .collect()
    }

    /// Choices that are still open among the usable interpretations.
    pub fn choices(&self) -> &[Choice] {
        &self.choices
    }
}
