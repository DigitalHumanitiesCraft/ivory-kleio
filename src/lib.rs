#![forbid(unsafe_code)]

//! A prototype database for historical information.
//!
//! [`record`] defines what is stored: traces, statements, interpretations,
//! contexts and the relations between interpretations. [`state`] checks the
//! records and [`store`] keeps them, in a file of our own that [`log`] writes and in
//! the form that [`codec`] gives them. [`view`] decides
//! which interpretations count for whom. [`index`] finds records without reading
//! all of them. [`answer`] draws conclusions with the
//! rules people have recorded, separately for every combination of alternatives
//! that can hold together. [`text`] is the notation for records and questions.
//!
//! [`temporal`] is an earlier, separately versioned experiment, re-exported here
//! so that its contract stays intact.

// The random collections of the tests are also used inside the crate.
#[cfg(test)]
extern crate self as ivory_kleio;

pub mod answer;
pub mod calendar;
pub mod codec;
pub mod evaluate;
pub mod evidence;
pub mod extent;
pub mod index;
pub mod log;
pub mod record;
pub mod revision;
pub mod script;
mod select;
pub mod session;
pub mod state;
pub mod store;
pub mod temporal;
pub mod text;
pub mod value;
pub mod view;

pub use temporal::*;
