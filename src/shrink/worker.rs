//! One workspace, and the compiler or test runner that may stay loaded in it.

use std::io;

use crate::oracle::{Check, Failure, Oracle, TestServer, Verdict};
use crate::project::{Files, Workspace};
use crate::typescript::Server;

pub struct Worker<'a> {
    // Declared first so they stop before their working directory is deleted.
    pub tests: Option<TestServer>,
    pub server: Option<Server<'a>>,
    pub workspace: Workspace,
}

/// What one trial found.
pub struct Judged {
    pub accepted: bool,
    /// The compiler timed out or crashed.
    pub inconclusive: bool,
    /// Only the server checked it. `Trials::confirm` checks again for real.
    pub provisional: bool,
}

impl Worker<'_> {
    /// Ask the server if it checks, otherwise run the real check.
    pub fn judge(
        &mut self,
        oracle: &Oracle,
        sources: &Files,
        target: &Failure,
        known: &[Failure],
    ) -> io::Result<Judged> {
        self.workspace.set_sources(sources)?;
        let check = match self.quick_check(oracle)? {
            Some(check) => (check, true),
            None => (oracle.check(self.workspace.path())?, false),
        };
        let verdict = oracle.judge(&check.0, target, known);
        Ok(Judged {
            accepted: matches!(verdict, Verdict::Match),
            inconclusive: matches!(verdict, Verdict::Inconclusive(_)),
            provisional: check.1,
        })
    }

    /// A loaded compiler's or test runner's answer, if one is available.
    pub fn quick_check(&mut self, oracle: &Oracle) -> io::Result<Option<Check>> {
        if oracle.is_typescript()
            && let Some(server) = &mut self.server
        {
            return server.check();
        }
        match &mut self.tests {
            Some(tests) => tests.check(),
            None => Ok(None),
        }
    }
}
