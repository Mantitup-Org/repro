//! Talk to the TypeScript compiler installed in a project.

use std::io;
use std::path::{Path, PathBuf};

use super::check::Check;
use crate::runner::{self, Limits, Outcome};

const HELPER: &str = include_str!("helper.mjs");

pub struct Compiler {
    /// Project-relative path of the configuration file.
    pub config: String,
    pub limits: Limits,
    /// The original project. Its path is removed from compiler messages.
    pub root: PathBuf,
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
    /// Type-check the project in `dir`.
    pub fn check(&self, dir: &Path) -> io::Result<Check> {
        let args = ["--noEmit", "--pretty", "false", "-p", &self.config];
        Ok(match self.tsc(dir, &args)? {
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
        let outcome = self.helper("configs", &self.root, &config)?;
        let stdout = outcome
            .success()
            .map_err(|reason| io::Error::other(format!("Cannot read {}: {reason}", self.config)))?;
        Ok(stdout.lines().map(PathBuf::from).collect())
    }

    /// The statements and type members in `file`. `Err` explains why the file
    /// could not be parsed, which only means its code is left as it is.
    pub fn outline(&self, dir: &Path, file: &str) -> io::Result<Result<Vec<Span>, String>> {
        let outcome = self.helper("outline", dir, &dir.join(file))?;
        Ok(outcome.success().and_then(|stdout| {
            stdout
                .lines()
                .map(|line| parse_span(line).ok_or_else(|| format!("Unexpected outline: {line}")))
                .collect()
        }))
    }

    /// Make the packages in `from` available in the new directory `to`.
    pub fn link_packages(&self, from: &Path, to: &Path) -> io::Result<()> {
        let outcome = self.helper("link", from, to)?;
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

    fn helper(&self, task: &str, root: &Path, argument: &Path) -> io::Result<Outcome> {
        let mut node = runner::command("node", &[]);
        node.args(["--input-type=module", "--eval", HELPER, "--", task])
            .args([root, argument]);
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
