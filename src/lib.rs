//! Shrink a TypeScript project while it keeps reporting the same error.
//!
//! [`project`] reads the original and keeps a disposable copy, [`typescript`]
//! runs the compiler, [`shrink`] searches for a smaller version and [`export`]
//! writes the result and replays it. [`reduce`] is the search itself and
//! knows nothing about TypeScript.

pub mod export;
pub mod json;
pub mod oracle;
pub mod project;
mod reduce;
pub mod runner;
pub mod shrink;
mod terminal;
pub mod typescript;

pub use reduce::{reduce, reduce_batched};
