//! Reduce a project to a small folder that shows the same failure.

mod summary;

use std::fs;
use std::io::{self, IsTerminal};
use std::sync::Arc;
use std::time::{Duration, Instant};

use repro::export::{self, Packages, Readme, Replay, Versions};
use repro::oracle::api::{Expected, MISSED, RECORDING_NAME, Recording, SCRIPT, SCRIPT_NAME};
use repro::oracle::{Check, Failure, Kind, Oracle, TestRunner};
use repro::project::{
    Files, PackageGraph, PackageManager, Project, Workspace, canonical, count_lines, declared,
    prune_lock,
};
use repro::runner::{self, Limits};
use repro::shrink::{NO_PARSER, Trials, reduce_dependencies, shrink};
use repro::typescript::Compiler;

use super::args::{ReduceOptions, Target};
use super::crash::Crash;
use super::ui::{Progress, Ui, count};
use summary::Summary;

/// How many recorded requests are listed.
const SHOWN: usize = 10;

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
    let mut project = match oracle.kind {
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

    if options.record {
        record(&mut oracle, &mut project, ui)?;
    }
    if let Some(crash) = &options.crash {
        replay_crash(&mut oracle, &mut project, crash)?;
        ui.ok(format!(
            "Using {} from the running app",
            match crash.requests.len() {
                0 => "the request".to_owned(),
                answers => format!("the request and {}", count(answers, "saved answer")),
            }
        ));
    }
    let mut workspaces = Vec::new();
    for _ in 0..options.settings.jobs {
        let mut workspace = Workspace::new(&project.fixed)?;
        workspace.link_packages(&oracle.compiler, &project.package_dirs)?;
        workspace.set_sources(&project.sources)?;
        workspaces.push(workspace);
    }
    let checked = Instant::now();
    let mut known = baseline(&oracle, &workspaces[0])?;
    let limits = oracle.compiler.limits;
    if oracle.has_recording() || oracle.is_quiet() {
        // Without its last lines, a command may wait forever, for example
        // for a server it no longer stops. Nobody has to wait that long.
        let usual = checked.elapsed() / 2;
        let patient = (usual * 6).max(Duration::from_secs(2));
        oracle.compiler.limits.timeout = patient.min(limits.timeout);
    }
    let matching = known.iter().filter(|f| counts(&options.target, f)).count();
    ui.ok(format!(
        "Two runs agree · {}",
        count(matching, noun(&options.target))
    ));
    let mut target = choose(&known, options)?.clone();
    if let Some(crash) = options.crash.as_ref().filter(|c| !c.is_same(&target.text)) {
        return Err(io::Error::other(format!(
            "It fails here too, but with another error:\n  {}\n  In the running app it was: {}",
            target.text.replace('\n', "\n  "),
            crash.error
        )));
    }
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
    oracle.compiler.limits = limits;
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
    let title = match &options.crash {
        Some(crash) if crash.send.is_some() => crash_title(crash),
        _ => title(&oracle, shown),
    };
    let readme = Readme {
        title: &title,
        target: shown,
        other_failures: found.iter().filter(|f| !f.same(&target)).count(),
        commands: &commands,
        notes: &notes(&oracle, options.crash.as_ref()),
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
                Kind::Output { .. } => "same wrong line of output",
                Kind::Request { .. } => "same request and wrong answer",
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
    if oracle.has_answers() {
        ui.warn(format!(
            "{RECORDING_NAME} holds real answers of your API or database. Passwords and tokens were replaced, \
             but names, emails and other data were not."
        ));
    }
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
        Target::Output { line, wrong } => Kind::Output {
            line: line.clone(),
            wrong: wrong.clone(),
        },
        Target::Request { line, request } => Kind::Request {
            line: line.clone(),
            request: request.clone(),
        },
        Target::Build(line) => Kind::Build(line.clone()),
        Target::Test(_) => Kind::Test {
            runner: TestRunner::find(&root)?,
            only: None,
        },
    };
    Ok(Oracle::new(compiler, kind, options.settings.env.clone()))
}

/// Run the command once with the real API, and put its answers into every
/// copy of the project.
fn record(oracle: &mut Oracle, project: &mut Project, ui: &Ui) -> io::Result<()> {
    // Left from an earlier recording, if the project has them.
    for name in [SCRIPT_NAME, RECORDING_NAME] {
        project.sources.remove(name);
    }
    project
        .fixed
        .insert(SCRIPT_NAME.to_owned(), SCRIPT.as_bytes().into());
    let mut workspace = Workspace::new(&project.fixed)?;
    workspace.link_packages(&oracle.compiler, &project.package_dirs)?;
    workspace.set_sources(&project.sources)?;
    let recording = oracle.record(workspace.path()).map_err(|err| {
        io::Error::other(format!(
            "Cannot record the answers: {err}.{}",
            must_end(&err.to_string())
        ))
    })?;
    if recording.exchanges.is_empty() {
        if matches!(oracle.kind, Kind::Request { .. }) {
            ui.ok("The command calls no other API, so there was nothing to record");
        } else {
            return Err(io::Error::other(
                "The command asked for nothing that Repro can record. It records fetch, node:http, \
             node:https and PostgreSQL, and everything built on them, such as axios or Drizzle.",
            ));
        }
    } else {
        ui.ok(format!(
            "Recorded {}. Nothing real is called again",
            count(recording.exchanges.len(), "answer")
        ));
    }
    for exchange in recording.exchanges.iter().take(SHOWN) {
        ui.info(exchange.to_string());
    }
    if recording.exchanges.len() > SHOWN {
        ui.info(format!("and {} more", recording.exchanges.len() - SHOWN));
    }
    project
        .fixed
        .insert(RECORDING_NAME.to_owned(), recording.file.as_bytes().into());
    Ok(())
}

/// Put the answers and the request of a crash into every copy of the project.
fn replay_crash(oracle: &mut Oracle, project: &mut Project, crash: &Crash) -> io::Result<()> {
    let recording = Recording::caught(&crash.requests, &crash.command, crash.send.clone())?;
    for (name, content) in [
        (SCRIPT_NAME, SCRIPT.as_bytes()),
        (RECORDING_NAME, recording.file.as_bytes()),
    ] {
        project.sources.remove(name);
        project.fixed.insert(name.to_owned(), content.into());
    }
    oracle.use_recording(recording);
    Ok(())
}

/// Advice for a command that did not end.
fn must_end(reason: &str) -> &'static str {
    match reason.contains("too long") {
        true => {
            " The command has to end by itself, so it cannot be a server that keeps running. \
             If it is only slow, raise --timeout."
        }
        false => "",
    }
}

/// Two runs on unchanged code must agree before any result can be trusted.
fn baseline(oracle: &Oracle, workspace: &Workspace) -> io::Result<Vec<Failure>> {
    let run = || match oracle.check(workspace.path())? {
        Check::Report(found) => match found.iter().find(|f| f.label == MISSED) {
            Some(missed) => Err(io::Error::other(format!(
                "The command asked for something that was not recorded: {missed}. Repro can \
                 only replay HTTP requests and PostgreSQL queries that are the same on every run."
            ))),
            None => Ok(found),
        },
        Check::Inconclusive(reason) => Err(io::Error::other(format!(
            "Cannot check the project: {reason}{}",
            must_end(&reason)
        ))),
    };
    let (first, second) = (run()?, run()?);
    // Times and other numbers in the output may differ.
    if first.len() != second.len() || !first.iter().zip(&second).all(|(a, b)| a.same(b)) {
        return Err(io::Error::other(
            "Two runs on the same code reported different failures",
        ));
    }
    Ok(first)
}

pub(super) fn choose<'a>(known: &'a [Failure], options: &ReduceOptions) -> io::Result<&'a Failure> {
    let quiet = matches!(
        options.target,
        Target::Output { .. } | Target::Request { .. }
    );
    if known.is_empty() || (quiet && !known.iter().any(|f| counts(&options.target, f))) {
        return Err(io::Error::other(match &options.target {
            Target::Diagnostic(_) => format!(
                "{} reports no errors. If it only references other configurations, \
                 choose one of them with --project.",
                options.config
            ),
            Target::Run(_) => "The command finished without an uncaught error.".to_owned(),
            Target::Output { wrong, .. } => format!("The command did not print \"{wrong}\"."),
            Target::Request { request, .. } => match &request.expected {
                Expected::Status(status) => {
                    format!("The command got no answer with status {status} to {request}.")
                }
                Expected::Empty(field) => format!(
                    "The command got no JSON answer to {request} in which {field} is empty."
                ),
            },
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
        target => counts(target, f),
    }) {
        if !matches.iter().any(|seen| seen.same(found)) {
            matches.push(found);
        }
    }
    let wanted = match &options.target {
        Target::Diagnostic(code) => code.clone(),
        Target::Test(name) => format!("a failing test named like \"{name}\""),
        _ => "that failure".to_owned(),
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

/// Whether `failure` is of the kind people asked for. Wrong output comes
/// with the errors the command also printed.
fn counts(target: &Target, failure: &Failure) -> bool {
    match target {
        Target::Output { wrong, .. } => failure.label == *wrong,
        Target::Request { request, .. } => failure.label == request.to_string(),
        _ => true,
    }
}

/// What one reported failure is called.
fn noun(target: &Target) -> &'static str {
    match target {
        Target::Output { .. } => "wrong line",
        Target::Request { .. } => "wrong answer",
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
        _ => format!("Keeping {}", first_line(target)),
    }
}

fn title(oracle: &Oracle, target: &Failure) -> String {
    match oracle.kind {
        Kind::TypeScript | Kind::Run(_) => target.label.clone(),
        Kind::Test { .. } => "a failing test".to_owned(),
        Kind::Output { .. } => "wrong output".to_owned(),
        Kind::Request { .. } => "a wrong API answer".to_owned(),
        Kind::Build(_) => "a build error".to_owned(),
    }
}

/// The name of the error, if the app printed one.
fn crash_title(crash: &Crash) -> String {
    let name = crash.error.split([':', ' ']).next().unwrap_or_default();
    match name.ends_with("Error") {
        true => name.to_owned(),
        false => "a failed request".to_owned(),
    }
}

/// What the README says about a failure that is not an error message.
fn notes(oracle: &Oracle, crash: Option<&Crash>) -> Vec<&'static str> {
    let mut notes = Vec::new();
    let sends = crash.is_some_and(|crash| crash.send.is_some());
    if sends {
        notes.push(
            "This happened in a running app. `repro-api.cjs` starts the app and sends it the \
             request from `repro-api.json`.",
        );
    }
    if matches!(oracle.kind, Kind::Output { .. }) {
        notes.push("The bug is wrong output: the command prints the line above.");
    }
    if oracle.has_recording() && !oracle.has_answers() && !sends {
        notes.push(
            "`repro-api.cjs` runs the command and lists the requests it sends to its own server.",
        );
    }
    if oracle.has_answers() {
        notes.push(
            "The answers of APIs and databases were recorded in `repro-api.json`, and \
             `repro-api.cjs` gives them to the command. It works offline and never calls the \
             real ones. Passwords and tokens were replaced with `REDACTED`.",
        );
    }
    notes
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
        _ => None,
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
