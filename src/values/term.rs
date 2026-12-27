//! Terms belong to a vocabulary. The same word in another period or community
//! is another term, and moving between them needs a stated mapping.

use serde::{Deserialize, Serialize};

use super::{Gap, Value, options};
use crate::kernel::{ContextId, Finding, Subject, View, group};

/// States a [`Mapping`] of a term of the vocabulary it is about.
pub const MAPPING: &str = "mapping";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Term {
    pub term: String,
    pub vocabulary: ContextId,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub from: String,
    pub to: Term,
}

impl Term {
    pub fn new(term: &str, vocabulary: &str) -> Self {
        Self {
            term: term.into(),
            vocabulary: vocabulary.into(),
        }
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        if self.term.trim().is_empty() {
            Err("term is blank".into())
        } else {
            Ok(())
        }
    }
}

impl Mapping {
    pub(super) fn validate(&self) -> Result<(), String> {
        if self.from.trim().is_empty() {
            return Err("mapped term is blank".into());
        }
        self.to.validate()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Classification {
    Term(Term),
    /// The term is recorded, but nothing says what it means in the vocabulary.
    Unmapped(Term),
    Unknown(Gap),
}

/// Expresses a recorded term in the requested vocabulary.
pub fn classify(
    view: &View<'_, Value>,
    subject: &Subject,
    property: &str,
    vocabulary: &ContextId,
) -> Vec<Finding<Classification>> {
    let found = options(view, subject, property, |value, within, support| {
        let Value::Term(term) = value else {
            return vec![(Err(Gap::OtherKind), support.clone())];
        };
        if term.vocabulary == *vocabulary {
            return vec![(Ok(Classification::Term(term.clone())), support.clone())];
        }
        let mapped: Vec<_> = view
            .statements(&Subject::Context(term.vocabulary.clone()), MAPPING)
            .into_iter()
            .filter(|(statement, _)| {
                !statement.denied && view.state().applies(&statement.within, within)
            })
            .filter_map(|(statement, reason)| match &statement.value {
                Value::Mapping(mapping)
                    if mapping.from == term.term && mapping.to.vocabulary == *vocabulary =>
                {
                    let joined = view.join(support, &reason)?;
                    Some((Ok(Classification::Term(mapping.to.clone())), joined))
                }
                _ => None,
            })
            .collect();
        if mapped.is_empty() {
            vec![(Ok(Classification::Unmapped(term.clone())), support.clone())]
        } else {
            mapped
        }
    });
    group(
        found
            .into_iter()
            .map(|(answer, support)| (answer.unwrap_or_else(Classification::Unknown), support)),
    )
}
