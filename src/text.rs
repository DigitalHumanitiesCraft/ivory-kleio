//! The notation for claims, questions and answers.
//!
//! A statement reads `subject property value`, a rule adds `if` and its
//! conditions. Bare words are things, `?words` are variables, and quoted words
//! are text. `40 [lb]` is an amount in a unit, `13..15` a range, `3 | 5` a choice
//! of numbers, `1412-10-16 @modern` a date in a style of dating.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use crate::answer::{Answer, Found, Outcome, Pick, Question};
use crate::calendar::Calendar;
use crate::evaluate::{Gap, SumCause, Support};
use crate::extent::{Comparison, Extent, Holds, Interval, Number};
use crate::record::*;
use crate::value::{Absence, Label, Span, Value};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token {
    Word(String),
    Text(String),
    Variable(String),
    Sign(&'static str),
}

/// Longer signs come first, so that `<=` is not read as `<`.
const SIGNS: [&str; 19] = [
    ":=", "<=", ">=", "!=", "..", "<", ">", "=", ",", "(", ")", "[", "]", "@", "|", "+", "*", ":",
    "-",
];

pub(crate) const COMPARISONS: [(&str, Comparison); 6] = [
    ("<", Comparison::Less),
    ("<=", Comparison::AtMost),
    ("=", Comparison::Equal),
    ("!=", Comparison::Different),
    (">=", Comparison::AtLeast),
    (">", Comparison::Greater),
];

pub struct Reader {
    tokens: Vec<Token>,
    at: usize,
    /// How many brackets are open.
    nested: usize,
}

/// More than any stored record may contain, and little enough to be read safely.
const MAX_NESTED: usize = 64;

type Read<T> = Result<T, String>;

pub fn parse_question(text: &str) -> Read<Question> {
    let mut reader = Reader::new(text)?;
    let question = reader.question()?;
    reader.end()?;
    Ok(question)
}

pub fn parse_claim(text: &str) -> Read<Claim> {
    let mut reader = Reader::new(text)?;
    let claim = reader.claim()?;
    reader.end()?;
    Ok(claim)
}

fn tokens(text: &str) -> Read<Vec<Token>> {
    let mut found = Vec::new();
    let mut rest = text.trim_start();
    while let Some(first) = rest.chars().next() {
        if first == '#' {
            break;
        }
        if let Some(quoted) = rest.strip_prefix('"') {
            let (text, after) = quotation(quoted)?;
            found.push(Token::Text(text));
            rest = after;
        } else if let Some(name) = rest.strip_prefix('?') {
            // Signs of calculation end the name, so that `?x/2` divides.
            let end = word_end(name);
            let end = name[..end].find(['/', '-']).unwrap_or(end);
            if end == 0 {
                return Err("a variable needs a name".into());
            }
            found.push(Token::Variable(name[..end].into()));
            rest = &name[end..];
        } else if first.is_alphanumeric() || negative(rest) {
            let end = first.len_utf8() + word_end(&rest[first.len_utf8()..]);
            found.push(Token::Word(rest[..end].into()));
            rest = &rest[end..];
        } else if let Some(sign) = SIGNS.iter().find(|sign| rest.starts_with(**sign)) {
            found.push(Token::Sign(sign));
            rest = &rest[sign.len()..];
        } else if let Some(after) = rest.strip_prefix('/') {
            found.push(Token::Sign("/"));
            rest = after;
        } else {
            return Err(format!("{first:?} has no meaning here"));
        }
        rest = rest.trim_start();
    }
    Ok(found)
}

/// Reads up to the closing quotation mark. A backslash gives the next character
/// another meaning.
fn quotation(text: &str) -> Read<(String, &str)> {
    let open = || String::from("a quotation mark is not closed");
    let mut found = String::new();
    let mut rest = text.chars();
    loop {
        match rest.next().ok_or_else(open)? {
            '"' => return Ok((found, rest.as_str())),
            '\\' => found.push(match rest.next().ok_or_else(open)? {
                same @ ('"' | '\\') => same,
                'n' => '\n',
                't' => '\t',
                'r' => '\r',
                'u' => {
                    let code = rest.as_str().strip_prefix('{').and_then(|code| {
                        let (code, after) = code.split_once('}')?;
                        rest = after.chars();
                        char::from_u32(u32::from_str_radix(code, 16).ok()?)
                    });
                    code.ok_or("a character is written as \\u{E9}, with its number")?
                }
                other => {
                    return Err(format!(
                        "\\{other} has no meaning, a backslash itself is written as \\\\"
                    ));
                }
            }),
            other => found.push(other),
        }
    }
}

/// Writes text in quotation marks, so that it can be read again.
pub fn quoted(text: &str) -> String {
    let shown = |c: char| match c {
        '"' | '\\' => format!("\\{c}"),
        c if c.is_control() => c.escape_default().to_string(),
        c => c.to_string(),
    };
    format!("\"{}\"", text.chars().map(shown).collect::<String>())
}

fn negative(text: &str) -> bool {
    text.strip_prefix('-')
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

fn word_end(text: &str) -> usize {
    let inside = |c: char| c.is_alphanumeric() || "_-'./".contains(c);
    let end = text.find(|c| !inside(c)).unwrap_or(text.len());
    text[..end].find("..").unwrap_or(end)
}

fn numeric(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_digit()) || negative(word)
}

impl Reader {
    pub fn new(text: &str) -> Read<Self> {
        Ok(Self {
            tokens: tokens(text)?,
            at: 0,
            nested: 0,
        })
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn sign(&mut self, sign: &str) -> bool {
        let found = matches!(self.peek(), Some(Token::Sign(next)) if *next == sign);
        self.at += usize::from(found);
        found
    }

    fn need(&mut self, sign: &str) -> Read<()> {
        if self.sign(sign) {
            Ok(())
        } else {
            Err(self.unexpected(&format!("{sign:?}")))
        }
    }

    pub fn keyword(&mut self, word: &str) -> bool {
        let found = matches!(self.peek(), Some(Token::Word(next)) if next == word);
        self.at += usize::from(found);
        found
    }

    pub fn need_keyword(&mut self, word: &str) -> Read<()> {
        if self.keyword(word) {
            Ok(())
        } else {
            Err(self.unexpected(&format!("{word:?}")))
        }
    }

    pub fn word(&mut self) -> Read<String> {
        match self.peek() {
            Some(Token::Word(word)) => {
                let word = word.clone();
                self.at += 1;
                Ok(word)
            }
            _ => Err(self.unexpected("a word")),
        }
    }

    /// A word that names something. Names do not begin with a digit.
    pub fn name(&mut self) -> Read<Id> {
        match self.peek() {
            Some(Token::Word(word)) if !numeric(word) => Ok(Id::from(self.word()?)),
            _ => Err(self.unexpected("a name")),
        }
    }

    pub fn names(&mut self) -> Read<BTreeSet<Id>> {
        let mut names = BTreeSet::from([self.name()?]);
        while self.sign(",") {
            if !names.insert(self.name()?) {
                return Err("a name is listed twice".into());
            }
        }
        Ok(names)
    }

    pub fn text(&mut self) -> Read<String> {
        match self.peek() {
            Some(Token::Text(text)) => {
                let text = text.clone();
                self.at += 1;
                Ok(text)
            }
            _ => Err(self.unexpected("quoted text")),
        }
    }

    pub fn end(&self) -> Read<()> {
        if self.at == self.tokens.len() {
            Ok(())
        } else {
            Err(self.unexpected("the end"))
        }
    }

    fn unexpected(&self, wanted: &str) -> String {
        match self.peek() {
            Some(token) => format!("expected {wanted}, found {token:?}"),
            None => format!("expected {wanted}, found the end"),
        }
    }

    pub fn claim(&mut self) -> Read<Claim> {
        let start = self.at;
        if self.keyword("single")
            && let Ok(property) = self.word()
            && self.at == self.tokens.len()
        {
            return Ok(Claim::Single(property));
        }
        self.at = start;
        if self.keyword("distinct") {
            return Ok(Claim::Distinct(self.names()?));
        }
        if self.keyword("disjoint") {
            return Ok(Claim::Disjoint(self.names()?));
        }
        if self.keyword("complete")
            && let Ok(subject) = self.subject()
            && let Ok(property) = self.word()
            && let Ok(Expression::Term(value)) = self.expression()
            && self.at == self.tokens.len()
        {
            return Ok(Claim::Complete {
                subject,
                property,
                value,
            });
        }
        self.at = start;
        let denied = self.keyword("not");
        let subject = self.subject()?;
        let property = self.word()?;
        let value = self.expression()?;
        let mut within = BTreeSet::new();
        if self.keyword("within") {
            while !matches!(self.peek(), None | Some(Token::Word(_)))
                || matches!(self.peek(), Some(Token::Word(word)) if word != "if")
            {
                within.insert(self.name()?);
            }
            if within.is_empty() {
                return Err(self.unexpected("a context"));
            }
        }
        if self.keyword("if") {
            let conditions = self.conditions()?;
            return Ok(Claim::Rule(Rule {
                subject,
                property,
                value,
                denied,
                within,
                conditions,
            }));
        }
        match (subject, value) {
            (Term::Fixed(Value::Thing(subject)), Expression::Term(Term::Fixed(value))) => {
                Ok(Claim::Statement(Statement {
                    subject,
                    property,
                    value,
                    denied,
                    within,
                }))
            }
            _ => Err("a statement without conditions needs a fixed subject and value".into()),
        }
    }

    /// `find ?x, ?y where ...` or `whether ...`
    pub fn question(&mut self) -> Read<Question> {
        let mut select = Vec::new();
        if !self.keyword("whether") {
            self.need_keyword("find")?;
            loop {
                select.push(self.variable()?);
                if !self.sign(",") {
                    break;
                }
            }
            self.need_keyword("where")?;
        }
        let conditions = self.conditions()?;
        let once_per = if self.keyword("once") {
            self.need_keyword("per")?;
            Some(self.word()?)
        } else {
            None
        };
        Ok(Question {
            select,
            conditions,
            once_per,
        })
    }

    fn variable(&mut self) -> Read<String> {
        match self.peek() {
            Some(Token::Variable(name)) => {
                let name = name.clone();
                self.at += 1;
                Ok(name)
            }
            _ => Err(self.unexpected("a variable")),
        }
    }

    fn subject(&mut self) -> Read<Term> {
        match self.peek() {
            Some(Token::Variable(_)) => Ok(Term::Variable(self.variable()?)),
            _ => Ok(Term::Fixed(Value::Thing(self.name()?))),
        }
    }

    fn conditions(&mut self) -> Read<Vec<Condition>> {
        let mut found = vec![self.condition()?];
        while self.sign(",") {
            found.push(self.condition()?);
        }
        Ok(found)
    }

    fn context(&mut self) -> Read<Option<Id>> {
        if self.keyword("within") {
            self.name().map(Some)
        } else {
            Ok(None)
        }
    }

    fn condition(&mut self) -> Read<Condition> {
        let named = matches!(self.tokens.get(self.at + 1), Some(Token::Sign(":=")));
        if named {
            let result = self.variable()?;
            self.need(":=")?;
            if self.keyword("count") {
                let counted = Term::Variable(self.variable()?);
                return Ok(Condition::Count {
                    result,
                    counted,
                    of: self.inner()?,
                });
            }
            if self.keyword("sum") {
                let item = Term::Variable(self.variable()?);
                let property = self.word()?;
                return Ok(Condition::Sum {
                    result,
                    item,
                    property,
                    within: self.context()?,
                    of: self.inner()?,
                });
            }
            return Ok(Condition::Named(result, self.expression()?));
        }
        let denied = self.keyword("not");
        let begins = match self.peek() {
            Some(Token::Word(word)) => word != "absent",
            Some(Token::Variable(_)) => true,
            _ => false,
        };
        let stated =
            denied || begins && matches!(self.tokens.get(self.at + 1), Some(Token::Word(_)));
        if stated {
            let subject = self.subject()?;
            let property = self.word()?;
            let value = self.expression()?;
            let within = self.context()?;
            return Ok(Condition::Stated {
                subject,
                property,
                value,
                denied,
                within,
            });
        }
        let left = self.expression()?;
        let comparison = COMPARISONS
            .into_iter()
            .find(|(sign, _)| self.sign(sign))
            .ok_or_else(|| self.unexpected("a comparison"))?
            .1;
        Ok(Condition::Compared(left, comparison, self.expression()?))
    }

    fn inner(&mut self) -> Read<Vec<Condition>> {
        self.need_keyword("of")?;
        self.need("(")?;
        self.nest()?;
        let conditions = self.conditions()?;
        self.nested -= 1;
        self.need(")")?;
        Ok(conditions)
    }

    fn nest(&mut self) -> Read<()> {
        self.nested += 1;
        if self.nested > MAX_NESTED {
            return Err("this is nested too deeply".into());
        }
        Ok(())
    }

    /// Brackets, sums and products each have a limit. Together they could still go
    /// deeper than the program can follow, so every bracket is measured as well.
    fn expression(&mut self) -> Read<Expression> {
        let found = self.sum()?;
        if found.depth() > MAX_NESTED {
            return Err("this is nested too deeply".into());
        }
        Ok(found)
    }

    fn sum(&mut self) -> Read<Expression> {
        let mut left = self.product()?;
        for _ in 0..MAX_NESTED {
            let function = if self.sign("+") {
                Function::Add
            } else if self.sign("-") {
                Function::Subtract
            } else {
                return Ok(left);
            };
            left = Expression::Apply(function, vec![left, self.product()?]);
        }
        Err("this calculation has too many steps".into())
    }

    fn product(&mut self) -> Read<Expression> {
        let mut left = self.measured()?;
        for _ in 0..MAX_NESTED {
            let function = if self.sign("*") {
                Function::Multiply
            } else if self.sign("/") {
                Function::Divide
            } else {
                return Ok(left);
            };
            // A unit after a product counts the product.
            let product = Expression::Apply(function, vec![left, self.single_value()?]);
            left = self.in_unit(product)?;
        }
        Err("this calculation has too many steps".into())
    }

    fn measured(&mut self) -> Read<Expression> {
        let value = self.single_value()?;
        self.in_unit(value)
    }

    fn in_unit(&mut self, value: Expression) -> Read<Expression> {
        if !self.sign("[") {
            return Ok(value);
        }
        let unit = self.subject()?;
        self.need("]")?;
        Ok(match (value, unit) {
            (
                Expression::Term(Term::Fixed(Value::Quantity { number, unit: None })),
                Term::Fixed(Value::Thing(unit)),
            ) => Expression::Term(Term::Fixed(Value::Quantity {
                number,
                unit: Some(unit),
            })),
            (value, unit) => Expression::InUnit(Box::new(value), unit),
        })
    }

    fn single_value(&mut self) -> Read<Expression> {
        if self.sign("(") {
            self.nest()?;
            let inner = self.expression()?;
            self.nested -= 1;
            self.need(")")?;
            return Ok(inner);
        }
        let called = matches!(self.tokens.get(self.at + 1), Some(Token::Sign("(")));
        let fixed = |value| Ok(Expression::Term(Term::Fixed(value)));
        match self.peek() {
            Some(Token::Variable(_)) => Ok(Expression::Term(Term::Variable(self.variable()?))),
            Some(Token::Text(_)) => fixed(Value::Text(self.text()?)),
            Some(Token::Sign("..")) => self.literal(),
            Some(Token::Word(word)) if numeric(word) => self.literal(),
            Some(Token::Word(_)) if called => self.call(),
            Some(Token::Word(word)) if word == "absent" => {
                self.at += 1;
                fixed(Value::Absent(absence(&self.word()?)?))
            }
            Some(Token::Word(_)) => fixed(Value::Thing(self.name()?)),
            _ => Err(self.unexpected("a value")),
        }
    }

    fn call(&mut self) -> Read<Expression> {
        let function = match self.word()?.as_str() {
            "span" => Function::Span,
            "from" => Function::From,
            "until" => Function::Until,
            "or" => Function::Or,
            other => return Err(format!("there is no function {other:?}")),
        };
        self.need("(")?;
        self.nest()?;
        let mut arguments = vec![self.expression()?];
        while self.sign(",") {
            arguments.push(self.expression()?);
        }
        self.nested -= 1;
        self.need(")")?;
        Ok(Expression::Apply(function, arguments))
    }

    /// Numbers or dates, with ranges and choices between them.
    fn literal(&mut self) -> Read<Expression> {
        let mut parts: Vec<(Option<String>, Option<String>)> = Vec::new();
        loop {
            let from = self.digits()?;
            // Two dots alone stand for any number or date.
            let to = if self.sign("..") {
                self.digits()?
            } else if from.is_none() {
                return Err(self.unexpected("a number or date"));
            } else {
                from.clone()
            };
            parts.push((from, to));
            if !self.sign("|") {
                break;
            }
        }
        let value = if self.sign("@") {
            let style = self.name()?;
            let possible = parts
                .into_iter()
                .map(|(first, last)| {
                    Ok(Span {
                        first: first.map(|text| label(&text)).transpose()?,
                        last: last.map(|text| label(&text)).transpose()?,
                    })
                })
                .collect::<Read<_>>()?;
            Value::Dates { possible, style }
        } else {
            let intervals = parts
                .into_iter()
                .map(|(low, high)| {
                    let low = low.map(|text| number(&text)).transpose()?;
                    let high = high.map(|text| number(&text)).transpose()?;
                    if matches!((low, high), (Some(low), Some(high)) if low > high) {
                        return Err("a range ends before it begins".to_string());
                    }
                    Ok(Interval::new(low, high))
                })
                .collect::<Read<_>>()?;
            let number = Extent::of(intervals).ok_or("no number is possible")?;
            Value::Quantity { number, unit: None }
        };
        Ok(Expression::Term(Term::Fixed(value)))
    }

    fn digits(&mut self) -> Read<Option<String>> {
        match self.peek() {
            Some(Token::Word(word)) if numeric(word) => self.word().map(Some),
            _ => Ok(None),
        }
    }
}

pub(crate) fn number(text: &str) -> Read<Number> {
    let wrong =
        || format!("{text:?} is not a number. A date needs its style, as in {text} @modern");
    if let Some((above, below)) = text.split_once('/') {
        let below: i64 = below.parse().map_err(|_| wrong())?;
        let above: i64 = above.parse().map_err(|_| wrong())?;
        if below <= 0 || above == i64::MIN {
            return Err(wrong());
        }
        return Ok(Number::new(above, below));
    }
    let (whole, part) = text.split_once('.').unwrap_or((text, ""));
    if part.len() > 9 || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(wrong());
    }
    let scale = 10i64.pow(part.len() as u32);
    let digits: i64 = format!("{whole}{part}").parse().map_err(|_| wrong())?;
    Ok(Number::new(digits, scale))
}

fn label(text: &str) -> Read<Label> {
    let wrong = || format!("{text:?} is not a date such as 1412, 1412-10 or 1412-10-16");
    let mut parts = text.split('-');
    let year = parts
        .next()
        .and_then(|year| year.parse().ok())
        .ok_or_else(wrong)?;
    let mut two = || {
        parts
            .next()
            .map(|part| part.parse().map_err(|_| wrong()))
            .transpose()
    };
    let (month, day) = (two()?, two()?);
    if parts.next().is_some() {
        return Err(wrong());
    }
    Ok(Label { year, month, day })
}

const ABSENCES: [(&str, Absence); 5] = [
    ("destroyed", Absence::Destroyed),
    ("not_recorded", Absence::NotRecorded),
    ("illegible", Absence::Illegible),
    ("not_applicable", Absence::NotApplicable),
    ("not_found", Absence::NotFound),
];

fn absence(word: &str) -> Read<Absence> {
    let found = ABSENCES.iter().find(|(name, _)| *name == word);
    found
        .map(|(_, reason)| *reason)
        .ok_or_else(|| format!("{word:?} is no reason for absence"))
}

/// Writes a value in the notation. Days appear as dates of a year that begins on
/// 1 January, in the calendar in which the first of them was written.
pub fn show(value: &Value) -> String {
    match value {
        Value::Text(text) => quoted(text),
        Value::Thing(id) => id.to_string(),
        Value::Quantity { number, unit } => {
            let shown = extent(number, show_number);
            match unit {
                Some(unit) => format!("{shown} [{unit}]"),
                None => shown,
            }
        }
        Value::Days { number, shown } => {
            let day = |number: Number| {
                let date = shown.date(number.to_integer());
                let mut label = format!("{:04}-{:02}-{:02}", date.year, date.month, date.day);
                if !number.is_integer() {
                    let _ = write!(label, " + {} [day]", show_number(number.fract()));
                }
                label
            };
            let days = extent(number, day);
            match shown {
                Calendar::Julian => days,
                Calendar::Gregorian => format!("{days} @gregorian"),
            }
        }
        Value::Dates { possible, style } => {
            let end = |label: Option<Label>| {
                let Some(Label { year, month, day }) = label else {
                    return String::new();
                };
                let mut text = year.to_string();
                for part in [month, day].into_iter().flatten() {
                    let _ = write!(text, "-{part:02}");
                }
                text
            };
            let spans: Vec<String> = possible
                .iter()
                .map(|span| {
                    if span.first == span.last && span.first.is_some() {
                        end(span.first)
                    } else {
                        format!("{}..{}", end(span.first), end(span.last))
                    }
                })
                .collect();
            format!("{} @{style}", spans.join(" | "))
        }
        Value::Absent(reason) => {
            let name = ABSENCES.iter().find(|(_, known)| known == reason);
            format!("absent {}", name.map_or("", |(name, _)| name))
        }
        Value::Unknown => "unknown".into(),
    }
}

fn show_term(term: &Term) -> String {
    match term {
        Term::Fixed(value) => show(value),
        Term::Variable(name) => format!("?{name}"),
    }
}

/// How tightly the parts of a calculation belong together. A weaker part inside a
/// stronger one needs brackets.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Strength {
    Sum,
    Product,
    Single,
}

fn show_expression(expression: &Expression, needed: Strength) -> String {
    let (own, text) = match expression {
        Expression::Term(term) => {
            let counted = matches!(term, Term::Fixed(Value::Quantity { unit: Some(_), .. }));
            let own = if counted {
                Strength::Product
            } else {
                Strength::Single
            };
            (own, show_term(term))
        }
        Expression::InUnit(number, unit) => {
            // After a product, a unit counts the whole of it.
            let inner = match **number {
                Expression::Apply(Function::Multiply | Function::Divide, _) => Strength::Product,
                _ => Strength::Single,
            };
            let number = show_expression(number, inner);
            (Strength::Product, format!("{number} [{}]", show_term(unit)))
        }
        Expression::Apply(function, arguments) => {
            let between = |own, right, sign| match arguments.as_slice() {
                [a, b] => {
                    let (a, b) = (show_expression(a, own), show_expression(b, right));
                    (own, format!("{a} {sign} {b}"))
                }
                // The kernel refuses this, so it is never stored.
                _ => (own, String::new()),
            };
            let call = |name| {
                let all = arguments
                    .iter()
                    .map(|one| show_expression(one, Strength::Sum));
                let all: Vec<String> = all.collect();
                (Strength::Single, format!("{name}({})", all.join(", ")))
            };
            match function {
                Function::Add => between(Strength::Sum, Strength::Product, "+"),
                Function::Subtract => between(Strength::Sum, Strength::Product, "-"),
                Function::Multiply => between(Strength::Product, Strength::Single, "*"),
                Function::Divide => between(Strength::Product, Strength::Single, "/"),
                Function::Span => call("span"),
                Function::From => call("from"),
                Function::Until => call("until"),
                Function::Or => call("or"),
            }
        }
    };
    if own < needed {
        format!("({text})")
    } else {
        text
    }
}

fn show_conditions(conditions: &[Condition]) -> String {
    let shown: Vec<String> = conditions.iter().map(show_condition).collect();
    shown.join(", ")
}

fn show_condition(condition: &Condition) -> String {
    let value = |value| show_expression(value, Strength::Sum);
    let within = |context: &Option<Id>| match context {
        Some(context) => format!(" within {context}"),
        None => String::new(),
    };
    match condition {
        Condition::Stated {
            subject,
            property,
            value: stated,
            denied,
            within: context,
        } => format!(
            "{}{} {property} {}{}",
            if *denied { "not " } else { "" },
            show_term(subject),
            value(stated),
            within(context)
        ),
        Condition::Compared(left, comparison, right) => {
            let sign = COMPARISONS.iter().find(|(_, one)| one == comparison);
            let sign = sign.map_or("", |(sign, _)| sign);
            format!("{} {sign} {}", value(left), value(right))
        }
        Condition::Named(name, named) => format!("?{name} := {}", value(named)),
        Condition::Count {
            result,
            counted,
            of,
        } => format!(
            "?{result} := count {} of ({})",
            show_term(counted),
            show_conditions(of)
        ),
        Condition::Sum {
            result,
            item,
            property,
            within: context,
            of,
        } => format!(
            "?{result} := sum {} {property}{} of ({})",
            show_term(item),
            within(context),
            show_conditions(of)
        ),
    }
}

/// Writes a claim so that [`parse_claim`] reads the same again. The commit checks
/// that this is so, because everything stored must be possible to take out.
pub fn show_claim(claim: &Claim) -> String {
    let comma = |ids: &BTreeSet<Id>| ids.iter().map(Id::as_str).collect::<Vec<_>>().join(", ");
    match claim {
        Claim::Statement(statement) => show_statement(statement),
        Claim::Rule(rule) => format!(
            "{}{} {} {}{} if {}",
            if rule.denied { "not " } else { "" },
            show_term(&rule.subject),
            rule.property,
            show_expression(&rule.value, Strength::Sum),
            show_contexts(&rule.within),
            show_conditions(&rule.conditions)
        ),
        Claim::Single(property) => format!("single {property}"),
        Claim::Distinct(things) => format!("distinct {}", comma(things)),
        Claim::Disjoint(contexts) => format!("disjoint {}", comma(contexts)),
        Claim::Complete {
            subject,
            property,
            value,
        } => format!(
            "complete {} {property} {}",
            show_term(subject),
            show_term(value)
        ),
    }
}

pub fn show_statement(statement: &Statement) -> String {
    format!(
        "{}{} {} {}{}",
        if statement.denied { "not " } else { "" },
        statement.subject,
        statement.property,
        show(&statement.value),
        show_contexts(&statement.within)
    )
}

fn show_contexts(within: &BTreeSet<Id>) -> String {
    if within.is_empty() {
        String::new()
    } else {
        format!(" within {}", list(within))
    }
}

/// Writes a number as a decimal if that is exact, otherwise as a fraction.
pub(crate) fn show_number(number: Number) -> String {
    let scale = [10, 100, 1000]
        .into_iter()
        .find(|scale| scale % number.denom() == 0);
    match (scale, number.numer().checked_mul(scale.unwrap_or(1))) {
        (Some(scale), Some(scaled)) if !number.is_integer() => {
            let digits = scale.ilog10() as usize;
            let shown = (scaled / number.denom()).unsigned_abs();
            let sign = if scaled < 0 { "-" } else { "" };
            let scale = scale as u64;
            format!("{sign}{}.{:0digits$}", shown / scale, shown % scale)
        }
        _ => number.to_string(),
    }
}

fn extent(extent: &Extent, show: impl Fn(Number) -> String) -> String {
    let end = |number: Option<Number>| number.map(&show).unwrap_or_default();
    let parts: Vec<String> = extent
        .intervals()
        .iter()
        .map(|part| {
            if part.low.is_some() && part.low == part.high {
                end(part.low)
            } else {
                format!("{}..{}", end(part.low), end(part.high))
            }
        })
        .collect();
    parts.join(" | ")
}

fn list<'a>(ids: impl IntoIterator<Item = &'a Id>) -> String {
    ids.into_iter()
        .map(Id::as_str)
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn show_found(found: &Found) -> String {
    let values: Vec<String> = found
        .values
        .iter()
        .map(|(name, value)| format!("?{name} = {}", show(value)))
        .collect();
    let values = values.join(", ");
    let mut text = match (found.holds, found.denied, values.is_empty()) {
        (Holds::No, ..) if values.is_empty() => "no".into(),
        (Holds::No, ..) => format!("no {values}"),
        (Holds::Possibly, false, true) => "possibly".into(),
        (Holds::Possibly, false, false) => format!("possibly {values}"),
        (Holds::Possibly, true, _) => format!("possibly not {values}").trim_end().into(),
        (Holds::Yes, true, true) => "denied".into(),
        (Holds::Yes, true, false) => format!("not {values}"),
        (Holds::Yes, false, true) => "yes".into(),
        (Holds::Yes, false, false) => values,
    };
    if !found.within.is_empty() {
        let _ = write!(text, " within {}", list(&found.within));
    }
    text
}

pub fn show_pick(pick: &Pick) -> String {
    match pick {
        Pick::Member(id) => id.to_string(),
        Pick::Neither(members) => format!("neither {}", list(members)),
    }
}

/// What was found, without the combinations under which it follows.
pub fn show_findings(outcome: &Outcome) -> String {
    if !outcome.sum_refusal.is_empty() {
        let causes = outcome
            .sum_refusal
            .keys()
            .map(show_cause)
            .collect::<Vec<_>>();
        return format!("sum refused ({})", causes.join(", "));
    }
    let found: Vec<String> = outcome
        .found
        .iter()
        .map(|(found, _)| show_found(found))
        .collect();
    if found.is_empty() {
        "nothing".into()
    } else {
        found.join("; ")
    }
}

pub fn show_outcome(outcome: &Outcome) -> String {
    let under: Vec<String> = outcome
        .under
        .iter()
        .map(|picks| picks.iter().map(show_pick).collect::<Vec<_>>().join(" + "))
        .collect();
    let under = if under.iter().all(String::is_empty) {
        "always".into()
    } else {
        under.join(" or ")
    };
    format!("{under}: {}", show_findings(outcome))
}

fn show_cause(cause: &SumCause) -> String {
    match cause {
        SumCause::RepeatedTarget {
            first,
            second,
            target,
        } => format!("{first} and {second} both refer to {target}"),
        SumCause::IncompatibleUnits { units, .. } => {
            show_gap(&Gap::IncompatibleUnits(units.clone()))
        }
    }
}

pub fn show_gap(gap: &Gap) -> String {
    match gap {
        Gap::StyleOfDating(style) => {
            format!("calendar or beginning of the year of {style} is not established")
        }
        Gap::NoSuchDate(date) => format!("{} does not exist in its style of dating", show(date)),
        Gap::Incomparable(a, b) => format!("{} and {} cannot be compared", show(a), show(b)),
        Gap::Incalculable(a, b) => format!("{} and {} cannot be combined", show(a), show(b)),
        Gap::IncompatibleUnits(units) => {
            let names = units
                .iter()
                .map(|unit| match unit {
                    Some(id) => format!("[{id}]"),
                    None => "unitless".into(),
                })
                .collect::<Vec<_>>()
                .join(" ");
            format!("incompatible units in sum: {names}")
        }
        Gap::NothingFound => "nothing was found to count or add".into(),
        Gap::PossiblySame(a, b) => format!("{a} and {b} might be one thing"),
        Gap::PossiblyIncluded(id) => format!("{id} might not belong here"),
        Gap::UnresolvedReference(id) => format!("no unique counting unit for {id}"),
        Gap::DisjointContexts(contexts) => format!("no common context for {}", list(contexts)),
        Gap::Incomplete {
            sum: Some(sum),
            missing,
        } => {
            format!("{} without {}", show(sum), list(missing))
        }
        Gap::Incomplete { sum: None, missing } => format!("no value for {}", list(missing)),
    }
}

#[derive(Default)]
struct Displayed<'a> {
    ways: BTreeSet<&'a Support>,
    cut: bool,
}

// Count a finding once, even if several combinations produce it. A merged
// outcome can have a shorter list than the union of its individual branches.
fn displayed(answer: &Answer) -> BTreeMap<&Found, Displayed<'_>> {
    let mut result = BTreeMap::<_, Displayed>::new();
    for outcome in &answer.outcomes {
        for (i, (found, reasons)) in outcome.found.iter().enumerate() {
            let item = result.entry(found).or_default();
            for branch in 0..outcome.combinations.len() {
                let local = outcome
                    .by_combination
                    .get(branch)
                    .map_or(reasons, |row| &row[i]);
                item.ways.extend(local.supports());
                item.cut |= local.truncated();
            }
        }
    }
    result
}

/// Compare the union of findings and the reported sets of interpretations.
/// Assignment to combinations and individual witnesses remain in the reports.
pub fn show_impact(before: &Answer, after: &Answer) -> String {
    let left = displayed(before);
    let right = displayed(after);
    let mut details = String::new();
    let (mut retained, mut changed, mut incomplete) = (0, 0, 0);
    for found in left
        .keys()
        .chain(right.keys())
        .copied()
        .collect::<BTreeSet<_>>()
    {
        let pair = (left.get(found), right.get(found));
        let status = match pair {
            (Some(a), Some(b)) => {
                retained += 1;
                incomplete += usize::from(a.cut || b.cut);
                changed += usize::from(a.ways != b.ways);
                if !a.cut && !b.cut && a.ways == b.ways {
                    continue;
                }
                "retained"
            }
            (Some(_), None) => "lost",
            (None, Some(_)) => "gained",
            (None, None) => unreachable!(),
        };
        let _ = writeln!(details, "{status} {}", show_found(found));
        for (side, item) in [("before", pair.0), ("after", pair.1)] {
            if let Some(item) = item {
                let ways = item
                    .ways
                    .iter()
                    .map(|way| {
                        let ids = way.iter().map(|id| quoted(id.as_str())).collect::<Vec<_>>();
                        format!("[{}]", ids.join(", "))
                    })
                    .collect::<Vec<_>>();
                let note = if item.cut { " [truncated]" } else { "" };
                let _ = writeln!(details, "  {side}: {}{note}", ways.join(" or "));
            }
        }
    }
    let mut text = format!(
        "Across surviving combinations: lost {}, gained {}, retained {retained} ({changed} with different displayed grounds, {incomplete} incomplete).\n",
        left.len() - retained,
        right.len() - retained
    );
    text.push_str(
        "Grounds are pooled across combinations. Use ask --json for conditions and derivations.\n",
    );
    for (side, answer) in [("before", before), ("after", after)] {
        let combinations: usize = answer.outcomes.iter().map(|o| o.combinations.len()).sum();
        let noun = if combinations == 1 {
            "combination"
        } else {
            "combinations"
        };
        let _ = writeln!(
            text,
            "{side}: {combinations} surviving {noun}, {} excluded by contradiction",
            answer.contradiction_evidence.len()
        );
        let mut notices = BTreeSet::new();
        for outcome in &answer.outcomes {
            for gap in &outcome.gaps {
                notices.insert(format!("gap: {}", show_gap(gap)));
            }
            for cause in outcome.sum_refusal.keys() {
                notices.insert(format!("sum refused: {}", show_cause(cause)));
            }
        }
        for notice in notices {
            let _ = writeln!(text, "  {notice}");
        }
    }
    text + &details
}

/// Writes an answer with one line for each outcome, contradiction and gap.
pub fn show_answer(answer: &Answer, reasons: bool) -> String {
    let mut text = String::new();
    for outcome in &answer.outcomes {
        let _ = writeln!(text, "{}", show_outcome(outcome));
        if reasons {
            for (cause, grounds) in &outcome.sum_refusal {
                let ways: Vec<_> = grounds.supports().iter().map(list).collect();
                let _ = writeln!(
                    text,
                    "  {} because {}",
                    show_cause(cause),
                    ways.join(" or ")
                );
            }
            for (found, reasons) in &outcome.found {
                let ways: Vec<String> = reasons.supports().iter().map(list).collect();
                let _ = writeln!(
                    text,
                    "  {} because {}",
                    show_found(found),
                    ways.join(" or ")
                );
            }
        }
    }
    for conflict in &answer.conflicts {
        let _ = writeln!(text, "contradiction: {}", list(conflict));
    }
    let gaps: BTreeSet<&Gap> = answer
        .outcomes
        .iter()
        .flat_map(|outcome| &outcome.gaps)
        .collect();
    for gap in gaps {
        let _ = writeln!(text, "gap: {}", show_gap(gap));
    }
    text
}
