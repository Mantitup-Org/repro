//! Everything that depends on the TypeScript compiler.

mod check;
mod compiler;
mod diagnostic;
mod lines;
mod outline;
mod server;

pub use check::failure;
pub use compiler::Compiler;
pub use diagnostic::Diagnostic;
pub use outline::{Edit, Import, Outline, Pass};
pub use server::Server;
