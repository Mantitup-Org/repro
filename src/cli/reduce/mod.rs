//! Reduce a project to a small folder that shows the same failure.

mod summary;

use std::fs;
use std::io::{self, IsTerminal};
use std::sync::Arc;
use std::time::{Duration, Instant};

use repro::export::{self, Packages, Readme, Replay, Versions};
use repro::oracle::{Check, Failure, Kind, Oracle, TestRunner};
use repro::project::{
    Files, PackageGraph, PackageManager, Project, Workspace, canonical, count_lines, declared,
    prune_lock,
};
use repro::runner::{self, Limits};
use repro::shrink::{NO_PARSER, Trials, reduce_dependencies, shrink};
use repro::typescript::Compiler;

use super::args::{ReduceOptions, Target};
use super::ui::{Progress, Ui, count};
use summary::Summary;

/// npm lockfiles, which Repro can update after removing dependencies.
const NPM_LOCKS: [&str; 2] = ["package-lock.json", "npm-shrinkwrap.json"];

pub fn run(options: &ReduceOptions, ui: &Ui) -> io::Result<()> {
    ui.banner("reduce", format!("/   {}", options.project.display()));
    let mut oracle = open_project(options)?;
    let root = oracle.compiler.root.clone();
    let out = export::check_destination(&options.out, &root)?;
    let versions = Versions {
        tool: tool_version(&oracle)?,
        node: node_version()?,
    };
    ui.ok(match &versions.tool {
        Some(tool) => format!("{tool} · Node.js {}", versions.node),
        None => format!("Node.js {}", versions.node),
    });
    let project = match oracle.kind {
        Kind::TypeScript => Project::load(&oracle.compiler)?,
        _ => Project::scan(&root)?,
    };
    ui.ok(format!(
        "{} · {} · {}",
        count(project.sources.len(), "source file"),
        count(count_lines(&project.sources), "line"),
        match oracle.kind {
            Kind::TypeScript => oracle.compiler.config.clone(),
            _ => count(project.fixed.len(), "configuration file"),
        }
    ));
    for (name, reason) in &project.left_out {
        ui.warn(format!("Left out {name} because {reason}."));
    }
    let manager = PackageManager::detect(&project.fixed);
    if options.settings.install && manager != Some(PackageManager::Npm) {
        return Err(io::Error::other("--install needs an npm lockfile"));
    }

    let mut workspaces = Vec::new();
    for _ in 0..options.settings.jobs {
        let mut workspace = Workspace::new(&project.fixed)?;
        workspace.link_packages(&oracle.compiler, &project.package_dirs)?;
        workspace.set_sources(&project.sources)?;
        workspaces.push(workspace);
    }
    let mut known = baseline(&oracle, &workspaces[0])?;
    let noun = noun(&options.target);
    ui.ok(format!("Two runs agree · {}", count(known.len(), noun)));
    let mut target = choose(&known, options)?.clone();
    if matches!(oracle.kind, Kind::Test { .. }) {
        // From now on only the chosen test runs, which is faster and keeps
        // the other tests out of the way.
        oracle.select(&target);
        known = baseline(&oracle, &workspaces[0])?;
        target = known
            .iter()
            .find(|f| f.same(&target))
            .cloned()
            .ok_or_else(|| io::Error::other("The test passes when it runs on its own."))?;
    }
    ui.info(keeping(&oracle, &target));

    let started = Instant::now();
    let mut progress = Progress::new(ui, project.sources.len(), count_lines(&project.sources));
    let time_limit = Duration::from_secs(options.settings.time_limit);
    let focus = oracle.focus(&target, &project.sources);
    let mut trials = Trials::new(&oracle, workspaces, (&target, &known), focus, time_limit);
    let warm = trials.start_servers(&project.sources)?;
    ui.ok(format!(
        "{} · {}",
        count(options.settings.jobs, "job"),
        match (warm, oracle.is_typescript()) {
            (true, true) => "compiler kept loaded · each round confirmed by tsc",
            (true, false) => "test runner kept loaded · each round confirmed by a fresh run",
            (false, true) => "every candidate checked by tsc",
            (false, false) => "every candidate checked by running it",
        }
    ));
    let mut trials = trials.on_trial(move |count, sources, accepted| {
        let size = (sources.len(), count_lines(sources));
        progress.update(count, accepted.then_some(size));
    });
    let sources = shrink(&mut trials, project.sources.clone())?;

    // Dependencies come last, once the code that used them is gone.
    let mut reduced: Option<(Vec<u8>, Arc<PackageGraph>)> = None;
    match dependency_plan(options, &project, manager) {
        Ok(()) => {
            let modules = root.join("node_modules");
            let graph = Arc::new(PackageGraph::read(&oracle.compiler, &modules)?);
            trials.use_packages(&graph)?;
            let manifest = &project.fixed["package.json"];
            let keep = oracle.tool_packages();
            if let Some(smaller) = reduce_dependencies(&mut trials, &sources, manifest, &keep)? {
                reduced = Some((smaller, graph));
            }
        }
        Err(Some(note)) => ui.info(note),
        Err(None) => {}
    }
    let trial_count = trials.count;
    report(ui, &trials);
    // This also clears the progress line.
    drop(trials);
    let elapsed = started.elapsed();
    ui.ok(format!(
        "Searched {trial_count} candidates in {}",
        super::ui::duration(elapsed)
    ));

    let mut files = project.fixed.clone();
    files.extend(sources.clone());
    let mut removed_dependencies = Vec::new();
    if let Some((manifest, _)) = &reduced {
        let after = declared(manifest).unwrap_or_default();
        removed_dependencies = declared(&project.fixed["package.json"])
            .unwrap_or_default()
            .into_iter()
            .filter(|d| !after.contains(d))
            .map(|d| d.name)
            .collect();
        for lock in NPM_LOCKS {
            if let Some(pruned) = files.get(lock).and_then(|l| prune_lock(l, manifest)) {
                files.insert(lock.to_owned(), pruned.into());
            }
        }
        files.insert("package.json".to_owned(), manifest.clone().into());
        ui.ok(format!(
            "Removed {} from package.json",
            count(removed_dependencies.len(), "dependency")
        ));
    }
    export::write(&out, &files)?;
    let packages = if options.settings.install {
        Packages::Installed
    } else {
        Packages::Linked(&project.package_dirs, reduced.as_ref().map(|(_, g)| g))
    };
    let linked = !project.package_dirs.is_empty();
    let replay = export::replay(&oracle, &out, files.keys(), packages, &target, &known)?;
    match &replay {
        Replay::Verified(_) => ui.ok("Replayed twice in a clean folder"),
        Replay::Unverified(reason) => ui.warn(format!("The clean folder failed: {reason}")),
    }
    let (status, found) = match &replay {
        Replay::Verified(found) => (
            verified_status(options.settings.install, linked),
            found.as_slice(),
        ),
        Replay::Unverified(reason) => (format!("UNVERIFIED. {reason}"), known.as_slice()),
    };
    // The position has usually moved since the first run.
    let shown = found.iter().find(|f| f.same(&target)).unwrap_or(&target);
    let commands = commands(&oracle, manager, &files, versions.tool.as_deref());
    let title = title(&oracle, shown);
    let readme = Readme {
        title: &title,
        target: shown,
        other_failures: found.iter().filter(|f| !f.same(&target)).count(),
        commands: &commands,
        removed_dependencies: &removed_dependencies,
        versions: &versions,
        status: &status,
    };
    fs::write(out.join("README.md"), readme.to_string())?;

    summary::print(
        ui,
        &Summary {
            title: &title,
            target: shown,
            kept: match oracle.kind {
                Kind::TypeScript => "same file, code and message",
                Kind::Run(_) => "same error from the same function",
                Kind::Test { .. } => "same test and failure message",
                Kind::Build(_) => "same build error",
            },
            before: &project.sources,
            after: &sources,
            trials: trial_count,
            elapsed,
            verified: match &replay {
                Replay::Verified(_) => Ok(checked_with(options.settings.install, linked)),
                Replay::Unverified(reason) => Err(reason.as_str()),
            },
            tool: versions.tool.as_deref().unwrap_or("Node.js"),
            removed_dependencies: &removed_dependencies,
            out: &out,
            commands: &commands,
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

pub(super) fn open_project(options: &ReduceOptions) -> io::Result<Oracle> {
    let root = canonical(&options.project).map_err(|err| {
        io::Error::other(format!("Cannot open {}: {err}", options.project.display()))
    })?;
    let code = match &options.target {
        Target::Diagnostic(code) => code.as_str(),
        _ => "",
    };
    let limits = Limits::seconds(options.settings.timeout);
    let compiler = Compiler::new(root.clone(), &options.config, code, limits);
    let kind = match &options.target {
        Target::Diagnostic(_) => {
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
            Kind::TypeScript
        }
        Target::Run(line) => Kind::Run(line.clone()),
        Target::Build(line) => Kind::Build(line.clone()),
        Target::Test(_) => Kind::Test {
            runner: TestRunner::find(&root)?,
            only: None,
        },
    };
    Ok(Oracle::new(compiler, kind, options.settings.env.clone()))
}

/// Two runs on unchanged code must agree before any result can be trusted.
fn baseline(oracle: &Oracle, workspace: &Workspace) -> io::Result<Vec<Failure>> {
    let run = || match oracle.check(workspace.path())? {
        Check::Report(found) => Ok(found),
        Check::Inconclusive(reason) => Err(io::Error::other(format!(
            "Cannot check the project: {reason}"
        ))),
    };
    let (first, second) = (run()?, run()?);
    if first != second {
        return Err(io::Error::other(
            "Two runs on the same code reported different failures",
        ));
    }
    Ok(first)
}

pub(super) fn choose<'a>(known: &'a [Failure], options: &ReduceOptions) -> io::Result<&'a Failure> {
    if known.is_empty() {
        return Err(io::Error::other(match &options.target {
            Target::Diagnostic(_) => format!(
                "{} reports no errors. If it only references other configurations, \
                 choose one of them with --project.",
                options.config
            ),
            Target::Run(_) => "The command finished without an uncaught error.".to_owned(),
            Target::Test(_) => "No test fails.".to_owned(),
            Target::Build(_) => "The build succeeds.".to_owned(),
        }));
    }
    // A scan names the exact failure.
    if let Some(key) = &options.exact {
        return known
            .iter()
            .find(|f| f.key == *key)
            .ok_or_else(|| io::Error::other("The failure no longer appears. Run the scan again."));
    }
    let mut matches: Vec<&Failure> = Vec::new();
    for found in known.iter().filter(|f| match &options.target {
        Target::Diagnostic(code) => f.label == *code,
        Target::Test(name) => f.label.contains(name.as_str()),
        Target::Run(_) | Target::Build(_) => true,
    }) {
        if !matches.iter().any(|seen| seen.same(found)) {
            matches.push(found);
        }
    }
    let wanted = match &options.target {
        Target::Diagnostic(code) => code.clone(),
        Target::Test(name) => format!("a failing test named like \"{name}\""),
        Target::Run(_) | Target::Build(_) => "that failure".to_owned(),
    };
    // A build prints its errors in order, so the first is the default.
    let first_by_default = matches!(options.target, Target::Build(_));
    match (matches.as_slice(), options.pick) {
        ([], _) => Err(io::Error::other(format!(
            "The project does not report {wanted}. It reports {}:{}",
            count(known.len(), noun(&options.target)),
            numbered(known.iter().take(10))
        ))),
        ([only], None) => Ok(only),
        ([first, ..], None) if first_by_default => Ok(first),
        (several, None) => Err(io::Error::other(format!(
            "Several failures match. Choose one with --pick.{}",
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

/// What one reported failure is called.
fn noun(target: &Target) -> &'static str {
    match target {
        Target::Test(_) => "failing test",
        _ => "error",
    }
}

fn numbered<'a>(found: impl Iterator<Item = &'a Failure>) -> String {
    (1..)
        .zip(found)
        .map(|(n, f)| format!("\n  {n}. {}", first_line(f)))
        .collect()
}

fn first_line(failure: &Failure) -> &str {
    failure.text.lines().next().unwrap_or_default()
}

fn keeping(oracle: &Oracle, target: &Failure) -> String {
    let place = target.file.as_deref().unwrap_or("the configuration");
    match oracle.kind {
        Kind::TypeScript => format!("Keeping {} in {place}", target.label),
        Kind::Test { .. } => format!("Keeping the test \"{}\" in {place}", target.label),
        Kind::Run(_) | Kind::Build(_) => format!("Keeping {}", first_line(target)),
    }
}

fn title(oracle: &Oracle, target: &Failure) -> String {
    match oracle.kind {
        Kind::TypeScript | Kind::Run(_) => target.label.clone(),
        Kind::Test { .. } => "a failing test".to_owned(),
        Kind::Build(_) => "a build error".to_owned(),
    }
}

/// Dependencies can be removed when the project has a `package.json` and
/// installed packages at the top, and no lockfile Repro cannot update. `Err`
/// holds a note for people, if there is one.
fn dependency_plan(
    options: &ReduceOptions,
    project: &Project,
    manager: Option<PackageManager>,
) -> Result<(), Option<String>> {
    let Some(manifest) = project.fixed.get("package.json") else {
        return Err(None);
    };
    if options.settings.keep_dependencies || !project.package_dirs.iter().any(String::is_empty) {
        return Err(None);
    }
    match manager {
        None => Ok(()),
        Some(PackageManager::Npm) => {
            let too_old = NPM_LOCKS
                .iter()
                .filter_map(|name| project.fixed.get(*name))
                .any(|lock| prune_lock(lock, manifest).is_none());
            match too_old {
                true => Err(Some(
                    "Kept every dependency: the npm lockfile is too old to update.".to_owned(),
                )),
                false => Ok(()),
            }
        }
        Some(_) => Err(Some(
            "Kept every dependency: Repro can only update npm lockfiles.".to_owned(),
        )),
    }
}

/// The commands a maintainer runs: install, then show the failure.
fn commands(
    oracle: &Oracle,
    manager: Option<PackageManager>,
    files: &Files,
    tool: Option<&str>,
) -> Vec<String> {
    let install = match manager {
        Some(manager) => Some(manager.install_command().to_owned()),
        None if oracle.is_typescript() => Some(format!(
            "npm install --no-save --ignore-scripts typescript@{}",
            tool.unwrap_or_default().trim_start_matches("TypeScript ")
        )),
        None if has_dependencies(files) => Some("npm install --ignore-scripts".to_owned()),
        None => None,
    };
    install.into_iter().chain([oracle.command_line()]).collect()
}

fn has_dependencies(files: &Files) -> bool {
    files
        .get("package.json")
        .and_then(|manifest| declared(manifest).ok())
        .is_some_and(|list| !list.is_empty())
}

fn tool_version(oracle: &Oracle) -> io::Result<Option<String>> {
    Ok(match &oracle.kind {
        Kind::TypeScript => Some(format!(
            "TypeScript {}",
            oracle.compiler.version(&oracle.compiler.root)?
        )),
        Kind::Test { runner, .. } => {
            Some(format!("{} {}", runner.runner.display(), runner.version))
        }
        Kind::Run(_) | Kind::Build(_) => None,
    })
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
    let reasons = &trials.line_by_line;
    if !reasons.is_empty() && reasons.values().all(|r| r == NO_PARSER) {
        ui.info("Reduced the code line by line, because the project has no TypeScript installed.");
        return;
    }
    for (name, reason) in reasons {
        ui.warn(format!("Reduced {name} line by line: {reason}"));
    }
}

/// A short form of `verified_status` for the terminal.
fn checked_with(installed: bool, linked: bool) -> &'static str {
    if installed {
        "clean folder · fresh npm ci"
    } else if !linked {
        "clean folder · no packages needed"
    } else {
        "clean folder · packages linked from your project · fresh install not tested"
    }
}

fn verified_status(installed: bool, linked: bool) -> String {
    if installed {
        "Verified twice in a clean directory after a fresh npm ci.".to_owned()
    } else if !linked {
        "Verified twice in a clean directory.".to_owned()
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
