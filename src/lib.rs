#![forbid(unsafe_code)]

//! A prototype database for historical information.
//!
//! [`record`] defines what is stored: traces, statements, interpretations,
//! contexts and the relations between interpretations. [`store`] keeps the
//! records in an append-only file and [`state`] checks them. [`view`] decides
//! which interpretations count for whom. [`answer`] draws conclusions with the
//! rules people have recorded, separately for every combination of alternatives
//! that can hold together. [`text`] is the notation for records and questions.
//!
//! [`temporal`] is an earlier, separately versioned experiment, re-exported here
//! so that its contract stays intact.

pub mod answer;
pub mod calendar;
pub mod evaluate;
pub mod extent;
pub mod record;
pub mod script;
pub mod state;
pub mod store;
pub mod temporal;
pub mod text;
pub mod value;
pub mod view;

pub use temporal::*;
