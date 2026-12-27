#![forbid(unsafe_code)]

//! A prototype database kernel for historical information.
//!
//! [`kernel`] stores traces, statements, interpretations, contexts and the
//! relations between interpretations. It does not know what a date or an amount
//! is. [`values`] supplies such kinds of value and the operations on them.
//! [`cases`] holds the acceptance cases. [`temporal`] is the earlier, separately
//! versioned year experiment, re-exported here so that its contract stays intact.

pub mod cases;
pub mod kernel;
pub mod temporal;
pub mod values;

pub use temporal::*;
