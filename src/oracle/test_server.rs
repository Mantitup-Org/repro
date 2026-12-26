//! A test runner kept loaded in one copy of the project: Vitest, pytest or
//! unittest.
//!
//! Starting Vitest or pytest costs about a second; running one test again in
//! a loaded one takes a fraction of that. Like the compiler server, its answers are
//! provisional: each round's result is checked again with a fresh run.

use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use super::failure::Check;
use super::test_runner::{Runner, Selected, TestRunner};
use super::{REPORT, command};
use crate::python::Python;
use crate::runner::{Limits, Session};

const SCRIPT: &str = include_str!("vitest_server.mjs");
/// The script's status for "this runner cannot be kept loaded".
const UNSUPPORTED: i32 = 64;
/// Failures in a row before the server is no longer asked.
const MAX_FAILURES: usize = 3;

pub struct TestServer {
    runner: TestRunner,
    dir: PathBuf,
    root: PathBuf,
    session: Session,
    can_check: bool,
    failures: usize,
}

impl TestServer {
    /// A server for the selected test, if the runner supports one. It starts
    /// on first use.
    pub(super) fn new(
        runner: &TestRunner,
        only: &Selected,
        (dir, root): (&Path, &Path),
        python: Option<&Arc<Python>>,
        env: &[String],
        limits: Limits,
    ) -> Option<Self> {
        let (dir_owned, env) = (dir.to_owned(), env.to_vec());
        let report = dir.join(REPORT);
        let make: Box<dyn Fn() -> Command + Send> = match python {
            Some(python) if runner.runner.is_python() => {
                let python = python.clone();
                let args = runner.args(&report, Some(only));
                Box::new(move || {
                    let mut tests = python.tests(&dir_owned, &env);
                    tests.arg("serve").args(&args);
                    tests
                })
            }
            _ if runner.runner == Runner::Vitest => {
                let args = [
                    report.to_string_lossy().into_owned(),
                    only.file.clone(),
                    runner.pattern(only),
                ];
                Box::new(move || {
                    let mut node = command::tool("node", &env);
                    node.args(["--input-type=module", "--eval", SCRIPT, "--"])
                        .args(&args)
                        .current_dir(&dir_owned);
                    node
                })
            }
            _ => return None,
        };
        let session = Session::new(make, limits);
        Some(Self {
            runner: runner.clone(),
            dir: dir.to_owned(),
            root: root.to_owned(),
            session,
            can_check: true,
            failures: 0,
        })
    }

    pub fn stop_checking(&mut self) {
        self.can_check = false;
    }

    /// The failures a fresh run would report, or `None` without an answer.
    pub fn check(&mut self) -> io::Result<Option<Check>> {
        if !self.can_check || self.failures >= MAX_FAILURES {
            return Ok(None);
        }
        let report = self.dir.join(REPORT);
        let _ = std::fs::remove_file(&report);
        match self.session.request("run")? {
            Ok((UNSUPPORTED, _)) => {
                self.can_check = false;
                Ok(None)
            }
            Ok((0, errors)) => {
                let dirs = [self.dir.as_path(), self.root.as_path()];
                let errors = command::clean(&errors, &dirs);
                match self.runner.read_report(&report, &errors, &dirs) {
                    Check::Report(found) => {
                        self.failures = 0;
                        Ok(Some(Check::Report(found)))
                    }
                    Check::Inconclusive(_) => {
                        self.failures += 1;
                        Ok(None)
                    }
                }
            }
            _ => {
                self.failures += 1;
                Ok(None)
            }
        }
    }
}
