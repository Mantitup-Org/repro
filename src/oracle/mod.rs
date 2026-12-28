//! Decide whether a copy of the project still shows the bug.
//!
//! Each kind of bug has its own way to run the project and read the result,
//! and all of them report a list of [`Failure`]s. The search only compares
//! those.

pub mod api;
mod build;
mod command;
mod detect;
mod failure;
mod output;
mod runtime;
mod test_runner;
mod test_server;
mod traceback;

use std::io;
use std::path::Path;
use std::sync::Arc;

use api::{Expected, Recording, Request, Script, Traffic};
pub(crate) use command::tool;
pub use command::{clean, shell, use_packages};
pub use detect::{Plan, detect};
pub use failure::{Check, Failure, Verdict};
pub use output::LOGGED;
pub use test_runner::{Runner, Selected, TestRunner};
pub use test_server::TestServer;

use crate::project::Files;
use crate::python::{self, Python};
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
    /// Wrong text in the output of a command.
    Output { line: String, wrong: String },
    /// A wrong answer to a request that a command sends.
    Request { line: String, request: Request },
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
    /// Set if the check runs Python.
    pub python: Option<Arc<Python>>,
    /// More environment variables the user allowed through.
    env: Vec<String>,
    /// API answers given to the command. Without them it uses the network.
    recording: Option<Arc<Recording>>,
}

impl Oracle {
    pub fn new(
        compiler: Compiler,
        kind: Kind,
        python: Option<Arc<Python>>,
        env: Vec<String>,
    ) -> Self {
        Self {
            compiler,
            kind,
            python,
            env,
            recording: None,
        }
    }

    /// Run the command in `dir` once with the real network. From now on, it
    /// gets the same API answers again.
    pub fn record(&mut self, dir: &Path) -> io::Result<Arc<Recording>> {
        let line = self.command_line();
        let mut shell = command::shell(&line, dir, &self.env);
        api::attach(&mut shell, dir, self.script(), true);
        match runner::run(&mut shell, self.compiler.limits)? {
            Outcome::Finished { .. } => {}
            stopped => return Err(io::Error::other(stopped.describe())),
        }
        let recording = Arc::new(Recording::read(dir, &line)?);
        self.recording = Some(recording.clone());
        Ok(recording)
    }

    /// Use answers that were saved earlier instead of recording them now.
    pub fn use_recording(&mut self, recording: Recording) {
        self.recording = Some(Arc::new(recording));
    }

    /// Gives saved answers to the language of the command.
    pub fn script(&self) -> &'static Script {
        match self.python {
            Some(_) => &api::PYTHON,
            None => &api::NODE,
        }
    }

    pub fn has_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Whether another API's answers are part of the recording. A command
    /// can also ask only its own server.
    pub fn has_answers(&self) -> bool {
        self.recording
            .as_ref()
            .is_some_and(|recording| !recording.exchanges.is_empty())
    }

    pub fn is_typescript(&self) -> bool {
        matches!(self.kind, Kind::TypeScript)
    }

    /// Whether the failure says nothing about its cause. The same wrong
    /// output can then come from code that is only missing something.
    pub fn is_quiet(&self, target: Option<&Failure>) -> bool {
        match &self.kind {
            Kind::Output { .. } => true,
            // An assertion shows a wrong value, and not where it comes from.
            Kind::Test { .. } if target.is_some_and(Failure::is_assertion) => true,
            // A Python function that lost its `return` gives `None`, the most
            // common value in errors.
            Kind::Run(_) | Kind::Test { .. } => {
                self.python.is_some() && target.is_some_and(|target| target.text.contains("None"))
            }
            // Only an error of the app comes with a cause.
            Kind::Request { request, .. }
                if !matches!(request.expected, Expected::Status(500..)) =>
            {
                true
            }
            Kind::Request { .. } => {
                self.python.is_some() && target.is_some_and(|target| target.text.contains("None"))
            }
            _ => false,
        }
    }

    /// The field of an answer that has a wrong value.
    pub fn wrong_field(&self) -> Option<&str> {
        match &self.kind {
            Kind::Request { request, .. } => match &request.expected {
                Expected::Empty(path) | Expected::Field { path, .. } => Some(path),
                Expected::Status(_) | Expected::NotJson => None,
            },
            _ => None,
        }
    }

    /// Check the copy of the project in `dir`.
    pub fn check(&self, dir: &Path) -> io::Result<Check> {
        self.check_with(dir, self.python.as_deref())
    }

    /// `check` with another Python, such as a new virtual environment.
    pub fn check_with(&self, dir: &Path, python: Option<&Python>) -> io::Result<Check> {
        let check = self.run(dir, python)?;
        Ok(match python.and_then(|python| python.left_copy(dir)) {
            Some(reason) => Check::Inconclusive(reason),
            None => check,
        })
    }

    fn run(&self, dir: &Path, python: Option<&Python>) -> io::Result<Check> {
        let dirs = [dir, self.compiler.root.as_path()];
        let line = match &self.kind {
            Kind::TypeScript => return self.compiler.check(dir),
            Kind::Test { runner, only } => {
                let report = dir.join(REPORT);
                let _ = std::fs::remove_file(&report);
                let mut tests = match python.filter(|_| runner.runner.is_python()) {
                    Some(python) => python.tests(dir, &self.env),
                    None => command::tool("node", &self.env),
                };
                tests
                    .args(runner.args(&report, only.as_ref()))
                    .current_dir(dir);
                let outcome = runner::run(&mut tests, self.compiler.limits)?;
                return Ok(match outcome {
                    Outcome::Finished { stderr, .. } => {
                        runner.read_report(&report, &command::clean(&stderr, &dirs), &dirs)
                    }
                    stopped => Check::Inconclusive(stopped.describe()),
                });
            }
            Kind::Run(line)
            | Kind::Build(line)
            | Kind::Output { line, .. }
            | Kind::Request { line, .. } => line,
        };
        let mut shell = command::shell(line, dir, &self.env);
        if self.recording.is_some() {
            command::use_packages(&mut shell, dir);
        }
        if let Some(python) = python {
            python.prepare(&mut shell, dir, &self.env);
        }
        if self.recording.is_some() {
            api::attach(&mut shell, dir, self.script(), false);
        }
        let (code, stdout, stderr) = match runner::run(&mut shell, self.compiler.limits)? {
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => (code, stdout, stderr),
            stopped => return Ok(Check::Inconclusive(stopped.describe())),
        };
        let traffic = match &self.recording {
            Some(recording) => Some(Traffic::read(dir, recording)?),
            None => None,
        };
        let output = || command::clean(&format!("{stdout}\n{stderr}"), &dirs);
        let mut check = match &self.kind {
            Kind::Run(_) => runtime::read(code, &command::clean(&stderr, &dirs)),
            Kind::Output { wrong, .. } => output::read(code, &output(), wrong),
            Kind::Request { request, .. } => {
                let mut found = traffic
                    .as_ref()
                    .map_or(Vec::new(), |traffic| traffic.failures(request));
                found.extend(output::others(code, &output()));
                Check::Report(found)
            }
            _ => build::read(code, &output()),
        };
        if let (Check::Report(found), Some(traffic)) = (&mut check, &traffic) {
            found.extend(traffic.missed());
        }
        Ok(check)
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
        let python = self.python.as_ref();
        TestServer::new(runner, only, dirs, python, &self.env, self.compiler.limits)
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
                roots: target
                    .file
                    .iter()
                    .cloned()
                    .chain(self.fixtures(target, sources))
                    .collect(),
                merge_into: target.file.clone(),
            },
            // The files the command names, such as `src/index.js`.
            Kind::Run(line) | Kind::Output { line, .. } | Kind::Request { line, .. } => {
                let words: Vec<String> = line
                    .split_whitespace()
                    .map(|word| word.trim_matches(['"', '\'']).replace('\\', "/"))
                    .map(|word| word.trim_start_matches("./").to_owned())
                    .collect();
                let mut roots: Vec<String> = words
                    .iter()
                    .filter(|word| sources.contains_key(*word))
                    .cloned()
                    .collect();
                // `python -m shop.report`
                if self.python.is_some()
                    && let Some(at) = words.iter().position(|word| word == "-m")
                    && let Some(module) = words.get(at + 1)
                {
                    roots.extend(python::module_file(module, sources));
                }
                // `uvicorn shop.main:app` and `flask --app shop run`
                if self.python.is_some() {
                    let app = words.iter().enumerate().filter_map(|(i, word)| {
                        let named = i > 0 && ["--app", "-A"].contains(&words[i - 1].as_str());
                        let module = word.trim_start_matches("--app=");
                        let (module, _) = match module.split_once(':') {
                            Some(parts) => parts,
                            None if named || module != word => (module, ""),
                            None => return None,
                        };
                        python::module_file(module, sources)
                    });
                    roots.extend(app);
                }
                Focus {
                    merge_into: roots.first().cloned(),
                    roots,
                }
            }
            // Type checkers and linters start each line with the file.
            Kind::Build(_) if self.python.is_some() => {
                let file = target.text.split(':').next().unwrap_or_default();
                let file = file.replace('\\', "/");
                let file = Some(file).filter(|file| sources.contains_key(file));
                Focus {
                    roots: file.iter().cloned().collect(),
                    merge_into: file,
                }
            }
            Kind::Build(_) => Focus {
                roots: Vec::new(),
                merge_into: None,
            },
        }
    }

    /// pytest loads every `conftest.py` above a test without an import.
    fn fixtures(&self, target: &Failure, sources: &Files) -> Vec<String> {
        let Some(file) = target.file.as_ref().filter(|_| self.python.is_some()) else {
            return Vec::new();
        };
        sources
            .keys()
            .filter(|name| {
                name.strip_suffix("conftest.py")
                    .is_some_and(|folder| file.starts_with(folder))
            })
            .cloned()
            .collect()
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
                None if runner.runner.is_python() => {
                    format!("python -m {}", runner.runner.package())
                }
                None => format!("npx {}", runner.runner.package()),
            },
            _ if self.has_recording() => self.script().command.to_owned(),
            Kind::Run(line)
            | Kind::Build(line)
            | Kind::Output { line, .. }
            | Kind::Request { line, .. } => line.clone(),
        }
    }

    /// Packages the check itself needs. They are never removed.
    pub fn tool_packages(&self) -> Vec<&'static str> {
        match &self.kind {
            Kind::TypeScript => vec!["typescript"],
            Kind::Test { runner, .. } => vec![runner.runner.package()],
            Kind::Build(line) if self.python.is_some() => ["mypy", "pyright", "ruff"]
                .into_iter()
                .filter(|tool| line.split_whitespace().any(|word| word == *tool))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// For example "a TypeScript error" or "a failing test".
    pub fn describe(&self) -> &'static str {
        match self.kind {
            Kind::TypeScript => "TypeScript error",
            Kind::Run(_) => "uncaught error",
            Kind::Output { .. } => "wrong output",
            Kind::Request { .. } => "wrong API answer",
            Kind::Test { .. } => "failing test",
            Kind::Build(_) => "build error",
        }
    }
}
