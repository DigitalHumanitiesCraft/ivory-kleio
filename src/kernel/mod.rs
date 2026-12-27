//! The general model: what is transmitted, what is claimed about the past, who
//! derives the claim from what, in which context, and how such claims depend on,
//! exclude or replace each other.

mod model;
mod state;
mod store;
mod view;

pub use model::*;
pub use state::{Invalid, State};
pub use store::{Commit, Store, StoreError};
pub use view::{Claim, Finding, Perspective, Support, Unusable, View, group};
