//! Random collections with everything the notation can say: several commits, persons
//! and a machine, rules that count, add, calculate and convert, uncertain numbers and
//! dates, disputed identity, open choices and their release.
//!
//! No second evaluation knows all of this. The collections serve to compare the kernel
//! with itself.

use std::collections::BTreeSet;

use ivory_kleio::record::Id;
use ivory_kleio::view::Perspective;

const THINGS: [&str; 9] = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
/// Properties whose values are mostly things.
const LINKS: [&str; 4] = ["p", "q", "r", "s"];
const AGENTS: [&str; 3] = ["A", "B", "M"];
const UNITS: [&str; 2] = ["u1", "u2"];

pub struct Mixed {
    state: u64,
    interpretations: usize,
    choices: usize,
    reports: usize,
    commits: usize,
    /// Which kinds of claims this collection has more of.
    taste: usize,
}

impl Mixed {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed,
            interpretations: 0,
            choices: 0,
            reports: 0,
            commits: 0,
            taste: 0,
        }
    }

    /// Starts another collection.
    pub fn begin(&mut self) {
        let state = self.state;
        *self = Self::new(state);
        self.taste = self.roll(5);
    }

    fn roll(&mut self, sides: usize) -> usize {
        self.state = self
            .state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.state >> 33) as usize % sides
    }

    fn one<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.roll(of.len())]
    }

    /// Some collections say much about few things and contradict themselves often.
    fn thing(&mut self) -> &'static str {
        let count = [9, 7, 5, 4, 3][self.taste];
        THINGS[self.roll(count)]
    }

    fn sometimes(&mut self, often: usize, text: &str) -> String {
        if self.roll(often) == 0 {
            text.into()
        } else {
            String::new()
        }
    }

    fn known(&mut self) -> String {
        format!("I{}", self.roll(self.interpretations.max(1)))
    }

    fn amount(&mut self) -> String {
        let low = self.roll(6);
        let high = low + self.roll(3);
        let number = if low == high {
            low.to_string()
        } else {
            format!("{low}..{high}")
        };
        match self.roll(3) {
            0 => number,
            1 => format!("{number} [u1]"),
            _ => format!("{number} [u2]"),
        }
    }

    fn date(&mut self) -> String {
        let year = 1400 + self.roll(5);
        let style = self.one(&["st", "st", "st", "su"]);
        format!("{year}..{} @{style}", year + self.roll(3))
    }

    fn within(&mut self) -> String {
        match self.roll(8) {
            0 => " within c1".into(),
            1 => " within c2".into(),
            2 => " within c1x".into(),
            _ => String::new(),
        }
    }

    fn statement(&mut self) -> String {
        let not = self.sometimes(8, "not ");
        let subject = self.one(if self.taste < 3 {
            &THINGS
        } else {
            &THINGS[..3]
        });
        let within = self.within();
        let rest = match self.roll(12) {
            0..=4 => format!("{} {}", self.one(&LINKS), self.thing()),
            5..=6 => format!("n {}", self.amount()),
            7..=8 => format!("date {}", self.date()),
            9 => format!("trade \"{}\"", self.one(&["smith", "miller"])),
            10 => format!("{} absent not_applicable", self.one(&["p", "n", "date"])),
            _ => {
                let value = match self.roll(3) {
                    0 => self.thing().into(),
                    1 => self.amount(),
                    _ => self.date(),
                };
                format!("{} {value}", self.one(&["p", "n", "trade", "date"]))
            }
        };
        format!("{not}{subject} {rest}{within}")
    }

    fn rule(&mut self) -> String {
        let not = self.sometimes(6, "not ");
        let [p, q, r] = [0; 3].map(|_| self.one(&LINKS));
        let within = self.within();
        let place = self.within();
        let (a, b) = (self.thing(), self.thing());
        let least = self.roll(7);
        match self.roll(20) {
            0..=2 => format!("{not}?x {r} ?z{within} if ?x {p} ?y{place}, ?y {q} ?z"),
            3 => format!("{not}?y {r} ?x if ?x {p} ?y, ?y != {a}"),
            4 => format!("?x is ?y if ?x {p} ?z, ?y {p} ?z, ?z {q} {b}"),
            5 => format!("{not}?x {r} {b} if ?x n ?v [u1], ?v >= {least}"),
            6 => format!("?x n ?w [u2] if ?x {p} {a}, ?x n ?v [u1], ?w := ?v * 2"),
            7 => "?x worth ?w if ?x n ?v [?u], ?u rate ?k, ?w := ?v * ?k".to_string(),
            8 => format!("{not}?x {r} ?y if ?x {p} ?y, not ?x {q} ?y"),
            9 => format!("?x size ?n if ?x {q} ?z, ?n := count ?y of (?x {p} ?y)"),
            10 => format!("?x size ?n if ?n := count ?y of (?y {p} ?z, ?z {q} ?w), ?x {r} {a}"),
            11 => format!("?x size ?n if ?x {q} ?z, ?n := sum ?y n of (?y {p} ?x)"),
            12 => format!("?x date ?d if ?x {p} ?y, ?y date ?d"),
            13 => format!("{not}?x {r} ?y if ?x date ?d, ?y date ?e, ?d < ?e, ?x {p} ?y"),
            14 => format!("{not}?x {r} {a} if ?x date ?d, ?d >= 1402 @st"),
            15 => format!("?x {r} ?y if ?s reports_subject ?x, ?s reports_value ?y"),
            16 => format!("?x trade \"smith\" if ?x {p} {b}"),
            17 => format!("?x {p} absent not_applicable if ?x trade \"miller\""),
            18 => format!("{not}?x {r} ?z if ?x is ?y, ?y {p} ?z"),
            _ => format!("?s calendar \"julian\" if ?s used_in {a}, {a} {p} {b}"),
        }
    }

    fn claim(&mut self) -> String {
        let general = if self.taste < 2 { 26 } else { 39 };
        match self.roll(general) {
            0..=11 => self.statement(),
            12..=16 => self.rule(),
            17 => format!("{} is {}", self.thing(), self.thing()),
            18 => {
                let first = self.roll(6);
                let more = self.sometimes(2, &format!(", {}", THINGS[8]));
                format!(
                    "distinct {}, {}{more}",
                    THINGS[first],
                    THINGS[first + 1 + self.roll(2)]
                )
            }
            19 | 26..=30 => {
                let of = ["p", "q", "r", "n", "date", "size", "trade", "s", "worth"];
                format!("single {}", self.one(&of))
            }
            20 | 31..=34 => {
                let subject = self.one(&["?x", "?x", "a", "b", "c"]);
                format!("complete {subject} {} ?y", self.one(&LINKS))
            }
            21 => "disjoint c1, c2".into(),
            22 | 35..=37 => {
                let style = self.one(&["st", "st", "su"]);
                let calendar = self.one(&["julian", "julian", "gregorian"]);
                format!("{style} calendar \"{calendar}\"")
            }
            23 | 38 => format!("{} year_begins \"01-01\"", self.one(&["st", "su"])),
            24 => format!("{} rate {}", self.one(&UNITS), 1 + self.roll(3)),
            _ => format!("{} used_in {}", self.one(&["st", "su"]), self.thing()),
        }
    }

    fn interpretation(&mut self) -> String {
        let id = self.interpretations;
        let agent = self.one(&AGENTS);
        let mut head = format!("claim I{id} by {agent} from t");
        if id > 0 && self.roll(5) == 0 {
            head += &format!(" given {}", self.known());
        }
        if id > 0 && self.roll(9) == 0 {
            head += &format!(" replaces {}", self.known());
        }
        head += " because \"g\"\n";
        self.interpretations += 1;
        for _ in 0..[1, 1, 1, 2, 3][self.roll(5)] {
            head += &format!("  {}\n", self.claim());
        }
        head
    }

    /// A few commits of one entry each. The kernel refuses some of them, for instance
    /// if someone replaces what another person put forward.
    pub fn commits(&mut self) -> String {
        let mut text = String::new();
        if self.commits == 0 {
            text += "on 2026-12-27\nagent A person \"A\"\nagent B person \"B\"\n\
                agent M machine \"M\"\nsource S synthetic \"S\"\n  t \"1\" wording \"w\"\n\
                context c1 \"c\"\ncontext c2 \"c\"\ncontext c1x \"c\" in c1\n\
                context u1 \"u\"\ncontext u2 \"u\"\ncontext st \"s\"\ncontext su \"s\"\n";
            // Every name is mentioned, so that no question is refused for a name.
            for name in THINGS {
                text += &format!("reported N{name} {name} named {name}\n");
            }
            for property in [
                "p", "q", "r", "s", "n", "date", "trade", "size", "worth", "rate", "used_in",
            ] {
                text += &format!("reported M{property} a {property} b\n");
            }
            text += &self.close();
        }
        for _ in 0..3 + self.roll(6) {
            text += &self.interpretation();
            text += &self.close();
        }
        for _ in 0..1 + self.roll(6) {
            text += &self.entry();
            text += &self.close();
        }
        text
    }

    fn close(&mut self) -> String {
        self.commits += 1;
        format!("commit \"{}\"\n", self.commits)
    }

    fn entry(&mut self) -> String {
        let person = self.one(&AGENTS[..2]);
        match self.roll(10) {
            0 => {
                let statement = self.statement();
                self.reports += 1;
                format!("reported X{} {statement}\n", self.reports)
            }
            1..=4 => {
                let kind = self.one(&["one", "at most one"]);
                // A choice between an interpretation and itself is no choice.
                let first = self.roll(self.interpretations - 1);
                let second = first + 1 + self.roll(self.interpretations - 1 - first);
                let agent = self.one(&AGENTS);
                self.choices += 1;
                format!(
                    "choice C{} by {agent} {kind} of I{first}, I{second} because \"g\"\n",
                    self.choices
                )
            }
            5 => {
                let choice = 1 + self.roll(self.choices.max(1));
                let what = self.one(&["release", "adopt"]);
                format!("{what} C{choice} by {person} because \"g\"\n")
            }
            6 => format!("reject {} by {person} because \"g\"\n", self.known()),
            7 => format!("withdraw {} by {person} because \"g\"\n", self.known()),
            _ => {
                let adopted: Vec<String> = (0..3)
                    .map(|_| format!("adopt {} by {person} because \"g\"\n", self.known()))
                    .collect();
                adopted.concat()
            }
        }
    }

    pub fn question(&mut self) -> String {
        let [p, q, r] = [0; 3].map(|_| self.one(&LINKS));
        let (a, b) = (self.thing(), self.thing());
        let within = self.within();
        match self.roll(22) {
            0 => format!("find ?y where {a} {p} ?y{within}"),
            1 => format!("find ?x where ?x {p} {a}{within}"),
            2 => format!("whether {a} {p} {b}"),
            3 => format!("find ?x, ?y where ?x {p} ?y"),
            4 => format!("find ?z where {a} {p} ?y, ?y {q} ?z"),
            5 => format!("find ?v where {a} n ?v"),
            6 => format!("find ?v where {a} n ?v [?u], ?v >= 2"),
            7 => format!("find ?d where {a} date ?d"),
            8 => format!("find ?x where ?x {p} {a}, ?x date ?d, ?d >= 1402 @st"),
            9 => format!("whether not {a} {p} {b}"),
            10 => format!("find ?n where ?n := count ?y of ({a} {p} ?y)"),
            11 => format!("find ?n where ?n := count ?y of (?y {p} ?z, ?z {q} {a})"),
            12 => format!("find ?n where ?n := sum ?y n of (?y {p} {a})"),
            13 => format!("find ?y where {a} is ?y"),
            14 => format!("find ?y where not {a} is ?y"),
            15 => format!("whether {a} is {b}"),
            16 => format!("find ?n where {a} {} ?n", self.one(&["size", "worth"])),
            17 => "find ?x where ?x trade \"smith\"".into(),
            18 => format!("find ?s, ?y where ?s reports_subject {a}, ?s reports_value ?y"),
            19 => format!("whether {a} date {}", self.date()),
            20 => format!("find ?y, ?z where {a} {p} ?y, not ?y {q} ?z, {b} {r} ?z"),
            _ => format!("whether {a} n {}", self.amount()),
        }
    }

    pub fn view(&mut self) -> (Perspective, BTreeSet<Id>) {
        let perspective = match self.roll(6) {
            0 => Perspective::AdoptedBy(Id::from("A")),
            _ => Perspective::Open,
        };
        let mut without = BTreeSet::new();
        if self.roll(6) == 0 {
            // Only what has been recorded can be set aside.
            without.insert(Id::from("I0"));
        }
        (perspective, without)
    }
}
