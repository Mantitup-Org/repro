//! Reproduce the failure from an exported folder in a clean directory.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

use crate::oracle::{Check, Failure, Oracle, Verdict};
use crate::project::{Files, PackageGraph, PackageManager, Workspace};
use crate::runner::{self, Limits};

const INSTALL_SECONDS: u64 = 600;

/// npm reads its cache location and registry settings from the home folder.
const NPM_ENVIRONMENT: &[&str] = &["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"];

/// Where the clean directory gets its dependencies.
#[derive(Clone, Copy, Debug)]
pub enum Packages<'a> {
    /// Reuse the original project's packages from these directories. With a
    /// graph, only the packages the exported `package.json` needs are shown.
    Linked(&'a [String], Option<&'a Arc<PackageGraph>>),
    /// Run `npm ci` using only the exported manifest and lockfile.
    Installed,
    /// Make a new virtual environment and give these words to `pip install`.
    Environment(&'a [String]),
}

pub enum Replay {
    /// The failures reported by the clean directory.
    Verified(Vec<Failure>),
    Unverified(String),
}

/// Read the exported files back from disk and check them twice.
pub fn replay<'a>(
    oracle: &Oracle,
    out: &Path,
    names: impl Iterator<Item = &'a String>,
    packages: Packages,
    target: &Failure,
    known: &[Failure],
) -> io::Result<Replay> {
    let files = names
        .map(|name| Ok((name.clone(), fs::read(out.join(name))?.into())))
        .collect::<io::Result<Files>>()?;
    let mut clean = Workspace::new(&files)?;
    let mut python = oracle.python.clone();
    match packages {
        Packages::Linked(dirs, graph) => {
            clean.link_packages(&oracle.compiler, dirs)?;
            if let Some(graph) = graph {
                clean.use_packages(graph.clone())?;
            }
        }
        Packages::Installed => {
            if let Err(reason) = install(clean.path())? {
                return Ok(Replay::Unverified(format!("npm ci failed: {reason}")));
            }
        }
        Packages::Environment(installs) => {
            if let Some(original) = &oracle.python {
                let root = &oracle.compiler.root;
                let limits = Limits::seconds(INSTALL_SECONDS);
                match original.install(clean.path(), root, installs, limits)? {
                    Ok(new) => python = Some(Arc::new(new)),
                    Err(reason) => return Ok(Replay::Unverified(reason)),
                }
            }
        }
    }
    let mut found = Vec::new();
    for _ in 0..2 {
        let check = oracle.check_with(clean.path(), python.as_deref())?;
        match (oracle.judge(&check, target, known), check) {
            (Verdict::Match, Check::Report(report)) => found = report,
            (Verdict::Inconclusive(reason), _) => return Ok(Replay::Unverified(reason)),
            _ => {
                return Ok(Replay::Unverified(
                    "The clean directory reported a different result.".to_owned(),
                ));
            }
        }
    }
    Ok(Replay::Verified(found))
}

fn install(dir: &Path) -> io::Result<Result<(), String>> {
    let mut words = PackageManager::Npm.install_command().split(' ');
    let npm = words.next().unwrap_or_default();
    let program = if cfg!(windows) { "npm.cmd" } else { npm };
    let mut command = runner::command(program, NPM_ENVIRONMENT);
    command.args(words).current_dir(dir);
    let outcome = runner::run(&mut command, Limits::seconds(INSTALL_SECONDS))?;
    Ok(outcome.success().map(drop))
}
