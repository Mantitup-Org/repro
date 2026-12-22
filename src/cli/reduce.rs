//! Reduce a TypeScript project to a small folder with the same error.

use std::fs;
use std::io;
use std::time::Duration;

use repro::export::{self, Packages, Readme, Replay, Versions};
use repro::project::{Files, PackageManager, Project, Workspace, canonical};
use repro::runner::{self, Limits};
use repro::shrink::{Trials, shrink};
use repro::typescript::{Check, Compiler, Diagnostic};

use super::args::ReduceOptions;

pub fn run(options: &ReduceOptions) -> io::Result<()> {
    let compiler = open_project(options)?;
    let out = export::check_destination(&options.out, &compiler.root)?;
    let versions = Versions {
        typescript: compiler.version(&compiler.root)?,
        node: node_version()?,
    };
    let project = Project::load(&compiler)?;
    for name in &project.withheld {
        repro::note!("Left out {name} because it may contain credentials.");
    }
    let manager = PackageManager::detect(&project.fixed);
    if options.install && manager != Some(PackageManager::Npm) {
        return Err(io::Error::other("--install needs an npm lockfile"));
    }

    let mut workspace = Workspace::new(&project.fixed)?;
    workspace.link_packages(&compiler, &project.package_dirs)?;
    workspace.set_sources(&project.sources)?;
    let known = baseline(&compiler, &workspace)?;
    let target = choose(&known, options)?;
    repro::note!("Keeping {target}");

    let time_limit = Duration::from_secs(options.time_limit);
    let mut trials = Trials::new(&compiler, &mut workspace, target, &known, time_limit);
    let sources = shrink(&mut trials, project.sources.clone())?;
    report(&project.sources, &sources, &trials);

    let mut files = project.fixed.clone();
    files.extend(sources);
    export::write(&out, &files)?;
    let packages = if options.install {
        Packages::Installed
    } else {
        Packages::Linked(&project.package_dirs)
    };
    let replay = export::replay(&compiler, &out, files.keys(), packages, target, &known)?;
    let (status, found) = match &replay {
        Replay::Verified(found) => (verified_status(options.install), found.as_slice()),
        Replay::Unverified(reason) => (format!("UNVERIFIED. {reason}"), known.as_slice()),
    };
    let readme = Readme {
        // The position has usually moved since the first run.
        target: found
            .iter()
            .find(|d| d.same_error(target))
            .unwrap_or(target),
        other_errors: found.iter().filter(|d| !d.same_error(target)).count(),
        check_args: &compiler.check_args(),
        versions: &versions,
        package_manager: manager,
        status: &status,
    };
    fs::write(out.join("README.md"), readme.to_string())?;

    repro::say!("{}", out.display());
    repro::note!("{status}");
    repro::note!("Review the folder for private code, names and URLs before you share it.");
    match replay {
        Replay::Verified(_) => Ok(()),
        Replay::Unverified(_) => Err(io::Error::other("The reproduction is unverified")),
    }
}

fn open_project(options: &ReduceOptions) -> io::Result<Compiler> {
    let root = canonical(&options.project).map_err(|err| {
        io::Error::other(format!("Cannot open {}: {err}", options.project.display()))
    })?;
    let required = [
        (options.config.as_str(), "Choose another with --project."),
        (
            "node_modules/typescript/bin/tsc",
            "Install the project's dependencies first.",
        ),
    ];
    for (name, hint) in required {
        if !root.join(name).is_file() {
            return Err(io::Error::other(format!(
                "Cannot find {name} in {}. {hint}",
                root.display()
            )));
        }
    }
    Ok(Compiler::new(
        root,
        &options.config,
        &options.diagnostic,
        Limits::seconds(options.timeout),
    ))
}

/// Two runs on unchanged code must agree before any result can be trusted.
fn baseline(compiler: &Compiler, workspace: &Workspace) -> io::Result<Vec<Diagnostic>> {
    let run = || match compiler.check(workspace.path())? {
        Check::Report(found) => Ok(found),
        Check::Inconclusive(reason) => Err(io::Error::other(format!(
            "Cannot check the project: {reason}"
        ))),
    };
    let (first, second) = (run()?, run()?);
    if first != second {
        return Err(io::Error::other(
            "Two compiler runs on the same code reported different errors",
        ));
    }
    Ok(first)
}

fn choose<'a>(known: &'a [Diagnostic], options: &ReduceOptions) -> io::Result<&'a Diagnostic> {
    let mut matches: Vec<&Diagnostic> = Vec::new();
    for found in known.iter().filter(|d| d.code == options.diagnostic) {
        if !matches.iter().any(|seen| seen.same_error(found)) {
            matches.push(found);
        }
    }
    match (matches.as_slice(), options.pick) {
        _ if known.is_empty() => Err(io::Error::other(format!(
            "{} reports no errors. If it only references other configurations, \
             choose one of them with --project.",
            options.config
        ))),
        ([], _) => Err(io::Error::other(format!(
            "The project does not report {}. It reports {} error(s).{}",
            options.diagnostic,
            known.len(),
            numbered(known.iter().take(10))
        ))),
        ([only], None) => Ok(only),
        (several, None) => Err(io::Error::other(format!(
            "Several errors match. Choose one with --pick.{}",
            numbered(several.iter().copied())
        ))),
        (several, Some(pick)) => several.get(pick - 1).copied().ok_or_else(|| {
            io::Error::other(format!(
                "There is no match {pick}.{}",
                numbered(several.iter().copied())
            ))
        }),
    }
}

fn numbered<'a>(found: impl Iterator<Item = &'a Diagnostic>) -> String {
    (1..)
        .zip(found)
        .map(|(n, d)| format!("\n  {n}. {d}"))
        .collect()
}

fn report(before: &Files, after: &Files, trials: &Trials) {
    repro::note!(
        "{} -> {} files, {} -> {} lines, {} trials.",
        before.len(),
        after.len(),
        count_lines(before),
        count_lines(after),
        trials.count
    );
    if trials.stopped_early {
        repro::note!(
            "Time ran out, so a smaller result may exist. Raise --time-limit to continue."
        );
    }
    if trials.inconclusive > 0 {
        repro::note!(
            "{} trials timed out or crashed and were rejected.",
            trials.inconclusive
        );
    }
    for (name, reason) in &trials.unparsed {
        repro::note!("Kept the code in {name} as it was: {reason}");
    }
}

fn count_lines(files: &Files) -> usize {
    files
        .values()
        .map(|content| String::from_utf8_lossy(content).lines().count())
        .sum()
}

fn verified_status(installed: bool) -> String {
    if installed {
        "Verified twice in a clean directory after a fresh npm ci.".to_owned()
    } else {
        "Verified twice in a clean directory with the original project's installed packages. \
         A fresh install was not tested."
            .to_owned()
    }
}

fn node_version() -> io::Result<String> {
    let mut node = runner::command("node", &[]);
    let outcome = runner::run(node.arg("--version"), Limits::seconds(30))?;
    let version = outcome.success().map_err(io::Error::other)?;
    Ok(version.trim().trim_start_matches('v').to_owned())
}
