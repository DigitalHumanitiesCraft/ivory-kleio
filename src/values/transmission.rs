//! How many independent sources stand behind a claim.

use std::collections::{BTreeMap, BTreeSet};

use super::Value;
use crate::kernel::{SourceId, Subject, Support, View};

/// States that a source goes back to another one.
pub const DERIVED_FROM: &str = "derived_from";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attestation {
    /// Sources grouped by common descent. Only the groups count as independent.
    pub groups: Vec<BTreeSet<SourceId>>,
    /// The interpretations that connect the sources with each other.
    pub support: Support,
}

/// Groups the sources from which the value has been read. Traces that enter only
/// through a premise do not count, since they help to interpret and do not attest.
///
/// Every usable statement about descent is taken into account, also a disputed
/// one. The number of groups is therefore a cautious count.
pub fn attestation(
    view: &View<'_, Value>,
    subject: &Subject,
    property: &str,
    value: &Value,
) -> Attestation {
    let state = view.state();
    let sources: BTreeSet<SourceId> = view
        .readings(subject, property)
        .filter(|(statement, _)| statement.value == *value && !statement.denied)
        .flat_map(|(_, interpretation)| &interpretation.traces)
        .filter_map(|trace| Some(state.trace(trace)?.source.clone()))
        .collect();

    let mut reached: BTreeMap<&SourceId, (BTreeSet<SourceId>, Support)> = BTreeMap::new();
    for source in &sources {
        reached.insert(source, ancestors(view, source));
    }
    let mut result = Attestation {
        groups: Vec::new(),
        support: Support::new(),
    };
    for source in &sources {
        let (family, reasons) = &reached[source];
        let mut merged = BTreeSet::from([source.clone()]);
        result.groups.retain(|group| {
            let related = group
                .iter()
                .any(|other| !reached[other].0.is_disjoint(family));
            if related {
                merged.extend(group.iter().cloned());
                result.support.extend(reasons.iter().cloned());
                for other in group {
                    result.support.extend(reached[other].1.iter().cloned());
                }
            }
            !related
        });
        result.groups.push(merged);
    }
    result
}

/// The source itself and everything it goes back to.
fn ancestors(view: &View<'_, Value>, source: &SourceId) -> (BTreeSet<SourceId>, Support) {
    let mut found = BTreeSet::from([source.clone()]);
    let mut reasons = Support::new();
    let mut open = vec![source.clone()];
    while let Some(at) = open.pop() {
        for (statement, support) in view.statements(&Subject::Source(at), DERIVED_FROM) {
            if let (Value::Source(origin), false) = (&statement.value, statement.denied) {
                reasons.extend(support);
                if found.insert(origin.clone()) {
                    open.push(origin.clone());
                }
            }
        }
    }
    (found, reasons)
}
