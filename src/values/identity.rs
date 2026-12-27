//! Whether two subjects are one and the same. Identity is a claim like any
//! other, so it can be disputed, revised or limited to a perspective.

use super::Value;
use crate::kernel::{EntityId, Subject, Support, View};

pub const SAME_AS: &str = "same_as";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    /// Each set of interpretations under which they are the same, also through
    /// intermediate subjects.
    pub affirmed: Vec<Support>,
    /// Each interpretation, with its premises, that directly says they are not.
    pub denied: Vec<Support>,
}

pub fn same(view: &View<'_, Value>, first: &Subject, second: &Subject) -> Identity {
    let mut identity = Identity {
        affirmed: Vec::new(),
        denied: Vec::new(),
    };
    if first == second {
        identity.affirmed.push(Support::new());
        return identity;
    }
    let (Subject::Entity(first), Subject::Entity(second)) = (first, second) else {
        return identity;
    };
    let links = links(view);
    for (left, right, denied, support) in &links {
        let named = (*left == first && *right == second) || (*left == second && *right == first);
        if *denied && named {
            identity.denied.push(support.clone());
        }
    }
    follow(
        view,
        &links,
        second,
        &mut vec![first],
        &Support::new(),
        &mut identity.affirmed,
    );
    identity
}

type Link<'a> = (&'a EntityId, &'a EntityId, bool, Support);

fn links<'a>(view: &View<'a, Value>) -> Vec<Link<'a>> {
    let state = view.state();
    state
        .interpretations()
        .filter(|interpretation| view.unusable(&interpretation.id).is_none())
        .filter_map(|interpretation| {
            let statement = state.statement(&interpretation.statement)?;
            match (&statement.subject, &statement.value) {
                (Subject::Entity(left), Value::Entity(right)) if statement.property == SAME_AS => {
                    Some((
                        left,
                        right,
                        statement.denied,
                        state.closure(&interpretation.id),
                    ))
                }
                _ => None,
            }
        })
        .collect()
}

fn follow<'a>(
    view: &View<'_, Value>,
    links: &[Link<'a>],
    goal: &EntityId,
    path: &mut Vec<&'a EntityId>,
    support: &Support,
    found: &mut Vec<Support>,
) {
    let at = *path.last().expect("a path has a start");
    if at == goal {
        if !found.contains(support) {
            found.push(support.clone());
        }
        return;
    }
    for (left, right, denied, reason) in links {
        let next = if *left == at {
            *right
        } else if *right == at {
            *left
        } else {
            continue;
        };
        if *denied || path.contains(&next) {
            continue;
        }
        if let Some(joined) = view.join(support, reason) {
            path.push(next);
            follow(view, links, goal, path, &joined, found);
            path.pop();
        }
    }
}
