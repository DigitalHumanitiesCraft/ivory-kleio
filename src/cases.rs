//! Ten acceptance cases, each testing the model at another point.
//!
//! The money case reads page 75 of the Stagville store book of 1808. Everything
//! else is invented teaching material, mostly taken from the scenarios of
//! `hist-info-model`, and marked as synthetic in the database. No reading here
//! has been adopted by a scholar.

use num_rational::Ratio;

use crate::kernel::{
    Agent, AgentKind, Content, Context, Exclusion, Interpretation, Origin, Record, Source,
    Statement, Subject, Trace,
};
use crate::values::amount::{Amount, RATE, Rate, unit_of};
use crate::values::identity::SAME_AS;
use crate::values::term::{MAPPING, Mapping, Term};
use crate::values::time::{CALENDAR, Calendar, Possible, Span, Time};
use crate::values::transmission::DERIVED_FROM;
use crate::values::{Absence, Value};

pub const MACHINE: &str = "case-agent";
pub const SCHOLAR_A: &str = "scholar-a";
pub const SCHOLAR_B: &str = "scholar-b";
const DATE: &str = "2026-12-27";

/// One case, stored as one commit.
pub struct Case {
    pub title: &'static str,
    pub records: Vec<Record<Value>>,
}

/// Pounds, shillings and pence in shillings. Pence may be a fraction.
pub fn lsd(pounds: i64, shillings: i64, pence: Ratio<i64>) -> Ratio<i64> {
    Ratio::from_integer(pounds * 20 + shillings) + pence / 12
}

/// Writes down a reading: a statement together with the interpretation that
/// makes it. Both carry the same id.
pub struct Reading {
    id: String,
    subject: Subject,
    property: String,
    value: Value,
    denied: bool,
    within: Vec<&'static str>,
    traces: Vec<&'static str>,
    premises: Vec<&'static str>,
    agent: &'static str,
    supersedes: Option<&'static str>,
}

impl Reading {
    pub fn new(id: &str, subject: Subject, property: &str, value: Value) -> Self {
        Self {
            id: id.into(),
            subject,
            property: property.into(),
            value,
            denied: false,
            within: Vec::new(),
            traces: Vec::new(),
            premises: Vec::new(),
            agent: MACHINE,
            supersedes: None,
        }
    }

    pub fn denied(mut self) -> Self {
        self.denied = true;
        self
    }

    pub fn within(mut self, contexts: &[&'static str]) -> Self {
        self.within = contexts.into();
        self
    }

    pub fn from(mut self, traces: &[&'static str]) -> Self {
        self.traces = traces.into();
        self
    }

    pub fn given(mut self, premises: &[&'static str]) -> Self {
        self.premises = premises.into();
        self
    }

    pub fn by(mut self, agent: &'static str) -> Self {
        self.agent = agent;
        self
    }

    pub fn instead_of(mut self, earlier: &'static str) -> Self {
        self.supersedes = Some(earlier);
        self
    }

    pub fn because(self, grounds: &str) -> [Record<Value>; 2] {
        let statement = Statement {
            id: self.id.as_str().into(),
            subject: self.subject,
            property: self.property,
            value: self.value,
            denied: self.denied,
            within: self.within.into_iter().map(Into::into).collect(),
        };
        let interpretation = Interpretation {
            id: self.id.as_str().into(),
            statement: self.id.as_str().into(),
            traces: self.traces.into_iter().map(Into::into).collect(),
            premises: self.premises.into_iter().map(Into::into).collect(),
            agent: self.agent.into(),
            made_on: DATE.into(),
            grounds: grounds.into(),
            supersedes: self.supersedes.map(Into::into),
        };
        [
            Record::Statement(statement),
            Record::Interpretation(interpretation),
        ]
    }
}

pub fn agent(id: &str, kind: AgentKind, name: &str) -> Record<Value> {
    Record::Agent(Agent {
        id: id.into(),
        kind,
        name: name.into(),
    })
}

pub fn source(id: &str, title: &str, origin: Origin) -> Record<Value> {
    Record::Source(Source {
        id: id.into(),
        title: title.into(),
        origin,
    })
}

pub fn context(id: &str, label: &str, part_of: Option<&str>) -> Record<Value> {
    Record::Context(Context {
        id: id.into(),
        label: label.into(),
        part_of: part_of.map(Into::into),
    })
}

pub fn wording(id: &str, source: &str, locator: &str, text: &str) -> Record<Value> {
    Record::Trace(Trace {
        id: id.into(),
        source: source.into(),
        locator: locator.into(),
        content: Content::Wording(text.into()),
    })
}

pub fn feature(id: &str, source: &str, locator: &str, text: &str) -> Record<Value> {
    Record::Trace(Trace {
        id: id.into(),
        source: source.into(),
        locator: locator.into(),
        content: Content::Feature(text.into()),
    })
}

pub fn exclusive(id: &str, members: &[&str], grounds: &str) -> Record<Value> {
    Record::Exclusion(Exclusion {
        id: id.into(),
        members: members.iter().map(|id| (*id).into()).collect(),
        agent: MACHINE.into(),
        grounds: grounds.into(),
    })
}

fn time(calendar: &str, possible: Possible) -> Value {
    Value::Time(Time {
        calendar: calendar.into(),
        possible,
    })
}

fn text(text: &str) -> Value {
    Value::Text(text.into())
}

/// All cases in the order in which they are stored.
pub fn all() -> Vec<Case> {
    vec![
        foundations(),
        dating(),
        money(),
        identity(),
        contradiction(),
        absence(),
        changing_terms(),
        transmission(),
        material(),
        linked_hypotheses(),
        revision(),
    ]
}

fn foundations() -> Case {
    Case {
        title: "Agents and sources used by several cases",
        records: vec![
            agent(
                MACHINE,
                AgentKind::Machine,
                "LLM agent that wrote the cases",
            ),
            agent(SCHOLAR_A, AgentKind::Person, "Invented scholar A"),
            agent(SCHOLAR_B, AgentKind::Person, "Invented scholar B"),
            source("ledger", "Household ledger, Augsburg", Origin::Synthetic),
            source(
                "guild-register",
                "Register of the weavers' guild",
                Origin::Synthetic,
            ),
            source(
                "council-minutes",
                "Minutes of the city council",
                Origin::Synthetic,
            ),
            source(
                "church-books",
                "Church books of St. Martin",
                Origin::Synthetic,
            ),
        ],
    }
}

/// Four kinds of indeterminate date, and two calendars.
fn dating() -> Case {
    let mut records = vec![
        context("old-style", "Calendar of the ledger", None),
        context("new-style", "Calendar of the envoy's letter", None),
        source("envoy", "Letter of an envoy", Origin::Synthetic),
        wording(
            "t-old-style",
            "ledger",
            "fol. 1r",
            "nach dem alten Kalender",
        ),
        wording("t-new-style", "envoy", "heading", "stilo novo"),
        wording("t-martin", "ledger", "fol. 40r", "uff sant Martinstag 1480"),
        wording("t-either", "ledger", "fol. 200v", "anno 1700 oder 1710"),
        wording("t-between", "ledger", "fol. 201r", "zwischen 1700 und 1710"),
        wording("t-about", "ledger", "fol. 201v", "umb das Jahr 1700"),
        wording(
            "t-ledger-day",
            "ledger",
            "fol. 199r",
            "den 20. Februarii 1699",
        ),
        wording("t-envoy-day", "envoy", "heading", "den 25. Februarii 1699"),
    ];
    let given = |id, event: &str, trace, possible, calendar, grounds: &str| {
        Reading::new(id, Subject::entity(event), "date", time(calendar, possible))
            .from(&[trace])
            .because(grounds)
    };
    records.extend(
        [
            Reading::new(
                "r-old-style",
                Subject::context("old-style"),
                CALENDAR,
                Value::Calendar(Calendar::Julian),
            )
            .from(&["t-old-style"])
            .because("The ledger says that it keeps the old calendar."),
            Reading::new(
                "r-new-style",
                Subject::context("new-style"),
                CALENDAR,
                Value::Calendar(Calendar::Gregorian),
            )
            .from(&["t-new-style"])
            .because("The letter is dated in the new style."),
            given(
                "r-martin",
                "cloth-sale",
                "t-martin",
                Possible::Within(Span::day(1480, 11, 11)),
                "old-style",
                "St. Martin's day is 11 November.",
            ),
            given(
                "r-either",
                "loan",
                "t-either",
                Possible::OneOf(vec![Span::years(1700, 1700), Span::years(1710, 1710)]),
                "old-style",
                "The wording names two years and no others.",
            ),
            given(
                "r-between",
                "journey",
                "t-between",
                Possible::Within(Span::years(1700, 1710)),
                "old-style",
                "The wording gives a span.",
            ),
            given(
                "r-about",
                "fire",
                "t-about",
                Possible::Within(Span::years(1695, 1705)),
                "old-style",
                "Five years to either side are assumed. The source gives no bounds.",
            ),
            given(
                "r-ledger-day",
                "departure",
                "t-ledger-day",
                Possible::Within(Span::day(1699, 2, 20)),
                "old-style",
                "The day is written out.",
            ),
            given(
                "r-envoy-day",
                "arrival",
                "t-envoy-day",
                Possible::Within(Span::day(1699, 2, 25)),
                "new-style",
                "The day is written out.",
            ),
        ]
        .into_iter()
        .flatten(),
    );
    Case {
        title: "Dating: a feast day, alternatives, a span, 'about' and two calendars",
        records,
    }
}

/// Page 75 of the Stagville store book. The entries, readings and expected
/// answers are described in `research-artefacts/cases/stagville-currency.md`.
fn money() -> Case {
    let whole = Ratio::from_integer;
    let mut records = vec![
        source(
            "stagville",
            "Blotter Commencing August 1808, 00133_sv0061",
            Origin::Historical,
        ),
        context("dollar", "Dollar", None),
        context("vcy", "Shilling of amounts marked VCy", None),
        context("columns", "Shilling of the account columns", None),
        wording(
            "t-mark",
            "stagville",
            "p. 75, Haxall",
            "$225.81 £67.14.10 1/2 VCy",
        ),
        wording(
            "t-haxall",
            "stagville",
            "p. 75, Haxall, columns",
            "112. 18. 1",
        ),
        wording(
            "t-inglis",
            "stagville",
            "p. 75, Inglis",
            "£61.0.6 \" 101. 14. 2",
        ),
        wording(
            "t-dunlop",
            "stagville",
            "p. 75, James & M Dunlop",
            "£59.9.2 \" 99. 2.",
        ),
        wording(
            "t-caldwell",
            "stagville",
            "p. 75, Caldwell",
            "£4.10.0 \" 7. 10",
        ),
        wording(
            "t-tobacco",
            "stagville",
            "p. 75, tobacco",
            "11,354 a 21/ £119.4.4 VCy £198. 4",
        ),
        wording("t-balance", "stagville", "p. 75, balance", "£48.2.9 V.C."),
    ];
    let rate = |id, unit: &str, count, traces: &[&'static str], grounds: &str| {
        let value = Value::Rate(Rate {
            count: Ratio::from_integer(count),
            base: "dollar".into(),
        });
        Reading::new(id, Subject::context(unit), RATE, value)
            .from(traces)
            .because(grounds)
    };
    records.extend(rate(
        "vcy-rate",
        "vcy",
        6,
        &["t-mark"],
        "$225.81 stands beside £67.14.10 1/2.",
    ));
    records.extend(rate(
        "columns-rate",
        "columns",
        10,
        &["t-mark", "t-haxall"],
        "$225.81 stands beside 112.18.1.",
    ));
    let ditto = Reading::new(
        "ditto",
        Subject::source("stagville"),
        "double mark after an amount",
        text("repeats VCy"),
    )
    .from(&["t-inglis", "t-dunlop", "t-caldwell"])
    .because("Each amount stands to its column amount as six to ten, within a penny.");
    records.extend(ditto);

    let half = Ratio::new(21, 2);
    let entries = [
        (
            "haxall",
            "t-mark",
            lsd(67, 14, half),
            lsd(112, 18, whole(1)),
            false,
        ),
        (
            "inglis",
            "t-inglis",
            lsd(61, 0, whole(6)),
            lsd(101, 14, whole(2)),
            true,
        ),
        (
            "dunlop",
            "t-dunlop",
            lsd(59, 9, whole(2)),
            lsd(99, 2, whole(0)),
            true,
        ),
        (
            "caldwell",
            "t-caldwell",
            lsd(4, 10, whole(0)),
            lsd(7, 10, whole(0)),
            true,
        ),
    ];
    for (name, trace, described, in_columns, by_ditto) in entries {
        let (left, right) = (format!("{name}-described"), format!("{name}-columns"));
        let amount = |quantity, unit| Value::Amount(Amount::new(quantity, unit));
        let mut value = Amount::new(described, "vcy");
        if by_ditto {
            // The mark only repeats the unit, so the figure stands without it.
            value.unit = None;
            records.extend(
                Reading::new(
                    &format!("{name}-unit"),
                    Subject::entity(&left),
                    &unit_of("amount"),
                    Value::Unit("vcy".into()),
                )
                .from(&[trace])
                .given(&["ditto"])
                .because("The double mark stands where the unit would."),
            );
        }
        records.extend(
            Reading::new(
                &left,
                Subject::entity(&left),
                "amount",
                Value::Amount(value),
            )
            .from(&[trace])
            .because("Amount in the description."),
        );
        records.extend(
            Reading::new(
                &right,
                Subject::entity(&right),
                "amount",
                amount(in_columns, "columns"),
            )
            .from(&[if name == "haxall" { "t-haxall" } else { trace }])
            .because("Amount in the account columns."),
        );
        records.extend(
            Reading::new(
                &format!("{name}-once"),
                Subject::entity(&right),
                SAME_AS,
                Value::Entity(left.as_str().into()),
            )
            .from(&[trace])
            .because("One entry records one sum of money in two units."),
        );
    }
    let tobacco = |id, quantity, grounds: &str| {
        let value = Value::Amount(Amount::new(quantity, "columns"));
        Reading::new(id, Subject::entity("tobacco-columns"), "amount", value)
            .from(&["t-tobacco"])
            .because(grounds)
    };
    records.extend(
        Reading::new(
            "tobacco-described",
            Subject::entity("tobacco-described"),
            "amount",
            Value::Amount(Amount::new(lsd(119, 4, whole(4)), "vcy")),
        )
        .from(&["t-tobacco"])
        .because("Amount in the description with its mark."),
    );
    records.extend(tobacco(
        "as-written",
        lsd(198, 4, whole(0)),
        "The columns show 198. 4.",
    ));
    records.extend(tobacco(
        "as-slip",
        lsd(198, 14, whole(0)),
        "The price of 21 shillings per hundred pounds leads to 198.14, so 4 is a slip.",
    ));
    records.push(exclusive(
        "one-column-amount",
        &["as-written", "as-slip"],
        "The column has one intended amount.",
    ));
    records.extend(
        Reading::new(
            "balance",
            Subject::entity("balance"),
            "amount",
            Value::Amount(Amount::new(lsd(48, 2, whole(9)), "vcy")),
        )
        .from(&["t-balance"])
        .because("Amount in the description. The account columns are empty."),
    );
    Case {
        title: "Money: two units under one sign (Stagville, 1808)",
        records,
    }
}

/// Two scholars disagree whether two names belong to one man.
fn identity() -> Case {
    let mut records = vec![
        wording("t-hans", "guild-register", "1690", "Hans Weber, Meister"),
        wording("t-johannes", "council-minutes", "1702", "Johannes Weber"),
    ];
    let claim = |id| {
        Reading::new(
            id,
            Subject::entity("hans-weber"),
            SAME_AS,
            Value::Entity("johannes-weber".into()),
        )
        .from(&["t-hans", "t-johannes"])
    };
    records.extend(
        claim("one-weber")
            .by(SCHOLAR_A)
            .because("Same trade, and Hans is short for Johannes."),
    );
    records.extend(
        claim("two-webers")
            .denied()
            .by(SCHOLAR_B)
            .because("The name is common in the town."),
    );
    Case {
        title: "Identity: are Hans Weber and Johannes Weber one person?",
        records,
    }
}

/// Two institutions describe the same man. Both descriptions stand.
fn contradiction() -> Case {
    let mut records = vec![
        wording("t-honourable", "guild-register", "1702", "ehrbarer Meister"),
        wording(
            "t-quarrelsome",
            "council-minutes",
            "1702",
            "der streitbare Weber Meier",
        ),
    ];
    for (id, trace, value) in [
        ("honourable", "t-honourable", "honourable master"),
        ("quarrelsome", "t-quarrelsome", "quarrelsome weaver"),
    ] {
        records.extend(
            Reading::new(
                id,
                Subject::entity("johann-meier"),
                "described as",
                text(value),
            )
            .from(&[trace])
            .because("Paraphrase of the source."),
        );
    }
    Case {
        title: "Contradiction: two sources judge one man differently",
        records,
    }
}

/// Four reasons for having no birth date, and one subject without any record.
fn absence() -> Case {
    let mut records = vec![
        wording(
            "t-fire",
            "council-minutes",
            "1681",
            "sind die Kirchenbücher verbrunnen",
        ),
        feature(
            "t-stain",
            "church-books",
            "1683, no. 4",
            "The day is covered by a stain.",
        ),
        wording(
            "t-tax-heads",
            "council-minutes",
            "1695",
            "allein die Haushaltsvorstände",
        ),
        wording(
            "t-guild-itself",
            "guild-register",
            "title",
            "Zunft der Weber",
        ),
    ];
    for (subject, trace, reason, grounds) in [
        (
            "johann-meier",
            "t-fire",
            Absence::Destroyed,
            "The church books up to 1680 burned.",
        ),
        (
            "clara-meier",
            "t-stain",
            Absence::Illegible,
            "The entry exists but cannot be read.",
        ),
        (
            "anna-berger",
            "t-tax-heads",
            Absence::NotRecorded,
            "The list names heads of household.",
        ),
        (
            "weavers-guild",
            "t-guild-itself",
            Absence::NotApplicable,
            "A guild is not born.",
        ),
    ] {
        records.extend(
            Reading::new(
                &format!("no-birth-{subject}"),
                Subject::entity(subject),
                "born",
                Value::Absent(reason),
            )
            .from(&[trace])
            .because(grounds),
        );
    }
    Case {
        title: "Absence: destroyed, illegible, not recorded, not applicable",
        records,
    }
}

/// One word, two periods. The mapping holds for Augsburg and what lies in it.
fn changing_terms() -> Case {
    let mut records = vec![
        context("augsburg", "Augsburg in the fifteenth century", None),
        context("fugger-house", "The Fugger household", Some("augsburg")),
        context("lübeck", "Lübeck in the fifteenth century", None),
        context("words-1480", "German terms for trades around 1480", None),
        context("words-today", "Present-day occupational terms", None),
        wording("t-kaufmann", "ledger", "fol. 3r", "Hans Fugger, Kaufmann"),
        wording(
            "t-lübeck",
            "council-minutes",
            "letter from Lübeck",
            "ein Kaufmann von Lübeck",
        ),
    ];
    for (person, trace, place) in [
        ("hans-fugger", "t-kaufmann", "fugger-house"),
        ("lübeck-trader", "t-lübeck", "lübeck"),
    ] {
        records.extend(
            Reading::new(
                &format!("trade-{person}"),
                Subject::entity(person),
                "occupation",
                Value::Term(Term::new("Kaufmann", "words-1480")),
            )
            .within(&[place])
            .from(&[trace])
            .because("Term of the source."),
        );
    }
    for term in ["merchant", "banker"] {
        let mapping = Mapping {
            from: "Kaufmann".into(),
            to: Term::new(term, "words-today"),
        };
        records.extend(
            Reading::new(
                &format!("kaufmann-as-{term}"),
                Subject::context("words-1480"),
                MAPPING,
                Value::Mapping(mapping),
            )
            .within(&["augsburg"])
            .from(&["t-kaufmann"])
            .because("In Augsburg the word covered trade and lending."),
        );
    }
    Case {
        title: "Changing terms: 'Kaufmann' around 1480 and today",
        records,
    }
}

/// Three manuscripts report a fire. Two of them go back to a common original.
fn transmission() -> Case {
    let mut records = vec![
        source("ms-a", "Chronicle, manuscript A", Origin::Synthetic),
        source("ms-b", "Chronicle, manuscript B", Origin::Synthetic),
        source("ms-x", "Lost original of A and B", Origin::Synthetic),
        source("annals", "Annals of a monastery", Origin::Synthetic),
        wording(
            "t-a",
            "ms-a",
            "fol. 23r",
            "do wart ain grozzer brant uf dem markte ze Brugstat",
        ),
        wording(
            "t-b",
            "ms-b",
            "fol. 30v",
            "da wart ein großer brand uff dem marckte zu Bruckstat",
        ),
        wording("t-annals", "annals", "1298", "incendium magnum in foro"),
    ];
    for (id, trace) in [
        ("fire-in-a", "t-a"),
        ("fire-in-b", "t-b"),
        ("fire-in-annals", "t-annals"),
    ] {
        records.extend(
            Reading::new(id, Subject::entity("market-fire"), "extent", text("large"))
                .from(&[trace])
                .because("grozzer, großer, magnum"),
        );
    }
    for (id, copy, trace) in [("a-from-x", "ms-a", "t-a"), ("b-from-x", "ms-b", "t-b")] {
        records.extend(
            Reading::new(
                id,
                Subject::source(copy),
                DERIVED_FROM,
                Value::Source("ms-x".into()),
            )
            .from(&[trace])
            .because("A and B share the sentence word for word."),
        );
    }
    Case {
        title: "Transmission: three witnesses, two of them related",
        records,
    }
}

/// A watermark dates a manuscript.
fn material() -> Case {
    let mut records = vec![
        context(
            "archive-calendar",
            "Calendar used in the watermark catalogue",
            None,
        ),
        source("catalogue", "Catalogue of watermarks", Origin::Synthetic),
        feature(
            "t-watermark",
            "ms-b",
            "fol. 12",
            "Watermark: ox head with a star",
        ),
        wording(
            "t-catalogue",
            "catalogue",
            "no. 88",
            "ox head with a star, 1415-1425",
        ),
    ];
    records.extend(
        Reading::new(
            "archive-calendar-rules",
            Subject::context("archive-calendar"),
            CALENDAR,
            Value::Calendar(Calendar::Julian),
        )
        .from(&["t-catalogue"])
        .because("The catalogue keeps the dates of its sources."),
    );
    records.extend(
        Reading::new(
            "paper-date",
            Subject::source("ms-b"),
            "written",
            time(
                "archive-calendar",
                Possible::Within(Span::years(1415, 1425)),
            ),
        )
        .from(&["t-watermark", "t-catalogue"])
        .because("The paper carries the catalogued mark and was used soon after it was made."),
    );
    Case {
        title: "Material: a watermark as evidence",
        records,
    }
}

/// Who the mother is decides who the grandfather is.
fn linked_hypotheses() -> Case {
    let mut records = vec![
        wording("t-mother", "church-books", "1683, no. 9", "mater Anna"),
        wording(
            "t-anna-berger",
            "church-books",
            "1680, no. 2",
            "Anna, Tochter des Jörg Berger",
        ),
        wording(
            "t-anna-koch",
            "church-books",
            "1681, no. 5",
            "Anna, Tochter des Veit Koch",
        ),
    ];
    for (id, mother, trace) in [
        ("mother-berger", "anna-berger", "t-anna-berger"),
        ("mother-koch", "anna-koch", "t-anna-koch"),
    ] {
        records.extend(
            Reading::new(
                id,
                Subject::entity("peter-meier"),
                "mother",
                Value::Entity(mother.into()),
            )
            .from(&["t-mother", trace])
            .because("A woman of this name lived in the parish."),
        );
    }
    records.push(exclusive(
        "one-mother",
        &["mother-berger", "mother-koch"],
        "A child has one mother.",
    ));
    for (id, grandfather, mother) in [
        ("grandfather-berger", "jörg-berger", "mother-berger"),
        ("grandfather-koch", "veit-koch", "mother-koch"),
    ] {
        records.extend(
            Reading::new(
                id,
                Subject::entity("peter-meier"),
                "maternal grandfather",
                Value::Entity(grandfather.into()),
            )
            .given(&[mother])
            .because("Follows from the mother."),
        );
    }
    Case {
        title: "Linked hypotheses: the mother decides the grandfather",
        records,
    }
}

/// A date is inferred, a conclusion is drawn from it, then a letter turns up.
/// The letter itself is recorded later, by [`new_find`].
fn revision() -> Case {
    let mut records = vec![
        source("letter", "Letter of Johann Meier", Origin::Synthetic),
        wording(
            "t-last-seen",
            "council-minutes",
            "1702",
            "Meister Meier, zuletzt genannt",
        ),
    ];
    records.extend(
        Reading::new(
            "death-1702",
            Subject::entity("johann-meier"),
            "died",
            time("old-style", Possible::Within(Span::years(1702, 1703))),
        )
        .from(&["t-last-seen"])
        .because("He is not mentioned after 1702."),
    );
    records.extend(
        Reading::new(
            "workshop-closed",
            Subject::entity("workshop"),
            "closed",
            time("old-style", Possible::Within(Span::years(1702, 1704))),
        )
        .given(&["death-1702"])
        .because("A workshop closes within a year of the master's death."),
    );
    Case {
        title: "Revision: a conclusion before the new find",
        records,
    }
}

/// The later find that overturns the date of death in the revision case.
pub fn new_find() -> Case {
    let mut records = vec![wording(
        "t-letter",
        "letter",
        "dated 1705",
        "geben im Jahr 1705, Johann Meier",
    )];
    records.extend(
        Reading::new(
            "death-after-1705",
            Subject::entity("johann-meier"),
            "died",
            time("old-style", Possible::Within(Span::years(1705, 1723))),
        )
        .from(&["t-letter"])
        .instead_of("death-1702")
        .because("He wrote a letter in 1705."),
    );
    Case {
        title: "Revision: a letter of 1705 turns up",
        records,
    }
}
