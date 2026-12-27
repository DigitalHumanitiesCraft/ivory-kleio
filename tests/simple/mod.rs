//! A second, deliberately simple evaluation of random collections.
//!
//! It shares no code with the kernel. Every thing has one name, a number is the
//! set of whole numbers it can be, a date the set of years, and everything is
//! computed anew from all facts until nothing changes.

use std::collections::{BTreeMap, BTreeSet};

use ivory_kleio::answer::{Found, Pick};
use ivory_kleio::extent::Holds;
use ivory_kleio::record::Id;
use ivory_kleio::text::show;
use ivory_kleio::value::Value;

pub const NAMES: [&str; 4] = ["a", "b", "c", "d"];
/// Properties whose values are things.
pub const THINGS: [&str; 3] = ["p", "q", "r"];
const UNITS: [Option<&str>; 3] = [None, Some("u1"), Some("u2")];
const CONTEXTS: [&str; 3] = ["c1", "c2", "c1x"];
const FIRST_YEAR: i64 = 1400;

/// A linear congruential generator, so that every run tests the same records.
pub struct Dice(u64);

impl Dice {
    /// Every run uses the same seed, unless another is given to search further.
    pub fn new(seed: u64) -> Self {
        let other = std::env::var("IVORY_SEED").ok();
        Self(other.map_or(seed, |other| other.parse().expect("IVORY_SEED is a number")))
    }

    pub fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % sides
    }

    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.roll(of.len())]
    }

    fn numbers(&mut self) -> Numbers {
        let low = self.roll(8) as i64;
        let length = self.one(&[0, 0, 0, 1, 2, 4]);
        (low..=low + length).collect()
    }
}

type Name = &'static str;
type Numbers = BTreeSet<i64>;
type Places = BTreeSet<Name>;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Worth {
    Thing(Name),
    Amount(Numbers, Option<Name>),
    /// Years after [`FIRST_YEAR`]. Whether they are resolved depends on the claims.
    Years(Numbers),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fact {
    pub subject: Name,
    pub property: Name,
    pub worth: Worth,
    pub denied: bool,
    pub within: Places,
    pub certain: bool,
}

#[derive(Clone, Debug)]
enum Content {
    Fact(Fact),
    /// `?x first ?y, ?y second ?z` leads to `?x third ?z`, or to its denial.
    Chain([Name; 3], bool),
    /// An amount of at least this leads to `?x r d`, or to its denial.
    Step(i64, Option<Name>, bool),
    /// The same for a date.
    Dated(i64, bool),
    /// `?x first ?y, not ?x second ?y` leads to `?x s ?y`.
    Unlike(Name, Name),
    /// Counts the values of the first property for whatever has the second.
    Tally(Name, Name),
    Same(Name, Name),
    Apart(Name, Name),
    Single(Name),
    /// Everything about this property is recorded, for one thing or for all.
    Complete(Name, Option<Name>),
    Disjoint,
    Calendar(Name),
    YearBegins,
}

struct Entry {
    content: Content,
    premises: Vec<usize>,
    replaces: Option<usize>,
    withdrawn: bool,
}

pub struct Sample {
    entries: Vec<Entry>,
    choices: Vec<(Vec<usize>, bool)>,
}

/// One combination of alternatives and what holds under it.
pub struct Combination {
    pub picks: BTreeSet<Pick>,
    active: BTreeSet<usize>,
}

impl Combination {
    pub fn ids(&self) -> BTreeSet<Id> {
        self.active.iter().map(|at| id(*at)).collect()
    }
}

fn id(at: usize) -> Id {
    Id::from(format!("R{at}").as_str())
}

/// Everything that follows, with one name for each thing.
pub struct World<'a> {
    pub one: BTreeMap<Name, Name>,
    pub facts: BTreeSet<Fact>,
    apart: BTreeSet<(Name, Name)>,
    active: Vec<&'a Content>,
}

/// What is found while conditions are met one after the other.
#[derive(Clone)]
struct Row {
    within: Places,
    certain: bool,
}

pub enum Question {
    Things(Name),
    ThingsWithin(Name, Name),
    Whether(Name, Name, Name),
    Amounts,
    Range(Numbers, Option<Name>),
    Count(Name, Name),
    Since(i64),
}

/// Values, whether they are denied, where this holds, and whether it is certain.
/// `None` stands for "no", which is given if something certainly fails.
pub type Finding = (Vec<Worth>, bool, Places, Option<bool>);
pub type Answer = BTreeSet<Finding>;

impl Sample {
    /// With only facts about things, chains and identity if `basic` is set.
    pub fn random(dice: &mut Dice, basic: bool) -> Self {
        let count = if basic {
            4 + dice.roll(6)
        } else {
            5 + dice.roll(12)
        };
        let mut entries: Vec<Entry> = Vec::new();
        for at in 0..count {
            let premises = if at > 0 && dice.roll(5) == 0 {
                vec![dice.roll(at)]
            } else {
                vec![]
            };
            let mut entry = Entry {
                content: Content::random(dice, basic),
                premises,
                replaces: None,
                withdrawn: !basic && dice.roll(12) == 0,
            };
            if !basic && at > 0 && dice.roll(8) == 0 {
                let old = dice.roll(at);
                // Nothing can replace what it presupposes.
                let mut open = entry.premises.clone();
                let mut below = BTreeSet::new();
                while let Some(next) = open.pop() {
                    below.insert(next);
                    open.extend(&entries[next].premises);
                }
                entry.replaces = Some(old).filter(|old| !below.contains(old));
            }
            entries.push(entry);
        }
        let choices = (0..dice.roll(3))
            .map(|_| {
                let first = dice.roll(count);
                let second = (first + 1 + dice.roll(count - 1)) % count;
                (vec![first, second], dice.roll(2) == 0)
            })
            .collect();
        Self { entries, choices }
    }

    /// Whether leaving something out can add to what follows.
    pub fn depends_on_what_is_missing(&self) -> bool {
        self.entries.iter().any(|entry| {
            matches!(
                entry.content,
                Content::Complete(..) | Content::Unlike(..) | Content::Tally(..)
            )
        })
    }

    pub fn script(&self) -> String {
        let mut text = String::from(
            "on 2026-12-27\nagent A person \"A\"\nsource S synthetic \"S\"\n  t \"1\" wording \"w\"\n\
             context c1 \"c\"\ncontext c2 \"c\"\ncontext c1x \"c\" in c1\n\
             context u1 \"u\"\ncontext u2 \"u\"\ncontext st \"s\"\n",
        );
        for (at, entry) in self.entries.iter().enumerate() {
            let given: Vec<String> = entry.premises.iter().map(|at| format!("R{at}")).collect();
            let given = if given.is_empty() {
                String::new()
            } else {
                format!(" given {}", given.join(", "))
            };
            let replaces = entry
                .replaces
                .map_or(String::new(), |old| format!(" replaces R{old}"));
            text += &format!(
                "claim R{at} by A from t{given}{replaces} because \"g\"\n  {}\n",
                entry.content.notation()
            );
        }
        // Every name and property is mentioned, so that no question is refused.
        for (at, name) in NAMES.iter().enumerate() {
            text += &format!("reported N{at} {name} named {name}\n");
        }
        for property in ["p", "q", "r", "s", "n", "date"] {
            text += &format!("reported M{property} a {property} b\n");
        }
        for (at, (members, exhaustive)) in self.choices.iter().enumerate() {
            let kind = if *exhaustive { "one" } else { "at most one" };
            text += &format!(
                "choice C{at} by A {kind} of R{}, R{} because \"g\"\n",
                members[0], members[1]
            );
        }
        for (at, _) in self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, one)| one.withdrawn)
        {
            text += &format!("withdraw R{at} by A because \"g\"\n");
        }
        text + "commit \"all\"\n"
    }

    /// The last version that stands in place of a replaced entry.
    fn replacement(&self, old: usize) -> Option<usize> {
        (old + 1..self.entries.len()).rev().find_map(|at| {
            if self.entries[at].replaces != Some(old) {
                return None;
            }
            let own = (!self.entries[at].withdrawn).then_some(at);
            self.replacement(at).or(own)
        })
    }

    fn usable(&self, at: usize) -> bool {
        !self.entries[at].withdrawn
            && self.replacement(at).is_none()
            && self.entries[at]
                .premises
                .iter()
                .all(|one| self.usable(*one))
    }

    fn falls(&self, at: usize, dropped: &BTreeSet<usize>) -> bool {
        dropped.contains(&at) || self.lacks_premise(at, dropped)
    }

    fn lacks_premise(&self, at: usize, dropped: &BTreeSet<usize>) -> bool {
        let mut premises = self.entries[at].premises.iter();
        premises.any(|premise| self.falls(*premise, dropped))
    }

    /// Every combination that can hold together.
    pub fn combinations(&self) -> Vec<Combination> {
        let choices: Vec<(BTreeSet<usize>, bool)> = self
            .choices
            .iter()
            .map(|(members, exhaustive)| {
                let standing = members
                    .iter()
                    .map(|at| self.replacement(*at).unwrap_or(*at));
                (
                    standing.filter(|at| self.usable(*at)).collect(),
                    *exhaustive,
                )
            })
            // One reading left of a complete list is no longer open.
            .filter(|(members, exhaustive): &(BTreeSet<usize>, bool)| {
                members.len() > usize::from(*exhaustive)
            })
            .collect();
        let mut all: Vec<Vec<Option<usize>>> = vec![vec![]];
        for (members, _) in &choices {
            all = all
                .iter()
                .flat_map(|before| {
                    let picks = members.iter().copied().map(Some).chain([None]);
                    picks.map(|pick| [&before[..], &[pick]].concat())
                })
                .collect();
        }
        let mut found = Vec::new();
        for picks in all {
            let decided = || choices.iter().zip(&picks);
            let dropped: BTreeSet<usize> = decided()
                .flat_map(|((members, _), pick)| {
                    members.iter().filter(move |one| Some(**one) != *pick)
                })
                .copied()
                .collect();
            let fits = decided().all(|((members, exhaustive), pick)| match pick {
                Some(member) => !self.falls(*member, &dropped),
                None => !exhaustive || members.iter().all(|one| self.lacks_premise(*one, &dropped)),
            });
            if fits {
                found.push(Combination {
                    picks: decided()
                        .map(|((members, _), pick)| match pick {
                            Some(member) => Pick::Member(id(*member)),
                            None => Pick::Neither(members.iter().map(|at| id(*at)).collect()),
                        })
                        .collect(),
                    active: (0..self.entries.len())
                        .filter(|at| self.usable(*at) && !self.falls(*at, &dropped))
                        .collect(),
                });
            }
        }
        found
    }

    /// What follows under a combination, or `None` if it contradicts itself.
    pub fn world(&self, combination: &Combination) -> Option<World<'_>> {
        self.world_of(combination.active.iter().copied())
    }

    /// What follows from the entries with these ids.
    pub fn world_from(&self, ids: &BTreeSet<Id>) -> Option<World<'_>> {
        self.world_of((0..self.entries.len()).filter(|at| ids.contains(&id(*at))))
    }

    fn world_of(&self, active: impl Iterator<Item = usize>) -> Option<World<'_>> {
        let active = active.map(|at| &self.entries[at].content).collect();
        World {
            one: NAMES.map(|name| (name, name)).into(),
            facts: BTreeSet::new(),
            apart: BTreeSet::new(),
            active,
        }
        .filled()
    }
}

impl Content {
    fn random(dice: &mut Dice, basic: bool) -> Self {
        let within = |dice: &mut Dice| -> Places {
            if basic || dice.roll(4) > 0 {
                Places::new()
            } else {
                [dice.one(&CONTEXTS)].into()
            }
        };
        let kind = if basic { dice.roll(10) } else { dice.roll(30) };
        match kind {
            0..=1 => Self::Chain(
                [dice.one(&THINGS), dice.one(&THINGS), dice.one(&THINGS)],
                dice.roll(5) == 0,
            ),
            2 => Self::Same(dice.one(&NAMES[..2]), dice.one(&NAMES[2..])),
            3..=9 => {
                let (subject, property) = (dice.one(&NAMES), dice.one(&THINGS));
                Self::Fact(Fact {
                    subject,
                    property,
                    worth: Worth::Thing(dice.one(&NAMES)),
                    denied: dice.roll(6) == 0,
                    within: within(dice),
                    certain: true,
                })
            }
            10..=14 => Self::Fact(Fact {
                subject: dice.one(&NAMES),
                property: "n",
                worth: Worth::Amount(dice.numbers(), dice.one(&UNITS)),
                denied: dice.roll(6) == 0,
                within: within(dice),
                certain: true,
            }),
            15..=17 => Self::Fact(Fact {
                subject: dice.one(&NAMES),
                property: "date",
                worth: Worth::Years(dice.numbers()),
                denied: dice.roll(8) == 0,
                within: within(dice),
                certain: true,
            }),
            18..=19 => Self::Step(dice.roll(8) as i64, dice.one(&UNITS), dice.roll(4) == 0),
            20 => Self::Dated(dice.roll(8) as i64, dice.roll(4) == 0),
            21 => Self::Unlike(dice.one(&THINGS), dice.one(&THINGS)),
            22 => Self::Tally(dice.one(&THINGS), dice.one(&THINGS)),
            23 => {
                let first = dice.roll(3);
                Self::Apart(NAMES[first], NAMES[first + 1 + dice.roll(3 - first)])
            }
            24..=25 => Self::Single(dice.one(&["p", "q", "n", "date"])),
            26 => Self::Complete(
                dice.one(&THINGS),
                dice.one(&[None, None, Some("a"), Some("b")]),
            ),
            27 => Self::Disjoint,
            28 => Self::Calendar(dice.one(&["julian", "julian", "gregorian"])),
            _ => Self::YearBegins,
        }
    }

    fn notation(&self) -> String {
        let not = |denied: &bool| if *denied { "not " } else { "" };
        match self {
            Self::Fact(fact) => {
                let within: String = fact
                    .within
                    .iter()
                    .map(|one| format!(" within {one}"))
                    .collect();
                format!(
                    "{}{} {} {}{within}",
                    not(&fact.denied),
                    fact.subject,
                    fact.property,
                    fact.worth.notation()
                )
            }
            Self::Chain([p, q, r], denied) => {
                format!("{}?x {r} ?z if ?x {p} ?y, ?y {q} ?z", not(denied))
            }
            Self::Step(least, unit, denied) => format!(
                "{}?x r d if ?x n ?v{}, ?v >= {least}",
                not(denied),
                in_unit(*unit)
            ),
            Self::Dated(year, denied) => format!(
                "{}?x r d if ?x date ?v, ?v >= {} @st",
                not(denied),
                FIRST_YEAR + year
            ),
            Self::Unlike(p, q) => format!("?x s ?y if ?x {p} ?y, not ?x {q} ?y"),
            Self::Tally(p, q) => format!("?x size ?n if ?x {q} ?z, ?n := count ?y of (?x {p} ?y)"),
            Self::Same(a, b) => format!("{a} is {b}"),
            Self::Apart(a, b) => format!("not {a} is {b}"),
            Self::Single(property) => format!("single {property}"),
            Self::Complete(property, subject) => {
                format!("complete {} {property} ?y", subject.unwrap_or("?x"))
            }
            Self::Disjoint => "disjoint c1, c2".into(),
            Self::Calendar(name) => format!("st calendar \"{name}\""),
            Self::YearBegins => "st year_begins \"01-01\"".into(),
        }
    }
}

fn in_unit(unit: Option<Name>) -> String {
    unit.map_or(String::new(), |unit| format!(" [{unit}]"))
}

fn range(numbers: &Numbers, base: i64) -> String {
    let [low, high] = [numbers.first(), numbers.last()].map(|end| end.unwrap() + base);
    if low == high {
        low.to_string()
    } else {
        format!("{low}..{high}")
    }
}

impl Worth {
    fn notation(&self) -> String {
        match self {
            Self::Thing(name) => (*name).into(),
            Self::Amount(numbers, unit) => format!("{}{}", range(numbers, 0), in_unit(*unit)),
            Self::Years(years) => format!("{} @st", range(years, FIRST_YEAR)),
        }
    }
}

/// Whether something limited to `scope` applies in `place`.
fn applies(scope: &Places, place: &Places) -> bool {
    let contains = |wider: &str, one: &str| wider == one || (wider == "c1" && one == "c1x");
    scope
        .iter()
        .all(|wider| place.iter().any(|one| contains(wider, one)))
}

/// Two points for each year, because a date within a year is not known.
fn days(years: &Numbers) -> Numbers {
    years
        .iter()
        .flat_map(|year| [2 * year, 2 * year + 1])
        .collect()
}

/// Whether every, some or no number of the first is at least one of the second.
fn at_least(some: &Numbers, others: &Numbers) -> Option<bool> {
    let pairs = || some.iter().flat_map(|a| others.iter().map(move |b| a >= b));
    if pairs().all(|holds| holds) {
        Some(true)
    } else {
        pairs().any(|holds| holds).then_some(false)
    }
}

impl World<'_> {
    fn resolved(&self) -> bool {
        let calendars: BTreeSet<&str> = self
            .active
            .iter()
            .filter_map(|content| match content {
                Content::Calendar(name) => Some(*name),
                _ => None,
            })
            .collect();
        let year = self
            .active
            .iter()
            .any(|one| matches!(one, Content::YearBegins));
        calendars.len() == 1 && year
    }

    fn is_single(&self, property: &str) -> bool {
        let mut active = self.active.iter();
        active.any(|one| matches!(one, Content::Single(name) if *name == property))
    }

    fn is_complete(&self, property: &str, subject: Name) -> bool {
        self.active.iter().any(|content| match content {
            Content::Complete(name, only) => {
                *name == property && only.is_none_or(|only| self.one[only] == subject)
            }
            _ => false,
        })
    }

    fn are_apart(&self, a: Name, b: Name) -> bool {
        self.apart.contains(&(a, b)) || self.apart.contains(&(b, a))
    }

    /// Whether nothing can be in both, because someone says that c1 and c2 are apart.
    fn never_together(&self, some: &Places, others: &Places) -> bool {
        let side = |places: &Places| {
            places
                .iter()
                .map(|place| *place == "c2")
                .collect::<BTreeSet<bool>>()
        };
        self.active
            .iter()
            .any(|one| matches!(one, Content::Disjoint))
            && side(some).iter().any(|one| side(others).contains(&!one))
    }

    fn filled(mut self) -> Option<Self> {
        for _ in NAMES {
            for content in &self.active {
                if let Content::Same(a, b) = content {
                    let (x, y) = (self.one[a], self.one[b]);
                    for name in self.one.values_mut().filter(|name| **name == y) {
                        *name = x;
                    }
                }
            }
        }
        for content in &self.active {
            if let Content::Apart(a, b) = content {
                self.apart.insert((self.one[a], self.one[b]));
            }
        }
        if self.apart.iter().any(|(a, b)| a == b) {
            return None;
        }
        let recorded: BTreeSet<Fact> = self
            .active
            .iter()
            .filter_map(|content| match content {
                Content::Fact(fact) => {
                    let mut fact = fact.clone();
                    fact.subject = self.one[fact.subject];
                    if let Worth::Thing(name) = &mut fact.worth {
                        *name = self.one[*name];
                    }
                    Some(fact)
                }
                _ => None,
            })
            .collect();
        // Nothing concludes from counts or from what is missing, so these come last.
        for last in [false, true] {
            loop {
                let mut next = recorded.clone();
                for content in &self.active {
                    let waits = matches!(content, Content::Unlike(..) | Content::Tally(..));
                    if last || !waits {
                        next.extend(self.conclusions(content));
                    }
                }
                let next = self.settled(next)?;
                if next == self.facts {
                    break;
                }
                self.facts = next;
            }
        }
        Some(self)
    }

    /// Lets single values narrow each other and drops what is refuted. `None` if
    /// something contradicts itself.
    fn settled(&self, facts: BTreeSet<Fact>) -> Option<BTreeSet<Fact>> {
        let facts = strongest(facts);
        let mut narrowed = BTreeSet::new();
        for fact in &facts {
            let mut fact = fact.clone();
            if self.is_single(fact.property) && fact.certain && !fact.denied {
                for other in facts.iter().filter(|other| {
                    other.certain
                        && !other.denied
                        && other.property == fact.property
                        && other.subject == fact.subject
                        && applies(&other.within, &fact.within)
                }) {
                    match (&mut fact.worth, &other.worth) {
                        (Worth::Thing(a), Worth::Thing(b)) if self.are_apart(a, b) => return None,
                        (Worth::Amount(a, u), Worth::Amount(b, v)) if u == v => *a = &*a & b,
                        (Worth::Years(a), Worth::Years(b)) if self.resolved() => *a = &*a & b,
                        _ => {}
                    }
                }
                if matches!(&fact.worth, Worth::Amount(left, _) | Worth::Years(left) if left.is_empty())
                {
                    return None;
                }
            }
            narrowed.insert(fact);
        }
        let facts = strongest(narrowed);
        for denial in facts.iter().filter(|fact| fact.denied && fact.certain) {
            for stated in facts.iter().filter(|fact| !fact.denied && fact.certain) {
                if denial.property == stated.property
                    && denial.subject == stated.subject
                    && (applies(&denial.within, &stated.within)
                        || applies(&stated.within, &denial.within))
                    && self.contains(&denial.worth, &stated.worth)
                {
                    return None;
                }
            }
        }
        let refuted = |fact: &Fact| {
            facts.iter().any(|other| {
                other.certain
                    && other.denied != fact.denied
                    && other.property == fact.property
                    && other.subject == fact.subject
                    && applies(&other.within, &fact.within)
                    && self.contains(&other.worth, &fact.worth)
                    && self.contains(&fact.worth, &other.worth)
                    && match &fact.worth {
                        Worth::Amount(numbers, _) => numbers.len() == 1,
                        Worth::Years(_) => false,
                        Worth::Thing(_) => true,
                    }
            })
        };
        Some(
            facts
                .iter()
                .filter(|one| one.certain || !refuted(one))
                .cloned()
                .collect(),
        )
    }

    /// Whether every value of the second is one of the first.
    fn contains(&self, wide: &Worth, narrow: &Worth) -> bool {
        match (wide, narrow) {
            (Worth::Thing(a), Worth::Thing(b)) => a == b,
            (Worth::Amount(a, u), Worth::Amount(b, v)) => u == v && b.is_subset(a),
            (Worth::Years(a), Worth::Years(b)) => self.resolved() && b.is_subset(a),
            _ => false,
        }
    }

    fn stated(&self, property: Name, denied: bool) -> impl Iterator<Item = &Fact> {
        self.facts
            .iter()
            .filter(move |fact| fact.property == property && fact.denied == denied)
    }

    /// Adds a fact to what was found, unless the two can never apply together.
    fn joined(&self, row: &Row, fact: &Fact) -> Option<Row> {
        (!self.never_together(&row.within, &fact.within)).then(|| Row {
            within: &row.within | &fact.within,
            certain: row.certain && fact.certain,
        })
    }

    fn conclusions(&self, content: &Content) -> Vec<Fact> {
        let start = Row {
            within: Places::new(),
            certain: true,
        };
        let mut found = Vec::new();
        let mut conclude = |subject, property, worth, denied, row: Row| {
            found.push(Fact {
                subject,
                property,
                worth,
                denied,
                within: row.within,
                certain: row.certain,
            });
        };
        match content {
            Content::Chain([p, q, r], denied) => {
                for first in self.stated(p, false) {
                    for second in self.stated(q, false) {
                        if first.worth == Worth::Thing(second.subject)
                            && let Some(row) = self.joined(&start, first)
                            && let Some(row) = self.joined(&row, second)
                        {
                            conclude(first.subject, *r, second.worth.clone(), *denied, row);
                        }
                    }
                }
            }
            Content::Step(..) | Content::Dated(..) => {
                let (property, denied) = match content {
                    Content::Step(_, _, denied) => ("n", *denied),
                    Content::Dated(_, denied) => ("date", *denied),
                    _ => unreachable!(),
                };
                for fact in self.stated(property, false) {
                    let holds = match (content, &fact.worth) {
                        (Content::Step(least, unit, _), Worth::Amount(numbers, counted))
                            if unit == counted =>
                        {
                            at_least(numbers, &[*least].into())
                        }
                        (Content::Dated(year, _), Worth::Years(years)) if self.resolved() => {
                            at_least(&days(years), &days(&[*year].into()))
                        }
                        // A rule for bare numbers does not look at amounts.
                        _ => None,
                    };
                    if let Some(always) = holds {
                        let row = Row {
                            within: fact.within.clone(),
                            certain: fact.certain && always,
                        };
                        conclude(fact.subject, "r", Worth::Thing(self.one["d"]), denied, row);
                    }
                }
            }
            Content::Unlike(p, q) => {
                for fact in self.stated(p, false) {
                    let Worth::Thing(value) = fact.worth else {
                        continue;
                    };
                    let row = self.joined(&start, fact).unwrap();
                    for row in self.denials(fact.subject, q, value, &row) {
                        conclude(fact.subject, "s", fact.worth.clone(), false, row);
                    }
                }
            }
            Content::Tally(p, q) => {
                for fact in self.stated(q, false) {
                    let row = self.joined(&start, fact).unwrap();
                    if let Some(count) = self.count(fact.subject, p, &row) {
                        let count = Worth::Amount(count, None);
                        conclude(fact.subject, "size", count, false, row);
                    }
                }
            }
            _ => {}
        }
        found
    }

    /// Every way in which a statement about two known things is denied.
    fn denials(&self, subject: Name, property: Name, value: Name, row: &Row) -> Vec<Row> {
        let about = |fact: &&Fact| fact.subject == subject;
        let same = |fact: &&Fact| fact.worth == Worth::Thing(value);
        let mut found: Vec<Row> = self
            .stated(property, true)
            .filter(about)
            .filter(same)
            .filter_map(|fact| self.joined(row, fact))
            .collect();
        if self.is_complete(property, subject) {
            let stated: Vec<&Fact> = self
                .stated(property, false)
                .filter(about)
                .filter(same)
                .filter(|fact| self.joined(row, fact).is_some())
                .collect();
            if !stated.iter().any(|one| one.certain) {
                found.push(Row {
                    within: row.within.clone(),
                    certain: row.certain && stated.is_empty(),
                });
            }
        }
        if self.is_single(property) {
            let others = self.stated(property, false).filter(about).filter(|fact| {
                fact.certain
                    && matches!(fact.worth, Worth::Thing(other) if self.are_apart(other, value))
            });
            found.extend(others.filter_map(|fact| self.joined(row, fact)));
        }
        found
    }

    /// How many different things a property has, or `None` if nothing is known.
    fn count(&self, subject: Name, property: Name, row: &Row) -> Option<Numbers> {
        let fits = |fact: &&Fact| {
            fact.subject == subject && !self.never_together(&row.within, &fact.within)
        };
        let mut things: BTreeMap<Name, bool> = BTreeMap::new();
        for fact in self.stated(property, false).filter(fits) {
            if let Worth::Thing(name) = fact.worth {
                *things.entry(name).or_default() |= fact.certain;
            }
        }
        let excluded = self
            .stated(property, true)
            .filter(fits)
            .any(|one| one.certain);
        if things.is_empty() && !excluded && !self.is_complete(property, subject) {
            return None;
        }
        let certain: Vec<Name> = things
            .iter()
            .filter(|(_, sure)| **sure)
            .map(|(one, _)| *one)
            .collect();
        let groups = (0..1u32 << certain.len()).map(|chosen| {
            let group: Vec<Name> = (0..certain.len())
                .filter(|at| chosen >> at & 1 == 1)
                .map(|at| certain[at])
                .collect();
            let apart = group
                .iter()
                .enumerate()
                .all(|(at, a)| group[at + 1..].iter().all(|b| self.are_apart(a, b)));
            if apart { group.len() as i64 } else { 0 }
        });
        Some((groups.max().unwrap_or(0)..=things.len() as i64).collect())
    }

    pub fn answer(&self, question: &Question) -> Answer {
        let mut found = Answer::new();
        let name = |name: Name| Worth::Thing(self.one[name]);
        match question {
            Question::Things(property) | Question::ThingsWithin(property, _) => {
                for fact in self.facts.iter().filter(|fact| fact.property == *property) {
                    let within = match question {
                        Question::ThingsWithin(_, place) => {
                            if !applies(&fact.within, &[*place].into()) {
                                continue;
                            }
                            Places::new()
                        }
                        _ => fact.within.clone(),
                    };
                    let values = vec![Worth::Thing(fact.subject), fact.worth.clone()];
                    found.insert((values, fact.denied, within, Some(fact.certain)));
                }
            }
            Question::Whether(a, property, b) => {
                let start = Row {
                    within: Places::new(),
                    certain: true,
                };
                for fact in self.stated(property, false) {
                    if fact.subject == self.one[a] && fact.worth == name(b) {
                        found.insert((vec![], false, fact.within.clone(), Some(fact.certain)));
                    }
                }
                for row in self.denials(self.one[a], property, self.one[b], &start) {
                    found.insert((vec![], true, row.within, Some(row.certain)));
                }
            }
            Question::Amounts => {
                for fact in self.facts.iter().filter(|fact| fact.property == "n") {
                    let values = vec![Worth::Thing(fact.subject), fact.worth.clone()];
                    found.insert((values, fact.denied, fact.within.clone(), Some(fact.certain)));
                }
            }
            Question::Range(asked, unit) => {
                for fact in self.facts.iter().filter(|fact| fact.property == "n") {
                    let Worth::Amount(numbers, counted) = &fact.worth else {
                        continue;
                    };
                    if counted != unit || numbers.is_disjoint(asked) {
                        continue;
                    }
                    let all = if fact.denied {
                        asked.is_subset(numbers)
                    } else {
                        numbers.is_subset(asked)
                    };
                    let values = vec![Worth::Thing(fact.subject)];
                    found.insert((
                        values,
                        fact.denied,
                        fact.within.clone(),
                        Some(fact.certain && all),
                    ));
                }
            }
            Question::Count(a, property) => {
                let start = Row {
                    within: Places::new(),
                    certain: true,
                };
                if let Some(count) = self.count(self.one[a], property, &start) {
                    let count = Worth::Amount(count, None);
                    found.insert((vec![count], false, Places::new(), Some(true)));
                }
            }
            Question::Since(year) => {
                let (mut failed, mut undecided) = (Answer::new(), false);
                for fact in self.facts.iter().filter(|fact| fact.property == "date") {
                    let Worth::Years(years) = &fact.worth else {
                        continue;
                    };
                    let values = vec![Worth::Thing(fact.subject)];
                    let holds = at_least(&days(years), &days(&[*year].into()));
                    if fact.denied {
                        failed.insert((values, false, fact.within.clone(), None));
                    } else if !self.resolved() {
                        undecided = true;
                    } else if let Some(always) = holds {
                        let certain = Some(fact.certain && always);
                        found.insert((values, false, fact.within.clone(), certain));
                    } else {
                        failed.insert((values, false, fact.within.clone(), None));
                    }
                }
                if found.is_empty() && !undecided {
                    return failed;
                }
            }
        }
        clearest(found)
    }

    /// An answer of the kernel in the terms used here.
    pub fn read<'a>(&self, found: impl Iterator<Item = &'a Found>, counted: bool) -> Answer {
        let read = found.map(|found| {
            let values = ["x", "y", "v"]
                .iter()
                .filter_map(|name| found.values.get(*name))
                .map(|value| self.worth(value))
                .collect();
            // One of several contexts can limit a count, and which one is open.
            let within = if counted {
                Places::new()
            } else {
                places(&found.within)
            };
            let holds = match found.holds {
                Holds::Yes => Some(true),
                Holds::Possibly => Some(false),
                Holds::No => None,
            };
            (values, found.denied, within, holds)
        });
        clearest(read.collect())
    }

    pub fn worth(&self, value: &Value) -> Worth {
        match value {
            Value::Thing(id) => Worth::Thing(self.one[id.as_str()]),
            Value::Quantity { number, unit } => {
                let [low, high] =
                    [number.low(), number.high()].map(|end| end.unwrap().to_integer());
                let unit = unit.as_ref().map(|unit| {
                    let known = UNITS
                        .iter()
                        .flatten()
                        .find(|known| **known == unit.as_str());
                    *known.unwrap()
                });
                Worth::Amount((low..=high).collect(), unit)
            }
            Value::Days { .. } | Value::Dates { .. } => {
                let shown = show(value);
                let years: Vec<i64> = shown
                    .split(" @")
                    .next()
                    .unwrap()
                    .split("..")
                    .map(|date| date[..4].parse().unwrap())
                    .map(|year: i64| year - FIRST_YEAR)
                    .collect();
                Worth::Years((years[0]..=years[years.len() - 1]).collect())
            }
            other => panic!("{other:?}"),
        }
    }
}

pub fn places(within: &BTreeSet<Id>) -> Places {
    let known = |id: &Id| CONTEXTS.iter().find(|name| **name == id.as_str());
    within.iter().map(|id| *known(id).unwrap()).collect()
}

/// Whether the first finding says at least as much, because it also holds elsewhere
/// or is certain.
pub fn covers(all: &Finding, one: &Finding) -> bool {
    all.0 == one.0 && all.1 == one.1 && applies(&all.2, &one.2) && all.3 >= one.3
}

/// Of facts that say the same, a certain one replaces a possible one.
pub fn strongest(facts: BTreeSet<Fact>) -> BTreeSet<Fact> {
    let certain = |fact: &Fact| {
        facts.contains(&Fact {
            certain: true,
            ..fact.clone()
        })
    };
    facts
        .iter()
        .filter(|fact| fact.certain || !certain(fact))
        .cloned()
        .collect()
}

/// What certainly holds or is certainly denied is not also listed as possible.
fn clearest(found: Answer) -> Answer {
    let settled = |values: &Vec<Worth>, within: &Places| {
        [true, false]
            .iter()
            .any(|denied| found.contains(&(values.clone(), *denied, within.clone(), Some(true))))
    };
    found
        .iter()
        .filter(|(values, _, within, holds)| *holds != Some(false) || !settled(values, within))
        .cloned()
        .collect()
}

impl Question {
    pub fn all(dice: &mut Dice) -> Vec<Self> {
        let mut questions: Vec<Self> = ["p", "q", "r", "s"].map(Self::Things).into();
        questions.push(Self::ThingsWithin(dice.one(&THINGS), dice.one(&CONTEXTS)));
        for _ in 0..3 {
            questions.push(Self::Whether(
                dice.one(&NAMES),
                dice.one(&THINGS),
                dice.one(&NAMES),
            ));
        }
        questions.push(Self::Amounts);
        questions.push(Self::Range(dice.numbers(), dice.one(&UNITS)));
        questions.push(Self::Count(dice.one(&NAMES), dice.one(&THINGS)));
        questions.push(Self::Since(dice.roll(8) as i64));
        questions
    }

    pub fn is_count(&self) -> bool {
        matches!(self, Self::Count(..))
    }

    pub fn notation(&self) -> String {
        match self {
            Self::Things(property) => format!("find ?x, ?y where ?x {property} ?y"),
            Self::ThingsWithin(property, place) => {
                format!("find ?x, ?y where ?x {property} ?y within {place}")
            }
            Self::Whether(a, property, b) => format!("whether {a} {property} {b}"),
            Self::Amounts => "find ?x, ?v where ?x n ?v".into(),
            Self::Range(numbers, unit) => {
                format!("find ?x where ?x n {}{}", range(numbers, 0), in_unit(*unit))
            }
            Self::Count(a, property) => {
                format!("find ?v where ?v := count ?y of ({a} {property} ?y)")
            }
            Self::Since(year) => {
                format!("find ?x where ?x date ?d, ?d >= {} @st", FIRST_YEAR + year)
            }
        }
    }
}
