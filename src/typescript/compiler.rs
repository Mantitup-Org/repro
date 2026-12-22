//! Talk to the TypeScript compiler installed in a project.

use std::io;
use std::path::{Path, PathBuf};

use super::check::Check;
use crate::runner::{self, Limits, Outcome};

const HELPER: &str = include_str!("helper.mjs");

/// Errors that only exist because `noUnusedLocals` or `noUnusedParameters` is on.
const UNUSED_CODES: &[&str] = &[
    "TS6133", "TS6138", "TS6192", "TS6196", "TS6198", "TS6199", "TS6205",
];

pub struct Compiler {
    /// Project-relative path of the configuration file.
    pub config: String,
    pub limits: Limits,
    /// The original project. Its path is removed from compiler messages.
    pub root: PathBuf,
    /// Deleting a usage leaves something unused. Unless that is the error being
    /// kept, those checks are off so they cannot block useful deletions.
    allow_unused: bool,
}

/// A removable piece of source code, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// How many other removable pieces contain this one.
    pub depth: usize,
    pub start: usize,
    pub end: usize,
}

impl Compiler {
    pub fn new(root: PathBuf, config: &str, target_code: &str, limits: Limits) -> Self {
        Self {
            config: config.to_owned(),
            limits,
            root,
            allow_unused: !UNUSED_CODES.contains(&target_code),
        }
    }

    /// The arguments of every check. Exports document the same ones.
    pub fn check_args(&self) -> Vec<&str> {
        let mut args = vec!["--noEmit", "--pretty", "false"];
        if self.allow_unused {
            args.extend(["--noUnusedLocals", "false", "--noUnusedParameters", "false"]);
        }
        args.extend(["-p", &self.config]);
        args
    }

    /// Type-check the project in `dir`.
    pub fn check(&self, dir: &Path) -> io::Result<Check> {
        Ok(match self.tsc(dir, &self.check_args())? {
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => Check::read(code, &self.hide_paths(dir, &stdout), &stderr),
            stopped => Check::Inconclusive(stopped.describe()),
        })
    }

    /// Absolute paths of every file in the program, including libraries.
    pub fn list_files(&self, dir: &Path) -> io::Result<Vec<String>> {
        let args = ["--listFilesOnly", "--pretty", "false", "-p", &self.config];
        let outcome = self.tsc(dir, &args)?;
        let stdout = outcome
            .success()
            .map_err(|reason| io::Error::other(format!("Cannot list project files: {reason}")))?;
        Ok(stdout
            .lines()
            .filter(|line| Path::new(line).is_absolute())
            .map(str::to_owned)
            .collect())
    }

    /// For example `5.9.3`.
    pub fn version(&self, dir: &Path) -> io::Result<String> {
        let outcome = self.tsc(dir, &["--version"])?;
        let stdout = outcome.success().map_err(|reason| {
            io::Error::other(format!("Cannot read the TypeScript version: {reason}"))
        })?;
        Ok(stdout.trim().trim_start_matches("Version ").to_owned())
    }

    /// The configuration file and the local ones it extends or references.
    pub fn config_files(&self) -> io::Result<Vec<PathBuf>> {
        let config = self.root.join(&self.config);
        let outcome = self.helper("configs", &self.root, &[config])?;
        let stdout = outcome
            .success()
            .map_err(|reason| io::Error::other(format!("Cannot read {}: {reason}", self.config)))?;
        Ok(stdout.lines().map(PathBuf::from).collect())
    }

    /// The statements and type members in `file`. `Err` explains why the file
    /// could not be parsed, which only means its code is left as it is.
    pub fn outline(&self, dir: &Path, file: &str) -> io::Result<Result<Vec<Span>, String>> {
        let outcome = self.helper("outline", dir, &[dir.join(file), dir.join(&self.config)])?;
        Ok(outcome.success().and_then(|stdout| {
            stdout
                .lines()
                .map(|line| parse_span(line).ok_or_else(|| format!("Unexpected outline: {line}")))
                .collect()
        }))
    }

    /// Make the packages in `from` available in the new directory `to`.
    pub fn link_packages(&self, from: &Path, to: &Path) -> io::Result<()> {
        let outcome = self.helper("link", from, &[to.to_owned()])?;
        outcome
            .success()
            .map(drop)
            .map_err(|reason| io::Error::other(format!("Cannot link installed packages: {reason}")))
    }

    fn tsc(&self, dir: &Path, args: &[&str]) -> io::Result<Outcome> {
        let mut node = runner::command("node", &[]);
        node.arg(dir.join("node_modules/typescript/bin/tsc"))
            .args(args)
            .current_dir(dir);
        runner::run(&mut node, self.limits)
    }

    fn helper(&self, task: &str, root: &Path, rest: &[PathBuf]) -> io::Result<Outcome> {
        let mut node = runner::command("node", &[]);
        node.args(["--input-type=module", "--eval", HELPER, "--", task])
            .arg(root)
            .args(rest);
        runner::run(&mut node, self.limits)
    }

    /// Messages can quote absolute paths. Make them independent of the folder.
    fn hide_paths(&self, dir: &Path, output: &str) -> String {
        [dir, &self.root]
            .iter()
            .fold(output.to_owned(), |text, dir| {
                let prefix = dir.to_string_lossy().replace('\\', "/");
                text.replace(&format!("{prefix}/"), "")
            })
    }
}

fn parse_span(line: &str) -> Option<Span> {
    let mut numbers = line.split(' ').map(|number| number.parse().ok());
    let span = Span {
        depth: numbers.next()??,
        start: numbers.next()??,
        end: numbers.next()??,
    };
    numbers.next().is_none().then_some(span)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unused_code_only_matters_when_it_is_the_target() {
        let has_override = |code: &str| {
            Compiler::new(PathBuf::new(), "tsconfig.json", code, Limits::seconds(1))
                .check_args()
                .contains(&"--noUnusedLocals")
        };
        assert!(has_override("TS2322"));
        assert!(!has_override("TS6133"));
    }
}
