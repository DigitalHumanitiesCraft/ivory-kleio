//! Records of the database. They are only ever added, never changed.

use std::borrow::Borrow;
use std::collections::BTreeSet;
use std::fmt;
use std::sync::Arc;

use crate::extent::Comparison;
use crate::value::Value;

/// Names anything one can make a statement about. Records and the things of the
/// past share one space of names, so that a source, a rule or an interpretation
/// can itself be the subject of a statement.
///
/// Ids are copied for every row of an evaluation, so copies share their text.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Id(Arc<str>);

impl Id {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Lets a name be looked up without making an id of it first.
impl Borrow<str> for Id {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl From<&str> for Id {
    fn from(id: &str) -> Self {
        Self(id.into())
    }
}

impl From<String> for Id {
    fn from(id: String) -> Self {
        Self(id.into())
    }
}

impl From<Id> for String {
    fn from(id: Id) -> Self {
        id.as_str().to_owned()
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Historical,
    /// Invented for teaching or testing.
    Synthetic,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub id: Id,
    pub title: String,
    pub origin: Origin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceKind {
    /// Wording as transmitted, kept without trimming or normalisation.
    Wording,
    /// A material or visual feature, such as a watermark or a blank space.
    Feature,
}

/// Something transmitted, at an addressable place in a source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trace {
    pub id: Id,
    pub source: Id,
    pub locator: String,
    pub kind: TraceKind,
    pub content: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentKind {
    Person,
    Machine,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Agent {
    pub id: Id,
    pub kind: AgentKind,
    pub name: String,
}

/// A condition under which statements hold or values are meant: a period, a
/// standpoint in law, a unit, a style of dating, a vocabulary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub id: Id,
    pub label: String,
    /// The wider context this one belongs to. What is limited to the wider one
    /// also applies here.
    pub part_of: Option<Id>,
}

/// Something that can be claimed. Without an interpretation nobody vouches for
/// it, which is how a source's report of someone else's words is stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Statement {
    pub subject: Id,
    pub property: String,
    pub value: Value,
    /// The statement says that the value does not hold.
    pub denied: bool,
    /// Contexts to which the statement is limited. Empty means unlimited.
    pub within: BTreeSet<Id>,
}

/// A place in a rule or question: a fixed value or something to be found.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Term {
    Fixed(Value),
    Variable(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Function {
    Add,
    Subtract,
    Multiply,
    Divide,
    /// The first and the second value and everything between them.
    Span,
    /// Everything from the earliest possible value on.
    From,
    /// Everything up to the latest possible value.
    Until,
    /// Either value.
    Or,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expression {
    Term(Term),
    Apply(Function, Vec<Expression>),
    /// The number of the expression, counted in this unit.
    InUnit(Box<Expression>, Term),
}

impl Expression {
    /// How many calculations lie within each other.
    pub fn depth(&self) -> usize {
        match self {
            Self::Term(_) => 0,
            Self::InUnit(number, _) => 1 + number.depth(),
            Self::Apply(_, arguments) => 1 + arguments.iter().map(Self::depth).max().unwrap_or(0),
        }
    }

    /// The term, if nothing is calculated.
    pub(crate) fn term(&self) -> Option<&Term> {
        match self {
            Self::Term(term) => Some(term),
            _ => None,
        }
    }

    /// Visits everything that is calculated with. Units are left out.
    pub(crate) fn terms<'a>(&'a self, visit: &mut impl FnMut(&'a Term)) {
        match self {
            Self::Term(term) => visit(term),
            Self::InUnit(number, _) => number.terms(visit),
            Self::Apply(_, arguments) => {
                for argument in arguments {
                    argument.terms(visit);
                }
            }
        }
    }
}

/// What a rule requires or a question asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Condition {
    /// Someone states this, or it follows. A denial has to be stated as well.
    /// That nothing is stated is never evidence for the opposite.
    Stated {
        subject: Term,
        property: String,
        value: Expression,
        denied: bool,
        /// The statement has to apply in this context.
        within: Option<Id>,
    },
    Compared(Expression, Comparison, Expression),
    /// Gives a name to a calculated value.
    Named(String, Expression),
    /// The number of different things found.
    Count {
        result: String,
        counted: Term,
        of: Vec<Condition>,
    },
    /// The sum of a property over all things found, each counted once. Things
    /// without a usable value are reported and not treated as zero.
    Sum {
        result: String,
        item: Term,
        property: String,
        /// The value of the property has to apply in this context.
        within: Option<Id>,
        of: Vec<Condition>,
    },
}

/// If all conditions hold, so does the conclusion.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub subject: Term,
    pub property: String,
    pub value: Expression,
    pub denied: bool,
    pub within: BTreeSet<Id>,
    pub conditions: Vec<Condition>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Claim {
    Statement(Statement),
    /// Knowledge about how things are connected, open to dispute like any other.
    Rule(Rule),
    /// The property has one value for each subject. Several ranges then narrow
    /// each other, and values that cannot be reconciled contradict each other.
    Single(String),
    /// No two of these are the same thing. Without such a claim, two names may
    /// belong to one thing, and the kernel neither counts nor adds them as two.
    Distinct(BTreeSet<Id>),
    /// No two of these contexts overlap, such as two years. Otherwise a context
    /// can always overlap another, as a place and a period do.
    Disjoint(BTreeSet<Id>),
    /// Everything of this kind is recorded, for instance every member of a guild.
    /// What is not recorded is then denied. Only such a claim turns silence into
    /// evidence, and the denial rests on it.
    Complete {
        subject: Term,
        property: String,
        value: Term,
    },
}

/// The act by which an agent makes claims on the basis of traces, of other
/// interpretations, or as an open assumption. Its claims stand and fall together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interpretation {
    pub id: Id,
    pub claims: Vec<Claim>,
    pub traces: BTreeSet<Id>,
    /// Interpretations this one presupposes. It falls when one of them falls.
    pub premises: BTreeSet<Id>,
    /// Made without evidence in the database, such as general knowledge.
    pub assumed: bool,
    pub agent: Id,
    pub made_on: String,
    pub grounds: String,
    /// An earlier interpretation that this one replaces. It remains stored.
    /// Nobody can replace what another person put forward, only answer it.
    pub supersedes: Option<Id>,
}

/// States that no two of the members hold together. What replaces a member takes
/// its place. If a machine is the author, a person's own view is bound only after
/// that person has adopted them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alternatives {
    pub id: Id,
    pub members: BTreeSet<Id>,
    /// One of the members holds, so that ruling out the others leaves it. If this
    /// is false, it is also possible that none does.
    pub exhaustive: bool,
    pub agent: Id,
    pub grounds: String,
}

/// Ends a choice between alternatives. It ends for everyone if its author
/// releases it, or a person where a machine is the author. Otherwise it ends in
/// that person's own view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub alternatives: Id,
    pub agent: Id,
    pub grounds: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The agent makes it their own. Reserved for persons, and the only verdict on
    /// alternatives, which then bind the agent until they release them.
    Adopt,
    /// The agent does not share it. Others may still use it.
    Reject,
    /// It is no longer put forward, which is final in the open view. Reserved
    /// for whoever put it forward, and for persons where a machine did.
    Withdraw,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    /// An interpretation or alternatives.
    pub about: Id,
    pub verdict: Verdict,
    pub agent: Id,
    pub decided_on: String,
    pub grounds: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Record {
    Source(Source),
    Trace(Trace),
    Agent(Agent),
    Context(Context),
    /// A statement that nobody vouches for.
    Reported {
        id: Id,
        statement: Statement,
    },
    Interpretation(Interpretation),
    Alternatives(Alternatives),
    Release(Release),
    Decision(Decision),
}

impl Rule {
    /// Visits every term of the conclusion and the conditions.
    pub(crate) fn terms<'a>(&'a self, visit: &mut impl FnMut(&'a Term)) {
        visit(&self.subject);
        self.value.terms(visit);
        terms_of(&self.conditions, visit);
    }
}

/// Visits every term in conditions except for units.
pub(crate) fn terms_of<'a>(conditions: &'a [Condition], visit: &mut impl FnMut(&'a Term)) {
    let mut open: Vec<&Condition> = conditions.iter().collect();
    while let Some(condition) = open.pop() {
        match condition {
            Condition::Stated { subject, value, .. } => {
                visit(subject);
                value.terms(visit);
            }
            Condition::Compared(left, _, right) => {
                left.terms(visit);
                right.terms(visit);
            }
            Condition::Named(_, value) => value.terms(visit),
            Condition::Count {
                counted: term, of, ..
            }
            | Condition::Sum { item: term, of, .. } => {
                visit(term);
                open.extend(of);
            }
        }
    }
}

/// Visits the units in which conditions look for amounts.
pub(crate) fn units_of<'a>(conditions: &'a [Condition], visit: &mut impl FnMut(&'a Term)) {
    for condition in conditions {
        match condition {
            Condition::Stated {
                value: Expression::InUnit(_, unit),
                ..
            } => visit(unit),
            Condition::Count { of, .. } | Condition::Sum { of, .. } => units_of(of, visit),
            _ => {}
        }
    }
}

impl Claim {
    /// Whether leaving out other claims can add to what follows from this one.
    pub(crate) fn depends_on_what_is_missing(&self) -> bool {
        match self {
            Self::Complete { .. } => true,
            Self::Rule(rule) => rule
                .conditions
                .iter()
                .any(|one| matches!(one, Condition::Count { .. } | Condition::Sum { .. })),
            _ => false,
        }
    }
}
