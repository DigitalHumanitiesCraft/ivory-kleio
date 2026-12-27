//! Records of the database. They are only ever added, never changed.

use std::collections::BTreeSet;
use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

macro_rules! ids {
    ($($(#[$doc:meta])* $name:ident),+ $(,)?) => {$(
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl From<&str> for $name {
            fn from(id: &str) -> Self {
                Self(id.to_owned())
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    )+};
}

ids!(
    SourceId,
    TraceId,
    AgentId,
    ContextId,
    /// A person, thing, place or event. Entities are not registered: one exists
    /// in the database only as the subject or object of statements.
    EntityId,
    StatementId,
    InterpretationId,
    ExclusionId,
);

/// A kind of value that statements can carry. The kernel stores and compares
/// values through this trait only, so a new kind needs no change to the kernel.
pub trait ValueKind: Clone + fmt::Debug + PartialEq + Serialize + DeserializeOwned {
    /// Rejects values that are malformed regardless of any interpretation.
    fn validate(&self) -> Result<(), String>;

    /// Rejects values that do not fit the subject and property they are stated of.
    fn fits(&self, _subject: &Subject, _property: &str) -> Result<(), String> {
        Ok(())
    }

    /// Contexts the value refers to, such as its unit or calendar.
    fn contexts(&self) -> Vec<&ContextId> {
        Vec::new()
    }

    /// Sources the value refers to.
    fn sources(&self) -> Vec<&SourceId> {
        Vec::new()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Historical,
    /// Invented for teaching or testing.
    Synthetic,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: SourceId,
    pub title: String,
    pub origin: Origin,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Content {
    /// Wording as transmitted, kept without trimming or normalisation.
    Wording(String),
    /// A material or visual feature, such as a watermark or the colour of ink.
    Feature(String),
}

/// Something transmitted, at an addressable place in a source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Trace {
    pub id: TraceId,
    pub source: SourceId,
    pub locator: String,
    pub content: Content,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentKind {
    Person,
    Machine,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    pub id: AgentId,
    pub kind: AgentKind,
    pub name: String,
}

/// A condition under which statements hold or values are meant: a period and
/// place, a unit of account, a calendar, a vocabulary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Context {
    pub id: ContextId,
    pub label: String,
    /// The wider context this one belongs to. What holds there holds here.
    pub part_of: Option<ContextId>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subject {
    Entity(EntityId),
    Source(SourceId),
    Context(ContextId),
}

impl Subject {
    pub fn entity(id: &str) -> Self {
        Self::Entity(id.into())
    }

    pub fn source(id: &str) -> Self {
        Self::Source(id.into())
    }

    pub fn context(id: &str) -> Self {
        Self::Context(id.into())
    }
}

impl fmt::Display for Subject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Entity(id) => write!(f, "entity:{id}"),
            Self::Source(id) => write!(f, "source:{id}"),
            Self::Context(id) => write!(f, "context:{id}"),
        }
    }
}

/// A claim about the past or about a source. On its own it has no standing:
/// only an interpretation connects it to evidence and to someone who makes it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statement<V> {
    pub id: StatementId,
    pub subject: Subject,
    pub property: String,
    pub value: V,
    /// The statement says that the value does not hold.
    pub denied: bool,
    /// Contexts to which the statement is limited. Empty means unlimited.
    pub within: BTreeSet<ContextId>,
}

/// The act by which an agent derives a statement from traces, from other
/// interpretations, or from both.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Interpretation {
    pub id: InterpretationId,
    pub statement: StatementId,
    pub traces: BTreeSet<TraceId>,
    /// Interpretations this one presupposes. It falls when one of them falls.
    pub premises: BTreeSet<InterpretationId>,
    pub agent: AgentId,
    pub made_on: String,
    pub grounds: String,
    /// An earlier interpretation of the same subject and property that this one
    /// replaces. The earlier one remains stored. Nobody can replace what another
    /// person put forward, only answer it with an interpretation of their own.
    pub supersedes: Option<InterpretationId>,
}

/// States that at most one of the members can hold. What replaces a member is
/// excluded in its place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exclusion {
    pub id: ExclusionId,
    pub members: BTreeSet<InterpretationId>,
    pub agent: AgentId,
    pub grounds: String,
}

/// Ends an exclusion. It ends for everyone if its author releases it, or a person
/// where a machine is the author. Otherwise it ends in that person's own view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub exclusion: ExclusionId,
    pub agent: AgentId,
    pub grounds: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    /// The agent makes the interpretation their own. Reserved for persons.
    Adopt,
    /// The agent does not share it. Others may still use it.
    Reject,
    /// It is no longer put forward, which is final in the open view. Reserved for whoever put it forward, and for
    /// persons where a machine did.
    Withdraw,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub interpretation: InterpretationId,
    pub verdict: Verdict,
    pub agent: AgentId,
    pub decided_on: String,
    pub grounds: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Record<V> {
    Source(Source),
    Trace(Trace),
    Agent(Agent),
    Context(Context),
    Statement(Statement<V>),
    Interpretation(Interpretation),
    Exclusion(Exclusion),
    Release(Release),
    Decision(Decision),
}
