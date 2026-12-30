//! Decides which interpretations count in a stated perspective.

use std::collections::{BTreeMap, BTreeSet};

use crate::index::Use;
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

/// What an agent asks from. It decides about single interpretations without a pass
/// over all of them.
pub struct View<'a> {
    state: &'a State,
    perspective: Perspective,
    /// Taken as withdrawn.
    set_aside: BTreeSet<Id>,
}

/// The verdict of a view on a number of interpretations.
#[derive(Clone, Debug, Default)]
pub(crate) struct Standing {
    decided: BTreeSet<Id>,
    unusable: BTreeMap<Id, Unusable>,
    /// Open choices by the record that states them.
    choices: BTreeMap<Id, Choice>,
    /// Open choices by their members.
    member_of: BTreeMap<Id, Vec<Id>>,
}

impl<'a> View<'a> {
    pub fn new(state: &'a State, perspective: &Perspective) -> Self {
        Self::without(state, perspective, &BTreeSet::new())
    }

    /// The view that would result if these interpretations had been withdrawn.
    pub fn without(state: &'a State, perspective: &Perspective, set_aside: &BTreeSet<Id>) -> Self {
        Self {
            state,
            perspective: perspective.clone(),
            set_aside: set_aside.clone(),
        }
    }

    pub fn state(&self) -> &'a State {
        self.state
    }

    pub(crate) fn perspective(&self) -> &Perspective {
        &self.perspective
    }

    pub(crate) fn set_aside(&self) -> &BTreeSet<Id> {
        &self.set_aside
    }

    fn viewer(&self) -> Option<&Id> {
        match &self.perspective {
            Perspective::Open => None,
            Perspective::AdoptedBy(agent) => Some(agent),
        }
    }

    /// A name in the perspective that no record introduces. Its view would be empty
    /// and look like silence of the sources.
    pub fn unknown(&self) -> Option<&Id> {
        self.viewer()
            .filter(|agent| self.state.agent(agent).is_none())
            .or_else(|| {
                let mut names = self.set_aside.iter();
                names.find(|id| self.state.interpretation(id).is_none())
            })
    }

    /// The reason an interpretation is left out, or `None` if it is in use.
    pub fn unusable(&self, id: &Id) -> Option<Unusable> {
        let mut standing = Standing::default();
        standing.decide(self, [id]);
        standing.unusable.remove(id)
    }

    pub fn usable(&self) -> BTreeSet<Id> {
        self.whole().usable()
    }

    pub(crate) fn whole(&self) -> Standing {
        let mut standing = Standing::default();
        standing.decide(self, self.state.interpretations().map(|one| &one.id));
        standing
    }

    /// The last verdict that counts in this view.
    fn verdict(&self, id: &Id) -> Option<Verdict> {
        let decisions = self
            .state
            .uses(id)
            .iter()
            .rev()
            .filter_map(|one| match one {
                Use::Decision(at) => Some(&self.state.decisions()[*at]),
                _ => None,
            });
        let mut counting = decisions.filter(|decision| match &self.perspective {
            // Withdrawal is final here. Whoever returns to an interpretation
            // records it again, with new grounds.
            Perspective::Open => decision.verdict == Verdict::Withdraw,
            Perspective::AdoptedBy(agent) => *agent == decision.agent,
        });
        counting.next().map(|decision| decision.verdict)
    }
}

impl Standing {
    pub(crate) fn exclusions(&self) -> &BTreeMap<Id, Unusable> {
        &self.unusable
    }

    /// Decides about these interpretations and about all on which that depends.
    /// Returns those that are new.
    pub(crate) fn decide<'b>(
        &mut self,
        view: &View,
        ids: impl IntoIterator<Item = &'b Id>,
    ) -> Vec<Id> {
        let state = view.state;
        let mut new: BTreeSet<&Id> = BTreeSet::new();
        let mut choices: BTreeSet<&Id> = BTreeSet::new();
        let mut open: Vec<&Id> = ids.into_iter().collect();
        while let Some(id) = open.pop() {
            let Some(interpretation) = state.interpretation(id) else {
                continue;
            };
            if self.decided.contains(id) || !new.insert(&interpretation.id) {
                continue;
            }
            open.extend(&interpretation.premises);
            open.extend(&interpretation.supersedes);
            for one in state.uses(id) {
                match one {
                    Use::Interpretation(by) => {
                        let replaces = |by: &Interpretation| by.supersedes.as_ref() == Some(id);
                        open.extend(
                            state
                                .interpretation(by)
                                .filter(|by| replaces(by))
                                .map(|by| &by.id),
                        );
                    }
                    Use::Alternatives(choice) if choices.insert(choice) => {
                        open.extend(state.choice(choice).iter().flat_map(|one| &one.members));
                    }
                    _ => {}
                }
            }
        }
        let ordered = state.in_order(new);
        // Later interpretations supersede earlier ones, so a pass from the end
        // knows whether the superseding one stands. One that does not stand hands
        // on its own replacement, so that a chain leaves only its last version.
        // Premises are checked afterwards: a replacement that falls with a premise
        // still replaces, because deciding otherwise can lead to a circle.
        let mut replaced: BTreeMap<&Id, &Id> = BTreeMap::new();
        for interpretation in ordered.iter().rev() {
            let id = &interpretation.id;
            let reason = match (&view.perspective, view.verdict(id)) {
                _ if view.set_aside.contains(id) => Some(Unusable::SetAside),
                (_, Some(Verdict::Withdraw)) => Some(Unusable::Withdrawn),
                (Perspective::AdoptedBy(_), verdict) if verdict != Some(Verdict::Adopt) => {
                    Some(Unusable::NotAdopted)
                }
                _ => replaced
                    .get(id)
                    .map(|by| Unusable::SupersededBy((*by).clone())),
            };
            let standing = match reason {
                None => Some(id),
                Some(reason) => {
                    self.unusable.insert(id.clone(), reason);
                    replaced.get(id).copied()
                }
            };
            if let (Some(old), Some(standing)) = (&interpretation.supersedes, standing) {
                // The latest replacement comes first and is kept.
                replaced.entry(old).or_insert(standing);
            }
        }
        for interpretation in &ordered {
            let mut premises = interpretation.premises.iter();
            let fallen = premises.find(|premise| self.unusable.contains_key(*premise));
            if let (false, Some(premise)) = (self.unusable.contains_key(&interpretation.id), fallen)
            {
                self.unusable.insert(
                    interpretation.id.clone(),
                    Unusable::PremiseUnusable(premise.clone()),
                );
            }
        }
        let viewer = view.viewer();
        for choice in choices.into_iter().filter_map(|id| state.choice(id)) {
            let members: BTreeSet<Id> = choice
                .members
                .iter()
                .map(|member| replaced.get(member).copied().unwrap_or(member))
                .filter(|member| !self.unusable.contains_key(*member))
                .cloned()
                .collect();
            // The last one left of an open list may still not hold, except for
            // someone who has adopted it.
            let open = !choice.exhaustive && viewer.is_none();
            if members.len() > usize::from(!open) && state.binds(choice, viewer) {
                for member in &members {
                    let known = self.member_of.entry(member.clone()).or_default();
                    known.push(choice.id.clone());
                }
                let exhaustive = choice.exhaustive;
                self.choices.insert(
                    choice.id.clone(),
                    Choice {
                        members,
                        exhaustive,
                    },
                );
            }
        }
        let new: Vec<Id> = ordered.iter().map(|one| one.id.clone()).collect();
        self.decided.extend(new.iter().cloned());
        new
    }

    /// Whether an interpretation has been decided about and is in use.
    pub(crate) fn uses(&self, id: &Id) -> bool {
        self.decided.contains(id) && !self.unusable.contains_key(id)
    }

    pub(crate) fn usable(&self) -> BTreeSet<Id> {
        let usable = self.decided.iter().filter(|id| self.uses(id));
        usable.cloned().collect()
    }

    /// The members of the open choices to which an interpretation belongs.
    pub(crate) fn rivals(&self, id: &Id) -> Vec<Id> {
        let choices = self.member_of.get(id).into_iter().flatten();
        let members = choices.flat_map(|choice| &self.choices[choice].members);
        members.cloned().collect()
    }

    pub(crate) fn choices(&self) -> Vec<Choice> {
        self.choices.values().cloned().collect()
    }

    /// Distinct declarations can yield the same members after a replacement.
    pub(crate) fn choice_records(&self, members: &BTreeSet<Id>) -> Vec<&str> {
        members
            .first()
            .and_then(|id| self.member_of.get(id))
            .into_iter()
            .flatten()
            .filter(|id| self.choices[*id].members == *members)
            .map(Id::as_str)
            .collect()
    }
}
