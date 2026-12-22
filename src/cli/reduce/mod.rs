//! Reduce a TypeScript project to a small folder with the same error.

mod summary;

use std::fs;
use std::io::{self, IsTerminal};
use std::time::{Duration, Instant};

use repro::export::{self, Packages, Readme, Replay, Versions};
use repro::project::{PackageManager, Project, Workspace, canonical, count_lines};
use repro::runner::{self, Limits};
use repro::shrink::{Trials, shrink};
use repro::typescript::{Check, Compiler, Diagnostic};

use super::args::ReduceOptions;
use super::ui::{Progress, Ui};
use summary::Summary;

pub fn run(options: &ReduceOptions, ui: &Ui) -> io::Result<()> {
    ui.banner("reduce", format!("/   {}", options.project.display()));
    let compiler = open_project(options)?;
    let out = export::check_destination(&options.out, &compiler.root)?;
    let versions = Versions {
        typescript: compiler.version(&compiler.root)?,
        node: node_version()?,
    };
    ui.ok(format!(
        "TypeScript {} · Node.js {}",
        versions.typescript, versions.node
    ));
    let project = Project::load(&compiler)?;
    ui.ok(format!(
        "{} source files · {} lines · {}",
        project.sources.len(),
        count_lines(&project.sources),
        compiler.config
    ));
    for name in &project.withheld {
        ui.warn(format!(
            "Left out {name} because it may contain credentials."
        ));
    }
    let manager = PackageManager::detect(&project.fixed);
    if options.install && manager != Some(PackageManager::Npm) {
        return Err(io::Error::other("--install needs an npm lockfile"));
    }

    let mut workspace = Workspace::new(&project.fixed)?;
    workspace.link_packages(&compiler, &project.package_dirs)?;
    workspace.set_sources(&project.sources)?;
    let known = baseline(&compiler, &workspace)?;
    ui.ok(format!(
        "Two compiler runs agree · {}",
        super::ui::count(known.len(), "error")
    ));
    let target = choose(&known, options)?;
    let place = target.file.as_deref().unwrap_or("the configuration");
    ui.info(format!("Keeping {} in {place}", target.code));

    let started = Instant::now();
    let mut progress = Progress::new(ui, project.sources.len(), count_lines(&project.sources));
    let time_limit = Duration::from_secs(options.time_limit);
    let mut trials = Trials::new(&compiler, &mut workspace, target, &known, time_limit).on_trial(
        move |count, sources, accepted| {
            let size = (sources.len(), count_lines(sources));
            progress.update(count, accepted.then_some(size));
        },
    );
    let sources = shrink(&mut trials, project.sources.clone())?;
    let count = trials.count;
    report(ui, &trials);
    // This also clears the progress line.
    drop(trials);
    let elapsed = started.elapsed();
    ui.ok(format!(
        "Searched {count} candidates in {}",
        super::ui::duration(elapsed)
    ));

    let mut files = project.fixed.clone();
    files.extend(sources.clone());
    export::write(&out, &files)?;
    let packages = if options.install {
        Packages::Installed
    } else {
        Packages::Linked(&project.package_dirs)
    };
    let replay = export::replay(&compiler, &out, files.keys(), packages, target, &known)?;
    match &replay {
        Replay::Verified(_) => ui.ok("Replayed twice in a clean folder"),
        Replay::Unverified(reason) => ui.warn(format!("The clean folder failed: {reason}")),
    }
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

    summary::print(
        ui,
        &Summary {
            target: readme.target,
            before: &project.sources,
            after: &sources,
            trials: count,
            elapsed,
            verified: match &replay {
                Replay::Verified(_) => Ok(checked_with(options.install)),
                Replay::Unverified(reason) => Err(reason.as_str()),
            },
            typescript: &versions.typescript,
            out: &out,
            commands: readme.commands(),
        },
    );
    ui.blank();
    ui.warn("Review the folder for private code, names and URLs before you share it.");
    // Scripts read the folder from standard output. People see it above.
    if !io::stdout().is_terminal() {
        repro::say!("{}", out.display());
    }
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
            "The project does not report {}. It reports {}:{}",
            options.diagnostic,
            super::ui::count(known.len(), "error"),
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

fn report(ui: &Ui, trials: &Trials) {
    if trials.stopped_early {
        ui.warn("Time ran out, so a smaller result may exist. Raise --time-limit to continue.");
    }
    if trials.inconclusive > 0 {
        ui.warn(format!(
            "{} trials timed out or crashed and were rejected.",
            trials.inconclusive
        ));
    }
    for (name, reason) in &trials.unparsed {
        ui.warn(format!("Kept the code in {name} as it was: {reason}"));
    }
}

/// A short form of `verified_status` for the terminal.
fn checked_with(installed: bool) -> &'static str {
    if installed {
        "clean folder · fresh npm ci"
    } else {
        "clean folder · packages linked from your project · fresh install not tested"
    }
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
