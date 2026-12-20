//! Reproduce the error from an exported folder in a clean directory.

use std::fs;
use std::io;
use std::path::Path;

use crate::project::{Files, PackageManager, Workspace};
use crate::runner::{self, Limits};
use crate::typescript::{Check, Compiler, Diagnostic, Verdict};

const INSTALL_SECONDS: u64 = 600;

/// npm reads its cache location and registry settings from the home folder.
const NPM_ENVIRONMENT: &[&str] = &["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"];

/// Where the clean directory gets its dependencies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Packages<'a> {
    /// Reuse the original project's packages from these directories.
    Linked(&'a [String]),
    /// Run `npm ci` using only the exported manifest and lockfile.
    Installed,
}

pub enum Replay {
    /// The errors reported by the clean directory.
    Verified(Vec<Diagnostic>),
    Unverified(String),
}

/// Read the exported files back from disk and check them twice.
pub fn replay<'a>(
    compiler: &Compiler,
    out: &Path,
    names: impl Iterator<Item = &'a String>,
    packages: Packages,
    target: &Diagnostic,
    known: &[Diagnostic],
) -> io::Result<Replay> {
    let files = names
        .map(|name| Ok((name.clone(), fs::read(out.join(name))?.into())))
        .collect::<io::Result<Files>>()?;
    let clean = Workspace::new(&files)?;
    match packages {
        Packages::Linked(dirs) => clean.link_packages(compiler, dirs)?,
        Packages::Installed => {
            if let Err(reason) = install(clean.path())? {
                return Ok(Replay::Unverified(format!("npm ci failed: {reason}")));
            }
        }
    }
    let mut found = Vec::new();
    for _ in 0..2 {
        let check = compiler.check(clean.path())?;
        match (check.judge(target, known), check) {
            (Verdict::Match, Check::Report(report)) => found = report,
            (Verdict::Inconclusive(reason), _) => return Ok(Replay::Unverified(reason)),
            _ => {
                return Ok(Replay::Unverified(
                    "The clean directory reported different errors.".to_owned(),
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
