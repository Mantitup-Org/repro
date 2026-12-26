//! Everything that depends on the TypeScript compiler.

mod check;
mod compiler;
mod diagnostic;
mod lines;
mod server;

pub use check::failure;
pub use compiler::Compiler;
pub use diagnostic::Diagnostic;
pub use server::Server;

use crate::outline;

/// The pieces of code that no parser could read, from its lines and brackets.
pub fn outline_lines(text: &[u8]) -> outline::Outline {
    lines::outline(text)
}
