//! The form in which records are stored, and its reading.
//!
//! Every kind has a fixed number, every field a fixed place. Names, properties and
//! variables are defined once in the file and then referred to by number. Numbers
//! take seven bits for each byte, so that small ones are short. A changed form needs
//! a new [`VERSION`](crate::log::VERSION).

use std::collections::{BTreeSet, HashMap};

use crate::extent::{Comparison, Extent, Interval, Number};
use crate::record::*;
use crate::value::{Absence, Label, Span, Value};

/// Deeper than any record that passes the checks of [`State`](crate::state::State),
/// and little enough to be read without exhausting the stack.
const MAX_DEPTH: usize = 80;

type Read<T> = Result<T, String>;

/// The names defined so far, each with its number.
#[derive(Clone, Debug, Default)]
pub struct Names {
    list: Vec<Id>,
    numbers: HashMap<Id, usize>,
}

/// The content of one frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Body {
    /// Names used here for the first time, in the order of their use.
    pub names: Vec<Id>,
    pub bytes: Vec<u8>,
}

impl Names {
    pub fn add(&mut self, names: Vec<Id>) {
        for name in names {
            self.numbers.insert(name.clone(), self.list.len());
            self.list.push(name);
        }
    }

    pub fn encode(&self, note: &str, records: &[Record]) -> Body {
        let mut to = Writer {
            known: self,
            new: HashMap::new(),
            names: Vec::new(),
            bytes: Vec::new(),
        };
        records.iter().for_each(|record| record.write(&mut to));
        let (names, content) = (to.names, std::mem::take(&mut to.bytes));
        let mut start = Vec::new();
        for text in [note].into_iter().chain(names.iter().map(Id::as_str)) {
            write_number(&mut start, text.len() as u64);
            start.extend(text.as_bytes());
        }
        start.extend(content);
        Body {
            names,
            bytes: start,
        }
    }

    /// Reads a frame and returns its note, its records and the names it defines.
    pub fn decode(
        &self,
        bytes: &[u8],
        names: u32,
        records: u32,
    ) -> Read<(String, Vec<Record>, Vec<Id>)> {
        let mut from = Reader {
            known: self,
            names: Vec::new(),
            bytes,
            depth: 0,
        };
        let note = String::read(&mut from)?;
        for _ in 0..names {
            let name = String::read(&mut from)?;
            from.names.push(name.into());
        }
        let mut found = Vec::new();
        for _ in 0..records {
            found.push(Record::read(&mut from)?);
        }
        if !from.bytes.is_empty() {
            return Err("something follows the last record".into());
        }
        // Everything has one form only. This refuses all others at once, such as
        // names defined twice, sets out of order and numbers longer than needed.
        let again = self.encode(&note, &found);
        if again.bytes != bytes || again.names != from.names {
            return Err("a record does not have the form in which it is written".into());
        }
        Ok((note, found, from.names))
    }
}

struct Writer<'a> {
    known: &'a Names,
    new: HashMap<Id, usize>,
    names: Vec<Id>,
    bytes: Vec<u8>,
}

struct Reader<'a> {
    known: &'a Names,
    names: Vec<Id>,
    bytes: &'a [u8],
    depth: usize,
}

fn write_number(to: &mut Vec<u8>, mut number: u64) {
    while number >= 0x80 {
        to.push(number as u8 | 0x80);
        number >>= 7;
    }
    to.push(number as u8);
}

impl Writer<'_> {
    fn name(&mut self, name: &str) {
        let known = self.known.numbers.get(name).or(self.new.get(name)).copied();
        let number = known.unwrap_or_else(|| {
            let number = self.known.list.len() + self.names.len();
            let name = Id::from(name);
            self.new.insert(name.clone(), number);
            self.names.push(name);
            number
        });
        write_number(&mut self.bytes, number as u64);
    }
}

impl<'a> Reader<'a> {
    fn take(&mut self, count: u64) -> Read<&'a [u8]> {
        let count = usize::try_from(count).ok();
        let parts = count.and_then(|count| self.bytes.split_at_checked(count));
        let (taken, rest) = parts.ok_or("a record ends too early")?;
        self.bytes = rest;
        Ok(taken)
    }

    fn byte(&mut self) -> Read<u8> {
        Ok(self.take(1)?[0])
    }

    fn name(&mut self) -> Read<Id> {
        let number = u64::read(self)? as usize;
        let known = self.known.list.len();
        let name = match number.checked_sub(known) {
            Some(new) => self.names.get(new),
            None => self.known.list.get(number),
        };
        name.cloned().ok_or("a name is not defined".into())
    }

    fn nested<T>(&mut self, read: impl FnOnce(&mut Self) -> Read<T>) -> Read<T> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err("a record is nested too deeply".into());
        }
        let found = read(self)?;
        self.depth -= 1;
        Ok(found)
    }
}

trait Coded: Sized {
    fn write(&self, to: &mut Writer);
    fn read(from: &mut Reader) -> Read<Self>;
}

impl Coded for u64 {
    fn write(&self, to: &mut Writer) {
        write_number(&mut to.bytes, *self);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        let mut number = 0;
        for shift in (0..64).step_by(7) {
            let byte = from.byte()?;
            let part = u64::from(byte & 0x7F);
            if (part << shift) >> shift != part {
                break;
            }
            number |= part << shift;
            if byte < 0x80 {
                return Ok(number);
            }
        }
        Err("a number is too large".into())
    }
}

/// Small numbers stay short whatever their sign.
impl Coded for i64 {
    fn write(&self, to: &mut Writer) {
        (((self << 1) ^ (self >> 63)) as u64).write(to);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        let number = u64::read(from)?;
        Ok((number >> 1) as i64 ^ -((number & 1) as i64))
    }
}

impl Coded for i32 {
    fn write(&self, to: &mut Writer) {
        i64::from(*self).write(to);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        Self::try_from(i64::read(from)?).map_err(|_| "a number is too large".into())
    }
}

impl Coded for u8 {
    fn write(&self, to: &mut Writer) {
        to.bytes.push(*self);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        from.byte()
    }
}

impl Coded for bool {
    fn write(&self, to: &mut Writer) {
        u8::from(*self).write(to);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        Ok(from.byte()? != 0)
    }
}

/// Free text. Names and properties are written as numbers instead.
impl Coded for String {
    fn write(&self, to: &mut Writer) {
        (self.len() as u64).write(to);
        to.bytes.extend(self.as_bytes());
    }

    fn read(from: &mut Reader) -> Read<Self> {
        let length = u64::read(from)?;
        let text = std::str::from_utf8(from.take(length)?);
        text.map(String::from).map_err(|error| error.to_string())
    }
}

impl Coded for Id {
    fn write(&self, to: &mut Writer) {
        to.name(self.as_str());
    }

    fn read(from: &mut Reader) -> Read<Self> {
        from.name()
    }
}

impl Coded for Number {
    fn write(&self, to: &mut Writer) {
        self.numer().write(to);
        self.denom().write(to);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        let (above, below) = (i64::read(from)?, i64::read(from)?);
        if below <= 0 {
            return Err("a fraction has no positive divisor".into());
        }
        Ok(Self::new(above, below))
    }
}

impl<T: Coded> Coded for Option<T> {
    fn write(&self, to: &mut Writer) {
        self.is_some().write(to);
        if let Some(value) = self {
            value.write(to);
        }
    }

    fn read(from: &mut Reader) -> Read<Self> {
        bool::read(from)?.then(|| T::read(from)).transpose()
    }
}

impl<T: Coded> Coded for Box<T> {
    fn write(&self, to: &mut Writer) {
        T::write(self, to);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        from.nested(T::read).map(Self::new)
    }
}

// The declared number of members is not trusted: nothing is reserved for it.
impl<T: Coded> Coded for Vec<T> {
    fn write(&self, to: &mut Writer) {
        (self.len() as u64).write(to);
        self.iter().for_each(|member| member.write(to));
    }

    fn read(from: &mut Reader) -> Read<Self> {
        let count = u64::read(from)?;
        from.nested(|from| {
            let mut found = Self::new();
            for _ in 0..count {
                found.push(T::read(from)?);
            }
            Ok(found)
        })
    }
}

impl<T: Coded + Ord> Coded for BTreeSet<T> {
    fn write(&self, to: &mut Writer) {
        (self.len() as u64).write(to);
        self.iter().for_each(|member| member.write(to));
    }

    fn read(from: &mut Reader) -> Read<Self> {
        let count = u64::read(from)?;
        (0..count).map(|_| T::read(from)).collect()
    }
}

impl Coded for Extent {
    fn write(&self, to: &mut Writer) {
        self.intervals().to_vec().write(to);
    }

    fn read(from: &mut Reader) -> Read<Self> {
        Self::of(Vec::read(from)?).ok_or("no number is possible".into())
    }
}

/// Text that is a property or a variable is marked with `name`, because it is
/// repeated often.
macro_rules! write {
    ($to:ident, $value:expr) => {
        $value.write($to)
    };
    ($to:ident, $value:expr, name) => {
        $to.name($value)
    };
}

macro_rules! read {
    ($from:ident) => {
        Coded::read($from)?
    };
    ($from:ident, name) => {
        $from.name()?.into()
    };
}

/// Writes and reads the fields in the order given.
macro_rules! fields {
    ($type:ident { $($field:ident $(: $how:ident)?),* }) => {
        impl Coded for $type {
            fn write(&self, to: &mut Writer) {
                $(write!(to, &self.$field $(, $how)?);)*
            }

            fn read(from: &mut Reader) -> Read<Self> {
                Ok(Self { $($field: read!(from $(, $how)?)),* })
            }
        }
    };
}

/// Writes and reads the number of a kind, and then its parts in the order given.
macro_rules! kinds {
    ($type:ident { $(
        $number:literal $kind:ident
        $({ $($field:ident $(: $how:ident)?),* })?
        $(( $($part:ident $(: $what:ident)?),* ))?
    ,)* } $(only answers contain $other:pat)?) => {
        impl Coded for $type {
            fn write(&self, to: &mut Writer) {
                match self {
                    $(Self::$kind $({ $($field),* })? $(( $($part),* ))? => {
                        to.bytes.push($number);
                        $($(write!(to, $field $(, $how)?);)*)?
                        $($(write!(to, $part $(, $what)?);)*)?
                    })*
                    $($other => unreachable!("only answers contain this"),)?
                }
            }

            fn read(from: &mut Reader) -> Read<Self> {
                match from.byte()? {
                    $($number => {
                        $($(let $field = read!(from $(, $how)?);)*)?
                        $($(let $part = read!(from $(, $what)?);)*)?
                        Ok(Self::$kind $({ $($field),* })? $(( $($part),* ))?)
                    })*
                    other => Err(format!("{} {other} is not known", stringify!($type))),
                }
            }
        }
    };
}

kinds!(Record {
    1 Source(source),
    2 Trace(trace),
    3 Agent(agent),
    4 Context(context),
    5 Reported { id, statement },
    6 Interpretation(interpretation),
    7 Alternatives(alternatives),
    8 Release(release),
    9 Decision(decision),
});
fields!(Source { id, title, origin });
kinds!(Origin { 1 Historical, 2 Synthetic, });
fields!(Trace {
    id,
    source,
    locator,
    kind,
    content
});
kinds!(TraceKind { 1 Wording, 2 Feature, });
fields!(Agent { id, kind, name });
kinds!(AgentKind { 1 Person, 2 Machine, });
fields!(Context { id, label, part_of });
fields!(Statement {
    subject,
    property: name,
    value,
    denied,
    within
});
fields!(Interpretation {
    id,
    claims,
    traces,
    premises,
    assumed,
    agent,
    made_on,
    grounds,
    supersedes
});
fields!(Alternatives {
    id,
    members,
    exhaustive,
    agent,
    grounds
});
fields!(Release {
    alternatives,
    agent,
    grounds
});
fields!(Decision {
    about,
    verdict,
    agent,
    decided_on,
    grounds
});
kinds!(Verdict { 1 Adopt, 2 Reject, 3 Withdraw, });
kinds!(Claim {
    1 Statement(statement),
    2 Rule(rule),
    3 Single(property: name),
    4 Distinct(things),
    5 Disjoint(contexts),
    6 Complete { subject, property: name, value },
});
fields!(Rule {
    subject,
    property: name,
    value,
    denied,
    within,
    conditions
});
kinds!(Condition {
    1 Stated { subject, property: name, value, denied, within },
    2 Compared(left, comparison, right),
    3 Named(result: name, value),
    4 Count { result: name, counted, of },
    5 Sum { result: name, item, property: name, within, of },
});
kinds!(Comparison {
    1 Less, 2 AtMost, 3 Equal, 4 Different, 5 AtLeast, 6 Greater,
});
kinds!(Expression {
    1 Term(term),
    2 Apply(function, arguments),
    3 InUnit(number, unit),
});
kinds!(Function {
    1 Add, 2 Subtract, 3 Multiply, 4 Divide, 5 Span, 6 From, 7 Until, 8 Or,
});
kinds!(Term { 1 Fixed(value), 2 Variable(variable: name), });
kinds!(Value {
    1 Text(text),
    2 Thing(thing),
    3 Quantity { number, unit },
    4 Dates { possible, style },
    5 Absent(reason),
} only answers contain Value::Days { .. } | Value::Unknown);
fields!(Interval { low, high });
fields!(Span { first, last });
fields!(Label { year, month, day });
kinds!(Absence {
    1 Destroyed, 2 NotRecorded, 3 Illegible, 4 NotApplicable, 5 NotFound,
});
