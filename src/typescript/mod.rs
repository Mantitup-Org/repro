//! Everything that depends on the TypeScript compiler.

mod check;
mod compiler;
mod diagnostic;

pub use check::{Check, Verdict};
pub use compiler::{Compiler, Span};
pub use diagnostic::Diagnostic;
