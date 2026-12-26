//! Local checks shared by Git history and package rollback experiments.
mod history;
mod packages;

use std::io;
use std::path::Path;

use repro::oracle::{Check, Failure, Kind, LOGGED};
use repro::project::{Workspace, canonical};
use repro::runner::{self, Limits};

use super::args::{Investigation, ReduceOptions, Source};
use super::reduce;
use super::ui::Ui;

pub fn run(options: &Investigation, ui: &Ui) -> io::Result<()> {
    let check = &options.check;
    let root = canonical(&check.project)?;
    match &options.source {
        Source::History { good, bad } => history::search(&root, good, bad, check, ui),
        Source::Dependencies(previous) => packages::search(&root, previous, check, ui),
    }
}

// Each candidate must produce a stable report, including passing controls. The
// original in `root` says which Python runs it.
fn observe(
    (work, root): (&Workspace, &Path),
    check: &ReduceOptions,
    target: Option<&Failure>,
) -> io::Result<Vec<Failure>> {
    let mut local = check.clone();
    local.project = work.path().to_owned();
    let oracle = reduce::open_project(&local, root)?;
    let once = || match oracle.check(work.path())? {
        Check::Report(mut found) => {
            // Without the wrong output, an error the command also prints
            // does not say that the revision is bad.
            found.retain(|f| f.label != LOGGED);
            if found.is_empty()
                && let (Kind::Test { runner, .. }, Some(test)) = (&oracle.kind, target)
                && !runner.confirmed_pass(work.path(), test)?
            {
                return Err(io::Error::other(
                    "The selected test is missing or did not pass.",
                ));
            }
            Ok(found)
        }
        Check::Inconclusive(reason) => {
            Err(io::Error::other(format!("Inconclusive check: {reason}")))
        }
    };
    let first = once()?;
    if first != once()? {
        return Err(io::Error::other(
            "Two checks disagree. Cannot classify this candidate.",
        ));
    }
    Ok(first)
}

fn fails(report: &[Failure], target: &Failure) -> io::Result<bool> {
    if report.is_empty() {
        return Ok(false);
    }
    if report.iter().any(|f| f.same(target)) {
        return Ok(true);
    }
    Err(io::Error::other(format!(
        "Different failure, cannot infer a pass: {}",
        report[0]
    )))
}

fn npm(work: &Workspace, action: &str, check: &ReduceOptions) -> io::Result<()> {
    let program = if cfg!(windows) { "npm.cmd" } else { "npm" };
    let mut cmd = runner::command(program, &["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"]);
    cmd.current_dir(work.path())
        .args([action, "--ignore-scripts", "--no-audit", "--no-fund"]);
    if !check.settings.install {
        cmd.arg("--offline");
    }
    let outcome = runner::run(&mut cmd, Limits::seconds(check.settings.timeout))?;
    outcome
        .success()
        .map_err(|why| io::Error::other(format!("npm {action} failed: {why}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_different_error_is_neither_a_pass_nor_the_regression() {
        let failure = |key: &str| Failure {
            key: key.to_owned(),
            label: key.to_owned(),
            file: None,
            text: key.to_owned(),
        };
        let target = failure("original");
        assert!(fails(&[failure("other")], &target).is_err());
        assert!(!fails(&[], &target).unwrap());
        assert!(fails(&[failure("original")], &target).unwrap());
    }
}
