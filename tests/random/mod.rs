//! Random records of every kind, as the notation can express them. They need not make
//! sense together, so the kernel would refuse many of them.

use std::collections::BTreeSet;

use ivory_kleio::extent::{Comparison, Extent, Interval, Number};
use ivory_kleio::record::*;
use ivory_kleio::value::{Absence, Label, Span, Value};

pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self, sides: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % sides
    }

    fn one<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.roll(of.len())].clone()
    }

    fn id(&mut self) -> Id {
        Id::from(self.one(&[
            "a", "b2", "Maria.K", "l'an", "x-y", "Šárka", "東京", "a/b", "f_1",
        ]))
    }

    fn ids(&mut self, least: usize) -> BTreeSet<Id> {
        let mut ids = BTreeSet::new();
        for _ in 0..self.roll(3) {
            ids.insert(self.id());
        }
        while ids.len() < least {
            ids.insert(self.id());
        }
        ids
    }

    fn property(&mut self) -> String {
        self.one(&["p", "part_of", "born", "is", "größe", "not", "1st"])
            .into()
    }

    fn variable(&mut self) -> String {
        self.one(&["x", "y", "wert", "n1", "ä"]).into()
    }

    fn text(&mut self) -> String {
        let parts = [
            "word", " ", "\"", "\\", "\n", "\t", "\r", "#", ",", "\u{0}", "\u{2028}", "é", "🜚",
            "?x", "(", "\\n", "\u{85}", " if",
        ];
        (0..self.roll(9)).map(|_| self.one(&parts)).collect()
    }

    fn number(&mut self) -> Number {
        let wide = [0, 1, -1, 7, -12, 1500, i64::MAX, -i64::MAX, 1 << 40];
        Number::new(
            self.one(&wide),
            self.one(&[1, 1, 1, 2, 3, 8, 10, 1000, 7919, i64::MAX]),
        )
    }

    fn extent(&mut self) -> Extent {
        let intervals = (0..=self.roll(3)).map(|_| {
            let (a, b) = (self.number(), self.number());
            let low = (self.roll(6) > 0).then_some(a.min(b));
            let high = (self.roll(6) > 0).then_some(a.max(b));
            Interval::new(low, if self.roll(2) == 0 { low } else { high })
        });
        Extent::of(intervals.collect()).unwrap()
    }

    fn label(&mut self) -> Option<Label> {
        let month = (self.roll(3) > 0).then_some(1 + self.roll(12) as u8);
        let day = month
            .filter(|_| self.roll(2) == 0)
            .map(|_| 1 + self.roll(28) as u8);
        (self.roll(6) > 0).then_some(Label {
            year: 1 + self.roll(1900) as i32,
            month,
            day,
        })
    }

    fn value(&mut self) -> Value {
        match self.roll(6) {
            0 => Value::Text(self.text()),
            1 | 2 => Value::Thing(self.id()),
            3 => Value::Quantity {
                number: self.extent(),
                unit: (self.roll(2) == 0).then(|| self.id()),
            },
            4 => Value::Dates {
                possible: (0..=self.roll(3))
                    .map(|_| Span {
                        first: self.label(),
                        last: self.label(),
                    })
                    .collect(),
                style: self.id(),
            },
            _ => Value::Absent(self.one(&[
                Absence::Destroyed,
                Absence::NotRecorded,
                Absence::Illegible,
                Absence::NotApplicable,
                Absence::NotFound,
            ])),
        }
    }

    fn name_or_variable(&mut self) -> Term {
        if self.roll(3) == 0 {
            Term::Fixed(Value::Thing(self.id()))
        } else {
            Term::Variable(self.variable())
        }
    }

    fn term(&mut self) -> Term {
        if self.roll(2) == 0 {
            Term::Fixed(self.value())
        } else {
            Term::Variable(self.variable())
        }
    }

    fn expression(&mut self, depth: usize) -> Expression {
        if depth == 0 || self.roll(3) == 0 {
            return Expression::Term(self.term());
        }
        let mut inner = || self.expression(depth - 1);
        let (first, second) = (inner(), inner());
        let function = self.one(&[
            Function::Add,
            Function::Subtract,
            Function::Multiply,
            Function::Divide,
            Function::Span,
            Function::Or,
            Function::From,
            Function::Until,
        ]);
        match self.roll(5) {
            0 => {
                // `3 [lb]` is one amount and not a calculation.
                let unit = match first {
                    Expression::Term(Term::Fixed(Value::Quantity { unit: None, .. })) => {
                        Term::Variable(self.variable())
                    }
                    _ => self.name_or_variable(),
                };
                Expression::InUnit(Box::new(first), unit)
            }
            _ if matches!(function, Function::From | Function::Until) => {
                Expression::Apply(function, vec![first])
            }
            _ => Expression::Apply(function, vec![first, second]),
        }
    }

    fn conditions(&mut self, depth: usize) -> Vec<Condition> {
        (0..=self.roll(3)).map(|_| self.condition(depth)).collect()
    }

    fn condition(&mut self, depth: usize) -> Condition {
        let within = (self.roll(3) == 0).then(|| self.id());
        match self.roll(if depth == 0 { 3 } else { 5 }) {
            0 => Condition::Stated {
                subject: self.name_or_variable(),
                property: self.property(),
                value: self.expression(3),
                denied: self.roll(3) == 0,
                within,
            },
            1 => Condition::Compared(
                self.expression(3),
                self.one(&[
                    Comparison::Less,
                    Comparison::AtMost,
                    Comparison::Equal,
                    Comparison::Different,
                    Comparison::AtLeast,
                    Comparison::Greater,
                ]),
                self.expression(3),
            ),
            2 => Condition::Named(self.variable(), self.expression(3)),
            3 => Condition::Count {
                result: self.variable(),
                counted: Term::Variable(self.variable()),
                of: self.conditions(depth - 1),
            },
            _ => Condition::Sum {
                result: self.variable(),
                item: Term::Variable(self.variable()),
                property: self.property(),
                within,
                of: self.conditions(depth - 1),
            },
        }
    }

    fn statement(&mut self) -> Statement {
        Statement {
            subject: self.id(),
            property: self.property(),
            value: self.value(),
            denied: self.roll(3) == 0,
            within: self.ids(0),
        }
    }

    fn claim(&mut self) -> Claim {
        match self.roll(8) {
            0..=2 => Claim::Statement(self.statement()),
            3 => Claim::Single(self.property()),
            4 => Claim::Distinct(self.ids(1)),
            5 => Claim::Disjoint(self.ids(1)),
            6 => Claim::Complete {
                subject: self.name_or_variable(),
                property: self.property(),
                value: self.term(),
            },
            _ => Claim::Rule(Rule {
                subject: self.name_or_variable(),
                property: self.property(),
                value: self.expression(3),
                denied: self.roll(3) == 0,
                within: self.ids(0),
                conditions: self.conditions(2),
            }),
        }
    }

    pub fn record(&mut self) -> Record {
        let (id, agent, grounds) = (self.id(), self.id(), self.text());
        let day: String = self.one(&["2026-12-27", "1999-01-01"]).into();
        match self.roll(10) {
            0 => Record::Source(Source {
                id,
                title: grounds,
                origin: self.one(&[Origin::Historical, Origin::Synthetic]),
            }),
            1 | 2 => Record::Trace(Trace {
                id,
                source: self.id(),
                locator: self.text(),
                kind: self.one(&[TraceKind::Wording, TraceKind::Feature]),
                content: grounds,
            }),
            3 => Record::Agent(Agent {
                id,
                kind: self.one(&[AgentKind::Person, AgentKind::Machine]),
                name: grounds,
            }),
            4 => Record::Context(Context {
                id,
                label: grounds,
                part_of: (self.roll(2) == 0).then(|| self.id()),
            }),
            5 => Record::Reported {
                id,
                statement: self.statement(),
            },
            6 | 7 => Record::Interpretation(Interpretation {
                id,
                claims: (0..=self.roll(4)).map(|_| self.claim()).collect(),
                traces: self.ids(0),
                premises: self.ids(0),
                assumed: self.roll(2) == 0,
                agent,
                made_on: day,
                grounds,
                supersedes: (self.roll(4) == 0).then(|| self.id()),
            }),
            8 => Record::Alternatives(Alternatives {
                id,
                members: self.ids(1),
                exhaustive: self.roll(2) == 0,
                agent,
                grounds,
            }),
            _ if self.roll(3) == 0 => Record::Release(Release {
                alternatives: id,
                agent,
                grounds,
            }),
            _ => Record::Decision(Decision {
                about: id,
                verdict: self.one(&[Verdict::Adopt, Verdict::Reject, Verdict::Withdraw]),
                agent,
                decided_on: day,
                grounds,
            }),
        }
    }
}
