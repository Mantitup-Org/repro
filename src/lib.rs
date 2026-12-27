//! Shrink a project while it keeps reporting the same error.
//!
//! [`project`] reads the original and keeps a disposable copy, [`typescript`]
//! and [`python`] hold what depends on a language, [`shrink`] searches for a
//! smaller version and [`export`] writes the result and replays it.
//! [`reduce`] is the search itself and knows nothing about languages.

pub mod export;
pub mod http;
pub mod json;
pub mod oracle;
pub mod outline;
pub mod project;
pub mod python;
mod reduce;
pub mod runner;
pub mod shrink;
mod terminal;
pub mod typescript;

pub use reduce::{reduce, reduce_batched};
