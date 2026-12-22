//! Decide whether a copy of the project still shows the bug.
//!
//! Each kind of bug has its own way to run the project and read the result,
//! and all of them report a list of [`Failure`]s. The search only compares
//! those.

mod build;
mod command;
mod detect;
mod failure;
mod runtime;
mod test_runner;
mod test_server;

use std::io;
use std::path::Path;

pub use detect::{Plan, detect};
pub use failure::{Check, Failure, Verdict};
pub use test_runner::{Runner, Selected, TestRunner};
pub use test_server::TestServer;

use crate::project::Files;
use crate::runner::{self, Outcome};
use crate::typescript::Compiler;

/// Where the report of a test run is written, inside the copy.
const REPORT: &str = ".repro-report.json";

#[derive(Clone)]
pub enum Kind {
    /// A TypeScript compiler error.
    TypeScript,
    /// An uncaught error from a command, such as `node src/index.js`.
    Run(String),
    /// A failing test. `only` narrows runs to the chosen test.
    Test {
        runner: TestRunner,
        only: Option<Selected>,
    },
    /// A failing build command, such as `npm run build`.
    Build(String),
}

/// Where the search should start for one target.
pub struct Focus {
    /// Files whose imports lead to everything the failure needs.
    pub roots: Vec<String>,
    /// The file the rest of the code may be moved into.
    pub merge_into: Option<String>,
}

pub struct Oracle {
    /// Runs TypeScript checks, and parses and links files for every kind.
    pub compiler: Compiler,
    pub kind: Kind,
    /// More environment variables the user allowed through.
    env: Vec<String>,
}

impl Oracle {
    pub fn new(compiler: Compiler, kind: Kind, env: Vec<String>) -> Self {
        Self {
            compiler,
            kind,
            env,
        }
    }

    pub fn is_typescript(&self) -> bool {
        matches!(self.kind, Kind::TypeScript)
    }

    /// Check the copy of the project in `dir`.
    pub fn check(&self, dir: &Path) -> io::Result<Check> {
        let dirs = [dir, self.compiler.root.as_path()];
        let line = match &self.kind {
            Kind::TypeScript => return self.compiler.check(dir),
            Kind::Test { runner, only } => {
                let report = dir.join(REPORT);
                let _ = std::fs::remove_file(&report);
                let mut node = command::tool("node", &self.env);
                node.args(runner.args(&report, only.as_ref()))
                    .current_dir(dir);
                let outcome = runner::run(&mut node, self.compiler.limits)?;
                return Ok(match outcome {
                    Outcome::Finished { stderr, .. } => {
                        runner.read_report(&report, &command::clean(&stderr, &dirs), &dirs)
                    }
                    stopped => Check::Inconclusive(stopped.describe()),
                });
            }
            Kind::Run(line) | Kind::Build(line) => line,
        };
        let mut shell = command::shell(line, dir, &self.env);
        Ok(match runner::run(&mut shell, self.compiler.limits)? {
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => match &self.kind {
                Kind::Run(_) => runtime::read(code, &command::clean(&stderr, &dirs)),
                _ => build::read(code, &command::clean(&format!("{stdout}\n{stderr}"), &dirs)),
            },
            stopped => Check::Inconclusive(stopped.describe()),
        })
    }

    /// A test runner that stays loaded in `dir`, for the selected test.
    pub fn test_server(&self, dir: &Path) -> Option<TestServer> {
        let Kind::Test {
            runner,
            only: Some(only),
        } = &self.kind
        else {
            return None;
        };
        let dirs = (dir, self.compiler.root.as_path());
        TestServer::new(runner, only, dirs, &self.env, self.compiler.limits)
    }

    pub fn judge(&self, check: &Check, target: &Failure, known: &[Failure]) -> Verdict {
        // Builds usually stop at their first error, and their summary lines
        // change with every candidate, so only the target has to stay.
        let allow_new = matches!(self.kind, Kind::Build(_));
        check.judge(target, known, allow_new)
    }

    /// From now on, run only the chosen test.
    pub fn select(&mut self, target: &Failure) {
        if let Kind::Test { only, .. } = &mut self.kind {
            *only = Some(Selected {
                file: target.file.clone().unwrap_or_default(),
                // A file that cannot load has no test to name.
                name: match target.label.as_str() {
                    test_runner::FILE => String::new(),
                    name => name.to_owned(),
                },
            });
        }
    }

    pub fn focus(&self, target: &Failure, sources: &Files) -> Focus {
        match &self.kind {
            Kind::TypeScript | Kind::Test { .. } => Focus {
                roots: target.file.iter().cloned().collect(),
                merge_into: target.file.clone(),
            },
            // The files the command names, such as `src/index.js`.
            Kind::Run(line) => {
                let roots: Vec<String> = line
                    .split_whitespace()
                    .map(|word| word.trim_matches(['"', '\'']).replace('\\', "/"))
                    .map(|word| word.trim_start_matches("./").to_owned())
                    .filter(|word| sources.contains_key(word))
                    .collect();
                Focus {
                    merge_into: roots.first().cloned(),
                    roots,
                }
            }
            Kind::Build(_) => Focus {
                roots: Vec::new(),
                merge_into: None,
            },
        }
    }

    /// The command that shows the failure, as people type it.
    pub fn command_line(&self) -> String {
        match &self.kind {
            Kind::TypeScript => {
                let args: Vec<String> = self
                    .compiler
                    .check_args()
                    .iter()
                    .map(|arg| match arg.contains(' ') {
                        true => format!("\"{arg}\""),
                        false => (*arg).to_owned(),
                    })
                    .collect();
                format!("npx tsc {}", args.join(" "))
            }
            Kind::Test { runner, only } => match only {
                Some(only) => runner.command_line(only),
                None => format!("npx {}", runner.runner.package()),
            },
            Kind::Run(line) | Kind::Build(line) => line.clone(),
        }
    }

    /// Packages the check itself needs. They are never removed.
    pub fn tool_packages(&self) -> Vec<&'static str> {
        match &self.kind {
            Kind::TypeScript => vec!["typescript"],
            Kind::Test { runner, .. } => vec![runner.runner.package()],
            Kind::Run(_) | Kind::Build(_) => Vec::new(),
        }
    }

    /// For example "a TypeScript error" or "a failing test".
    pub fn describe(&self) -> &'static str {
        match self.kind {
            Kind::TypeScript => "TypeScript error",
            Kind::Run(_) => "uncaught error",
            Kind::Test { .. } => "failing test",
            Kind::Build(_) => "build error",
        }
    }
}
