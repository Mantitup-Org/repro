//! Reduce a project to a small folder that shows the same failure.

mod alone;
mod summary;

use std::fs;
use std::io::{self, IsTerminal};
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use repro::export::{self, Packages, Readme, Replay, Versions};
use repro::json::Value;
use repro::oracle::api::{Expected, MISSED, RECORDING_NAME, Recording};
use repro::oracle::{Check, Failure, Kind, Oracle, Runner, TestRunner};
use repro::project::{
    Files, Manifests, PackageGraph, PackageManager, Project, Workspace, canonical, count_lines,
    declared, installed_above, outside_package, prune_lock,
};
use repro::python::{self, INSTALLERS, Python, manifest};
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
    let mut oracle = open_project(options, &options.project)?;
    let root = oracle.compiler.root.clone();
    let out = export::check_destination(&options.out, &root)?;
    let versions = Versions {
        tool: tool_version(&oracle)?,
        runtime: match &oracle.python {
            Some(python) => format!("Python {}", python.version),
            None => format!("Node.js {}", node_version()?),
        },
    };
    ui.ok(match &versions.tool {
        Some(tool) => format!("{tool} · {}", versions.runtime),
        None => versions.runtime.clone(),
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
    let manager = PackageManager::detect(&project.fixed).filter(|_| oracle.python.is_none());
    let locked = manifest::Manager::detect(&project.fixed).filter(|_| oracle.python.is_some());
    if options.settings.install && oracle.python.is_none() && manager != Some(PackageManager::Npm) {
        return Err(io::Error::other("--install needs an npm lockfile"));
    }
    if options.settings.install && locked.is_some() {
        return Err(io::Error::other(
            "--install works with requirements files and pyproject.toml, not with the lockfile \
             of another tool yet.",
        ));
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
    if oracle.has_recording() || oracle.is_quiet(None) {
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
    let chosen = choose(&known, options);
    let suspects = match &chosen {
        Ok(failure) => std::slice::from_ref(*failure),
        Err(_) => &known[..],
    };
    if let Some(problem) = outside(
        &root,
        &project,
        (&options.target, &options.config),
        suspects,
    ) {
        return Err(io::Error::other(problem));
    }
    let mut target = chosen?.clone();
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
    let mut reduced: Option<(Files, Arc<PackageGraph>)> = None;
    let plan = match &oracle.python {
        Some(_) => python_dependency_plan(options, &project, locked),
        None => dependency_plan(options, &project, manager),
    };
    match plan {
        Ok(()) => {
            let keep = oracle.tool_packages();
            let graph = Arc::new(match &oracle.python {
                Some(python) => {
                    PackageGraph::python(python, manifest::manifests(&project.fixed), &keep)
                }
                None => PackageGraph::read(&oracle.compiler, &root.join("node_modules"))?,
            });
            trials.use_packages(&graph)?;
            let manifests = (&graph.manifests, &project.fixed);
            if let Some(smaller) = reduce_dependencies(&mut trials, &sources, manifests, &keep)? {
                reduced = Some((smaller, graph));
            }
        }
        Err(Some(note)) => ui.info(note),
        Err(None) => {}
    }
    let trial_count = trials.count;
    report(ui, &trials, &sources);
    // This also clears the progress line.
    drop(trials);
    let elapsed = started.elapsed();
    ui.ok(format!(
        "Searched {trial_count} candidates in {}",
        super::ui::duration(elapsed)
    ));

    let alone = alone::test_alone(&oracle, &project, &sources, (&target, &known))?;
    if alone.is_some() {
        ui.ok("Kept the test for your project too, where the code stays in its files");
    }

    let mut files = project.fixed.clone();
    files.extend(sources.clone());
    let mut removed_dependencies: Vec<String> = Vec::new();
    let mut manifests = String::new();
    if let Some((smaller, graph)) = &reduced {
        let after = graph.manifests.declared(smaller).unwrap_or_default();
        let before = graph.manifests.declared(&project.fixed);
        for dependency in before.unwrap_or_default() {
            if !after.contains(&dependency) && !removed_dependencies.contains(&dependency.name) {
                removed_dependencies.push(dependency.name);
            }
        }
        if graph.manifests == Manifests::Npm {
            for lock in NPM_LOCKS {
                let pruned = files
                    .get(lock)
                    .and_then(|lock| prune_lock(lock, &smaller["package.json"]));
                if let Some(pruned) = pruned {
                    files.insert(lock.to_owned(), pruned.into());
                }
            }
        }
        let changed = smaller
            .iter()
            .filter(|(name, text)| project.fixed[*name] != **text);
        manifests = changed
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>()
            .join(" and ");
        files.extend(smaller.clone());
        ui.ok(format!(
            "Removed {} from {manifests}",
            count(removed_dependencies.len(), "dependency")
        ));
    }
    export::write(&out, &files)?;
    let installs = python_installs(&oracle, &files);
    let graph = reduced.as_ref().map(|(_, graph)| graph);
    let packages = match (options.settings.install, &oracle.python) {
        (true, Some(_)) => Packages::Environment(&installs),
        (true, None) => Packages::Installed,
        (false, _) => Packages::Linked(&project.package_dirs, graph),
    };
    let linked = match &oracle.python {
        // Everything the manifests do not name was hidden.
        Some(python) => match graph.and_then(|graph| graph.needed(&files)) {
            Some(needed) => needed
                .iter()
                .any(|name| !INSTALLERS.contains(&name.as_str())),
            None => python.has_packages(),
        },
        None => !project.package_dirs.is_empty(),
    };
    let installer = options.settings.install.then_some(match &oracle.python {
        Some(_) => "pip install",
        None => "npm ci",
    });
    oracle.compiler.limits = limits;
    let replay = export::replay(&oracle, &out, files.keys(), packages, &target, &known)?;
    match &replay {
        Replay::Verified(_) => ui.ok("Replayed twice in a clean folder"),
        Replay::Unverified(reason) => ui.warn(format!("The clean folder failed: {reason}")),
    }
    let (status, found) = match &replay {
        Replay::Verified(found) => (verified_status(installer, linked), found.as_slice()),
        Replay::Unverified(reason) => (format!("UNVERIFIED. {reason}"), known.as_slice()),
    };
    // The position has usually moved since the first run.
    let shown = found.iter().find(|f| f.same(&target)).unwrap_or(&target);
    let commands = match &oracle.python {
        Some(python) => python_commands(&oracle, python, locked, &files, &installs),
        None => commands(&oracle, manager, &files, versions.tool.as_deref()),
    };
    let title = match &options.crash {
        Some(crash) if crash.send.is_some() => crash_title(crash),
        _ => title(&oracle, shown),
    };
    let mut notes = notes(&oracle, options.crash.as_ref());
    if options.crash.as_ref().is_some_and(|crash| crash.alone) {
        let script = oracle.script().name;
        notes.extend(needed_variables(&options.settings.env, &files, script));
    }
    let readme = Readme {
        title: &title,
        target: shown,
        other_failures: found.iter().filter(|f| !f.same(&target)).count(),
        commands: &commands,
        notes: &notes,
        removed_dependencies: &removed_dependencies,
        manifests: &manifests
            .split(" and ")
            .map(|m| format!("`{m}`"))
            .collect::<Vec<_>>()
            .join(" and "),
        versions: &versions,
        status: &status,
        alone: alone.as_ref().map(|(name, text)| (&**name, &**text)),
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
                Replay::Verified(_) => Ok(checked_with(installer, linked)),
                Replay::Unverified(reason) => Err(reason.as_str()),
            },
            tool: versions.tool.as_deref().unwrap_or(&versions.runtime),
            removed_dependencies: &removed_dependencies,
            manifests: &manifests,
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

/// `home` is the original project, which says which Python runs it. The
/// project itself can be a copy.
pub(super) fn open_project(options: &ReduceOptions, home: &Path) -> io::Result<Oracle> {
    let home = canonical(home)
        .map_err(|err| io::Error::other(format!("Cannot open {}: {err}", home.display())))?;
    let root = canonical(&options.project).map_err(|err| {
        io::Error::other(format!("Cannot open {}: {err}", options.project.display()))
    })?;
    let code = match &options.target {
        Target::Diagnostic(code) => code.as_str(),
        _ => "",
    };
    let limits = Limits::seconds(options.settings.timeout);
    // Paths of the original are removed from messages as well.
    let compiler = Compiler::new(root.clone(), &options.config, code, limits);
    let mut python = None;
    // A command that runs Python, as it has to run in a copy.
    let mut command = |line: &String| -> io::Result<String> {
        if !python::runs_python(&home, line) {
            return Ok(line.clone());
        }
        if options.record {
            return Err(io::Error::other(
                "Repro can only record the API answers of Node.js commands. For Python, replace \
                 the request with a saved answer, for example in a test.",
            ));
        }
        python = Some(Arc::new(Python::find(&home)?));
        python::command_line(&home, line)
    };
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
                    if name != options.config
                        && let Some(found) = installed_above(&root, "typescript")
                        && let Some(folder) = found.ancestors().nth(2)
                    {
                        return Err(io::Error::other(format!(
                            "TypeScript is installed outside the project folder. {}",
                            run_above(&root, folder, (&options.target, &options.config))
                        )));
                    }
                    return Err(io::Error::other(format!(
                        "Cannot find {name} in {}. {hint}",
                        root.display()
                    )));
                }
            }
            Kind::TypeScript
        }
        Target::Run(line) => Kind::Run(command(line)?),
        Target::Output { line, wrong } => Kind::Output {
            line: command(line)?,
            wrong: wrong.clone(),
        },
        Target::Request { line, request } => Kind::Request {
            line: command(line)?,
            request: request.clone(),
        },
        Target::Build(line) => Kind::Build(command(line)?),
        Target::Test(_) => {
            let node = match options.runner.is_some_and(Runner::is_python) {
                true => None,
                false => Some(TestRunner::find(&root)),
            };
            let runner = match node {
                Some(Ok(runner)) => runner,
                Some(Err(err)) if !python::is_project(&home) => {
                    let above = ["vitest", "jest"]
                        .iter()
                        .find_map(|name| installed_above(&root, name));
                    return Err(
                        match above.as_deref().and_then(|dir| dir.ancestors().nth(2)) {
                            Some(folder) => io::Error::other(format!(
                                "The test runner is installed outside the project folder. {}",
                                run_above(&root, folder, (&options.target, &options.config))
                            )),
                            None => err,
                        },
                    );
                }
                _ => {
                    let found = Arc::new(Python::find(&home)?);
                    let files = Project::scan(&root)?.sources;
                    let runner = TestRunner::find_python(&found, &files);
                    python = Some(found);
                    runner.ok_or_else(|| {
                        io::Error::other(
                            "Cannot find a Python test. Files with tests need a name such as \
                             test_cart.py.",
                        )
                    })?
                }
            };
            Kind::Test { runner, only: None }
        }
    };
    let env = options.settings.env.clone();
    Ok(Oracle::new(compiler, kind, python, env))
}

/// Run the command once with the real API, and put its answers into every
/// copy of the project.
fn record(oracle: &mut Oracle, project: &mut Project, ui: &Ui) -> io::Result<()> {
    // Left from an earlier recording, if the project has them.
    let script = oracle.script();
    for name in [script.name, RECORDING_NAME] {
        project.sources.remove(name);
    }
    project
        .fixed
        .insert(script.name.to_owned(), script.text.as_bytes().into());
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
                "The command sent no request that Repro can record. It records fetch, node:http, \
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
    let recording = Recording::caught(
        &crash.requests,
        &crash.command,
        crash.send.clone(),
        crash.alone,
    )?;
    let script = oracle.script();
    // The script stands in for it.
    project.sources.remove("repro_catch.py");
    for (name, content) in [
        (script.name, script.text.as_bytes()),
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

/// Why none of `failures` is the one of the original project: a package it
/// uses is outside its folder, so the copies do not have it.
pub(super) fn outside(
    root: &Path,
    project: &Project,
    check: (&Target, &str),
    failures: &[Failure],
) -> Option<String> {
    let (failure, found) = failures.iter().find_map(|failure| {
        let found = outside_package(root, &project.package_dirs, &failure.text)?;
        Some((failure, found))
    })?;
    Some(format!(
        "The project uses {}, which is outside its folder. Repro only copies the folder, so there \
         it fails with another error:\n  {}\n  {}",
        found.name,
        first_line(failure),
        run_above(root, &found.folder, check)
    ))
}

/// How to do the same from `folder`, which holds the project at `root`.
fn run_above(root: &Path, folder: &Path, (target, config): (&Target, &str)) -> String {
    let place = root.strip_prefix(folder).unwrap_or(root);
    let place = place.to_string_lossy().replace('\\', "/");
    let how = match target {
        Target::Run(line) | Target::Output { line, .. } => {
            format!(" with --run \"cd {place} && {line}\"")
        }
        Target::Build(line) => format!(" with --build \"cd {place} && {line}\""),
        Target::Diagnostic(_) => format!(" with --project {place}/{config}"),
        Target::Request { .. } | Target::Test(_) => String::new(),
    };
    format!("Run Repro on {}{how}.", folder.display())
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
                Expected::Field { path, wanted } => format!(
                    "In a copy of the project, the answer to {request} has the right {path} \
                     ({wanted}), or it is not JSON."
                ),
                Expected::NotJson => {
                    format!("In a copy of the project, the answer to {request} is JSON.")
                }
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
    // The whole line people copied from a list wins over a part of a name.
    let copied = match &options.target {
        Target::Test(name) => known.iter().any(|f| is_line_of(f, name)),
        _ => false,
    };
    let mut matches: Vec<&Failure> = Vec::new();
    for found in known.iter().filter(|f| match &options.target {
        Target::Diagnostic(code) => f.label == *code,
        Target::Test(name) if copied => is_line_of(f, name),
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

/// Whether `name` is the test with its file, as Repro lists it
/// (`test_chat.py > test`) or as pytest does (`test_chat.py::test`).
fn is_line_of(failure: &Failure, name: &str) -> bool {
    let file = failure.file.as_deref().unwrap_or_default();
    first_line(failure) == name
        || name
            .strip_prefix(file)
            .and_then(|rest| rest.strip_prefix("::"))
            .is_some_and(|rest| rest == failure.label)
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
        Kind::Build(_) => match (&oracle.python, oracle.tool_packages().first()) {
            (Some(_), Some(tool)) => format!("a {tool} error"),
            _ => "a build error".to_owned(),
        },
    }
}

/// The name of the error, if the app printed one.
fn crash_title(crash: &Crash) -> String {
    let name = crash.error.split([':', ' ']).next().unwrap_or_default();
    // Python names the module too.
    let name = name.rsplit('.').next().unwrap_or(name);
    match name.ends_with("Error") {
        true => name.to_owned(),
        false => "a failed request".to_owned(),
    }
}

/// What the README says about a failure that is not an error message.
fn notes(oracle: &Oracle, crash: Option<&Crash>) -> Vec<String> {
    let mut notes = Vec::new();
    let script = oracle.script().name;
    let sends = crash.is_some_and(|crash| crash.send.is_some());
    if sends {
        notes.push(format!(
            "This happened in a running app. `{script}` starts the app and sends it the \
             request from `repro-api.json`."
        ));
    }
    let send = crash.and_then(|crash| crash.send.as_ref());
    let variables: Vec<String> = send
        .and_then(|send| send.get("variables"))
        .map(Value::items)
        .unwrap_or_default()
        .iter()
        .filter_map(|name| Some(format!("`{}`", name.as_str()?)))
        .collect();
    if !variables.is_empty() {
        notes.push(format!(
            "The request holds {}, which is not saved here. If the app checks it, set the \
             environment variable of that name first.",
            variables.join(" and ")
        ));
    }
    if matches!(oracle.kind, Kind::Output { .. }) {
        notes.push("The bug is wrong output: the command prints the line above.".to_owned());
    }
    if oracle.has_recording() && !oracle.has_answers() && !sends {
        notes.push(format!(
            "`{script}` runs the command and lists the requests it sends to its own server."
        ));
    }
    if oracle.has_answers() {
        let of = match oracle.python {
            Some(_) => "APIs",
            None => "APIs and databases",
        };
        notes.push(format!(
            "The answers of {of} were recorded in `repro-api.json`, and `{script}` gives them to \
             the command. It works offline and never calls the real ones. Passwords and tokens \
             were replaced with `REDACTED`."
        ));
    }
    notes
}

/// Which environment variables the code still reads. Nothing real is reached,
/// so any value will do for an address.
fn needed_variables(given: &[String], files: &Files, script: &str) -> Option<String> {
    let names: Vec<String> = given
        .iter()
        .filter(|name| {
            let own = |file: &str| file != RECORDING_NAME && file != script;
            let mut files = files.iter().filter(|(file, _)| own(file));
            files.any(|(_, text)| String::from_utf8_lossy(text).contains(name.as_str()))
        })
        .map(|name| format!("`{name}`"))
        .collect();
    (!names.is_empty()).then(|| {
        format!(
            "The app reads the environment variable {}. Set it first. Nothing connects to a real \
             API or database, so a made-up address is enough.",
            names.join(" and ")
        )
    })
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
    // The root's manifest does not say what the other packages need.
    if Value::parse(&String::from_utf8_lossy(manifest)).is_ok_and(|m| m.get("workspaces").is_some())
    {
        return Err(Some(
            "Kept every dependency: the project is a workspace with several packages.".to_owned(),
        ));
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

/// The same for Python. A project without manifests has nothing to remove.
fn python_dependency_plan(
    options: &ReduceOptions,
    project: &Project,
    locked: Option<manifest::Manager>,
) -> Result<(), Option<String>> {
    if options.settings.keep_dependencies || manifest::manifests(&project.fixed).is_empty() {
        return Err(None);
    }
    match locked {
        Some(_) => Err(Some(
            "Kept every dependency: Repro cannot update the lockfile.".to_owned(),
        )),
        None => Ok(()),
    }
}

/// The words after `pip install` for what is left of a Python project, with
/// the tool that shows the failure.
fn python_installs(oracle: &Oracle, files: &Files) -> Vec<String> {
    let Some(python) = &oracle.python else {
        return Vec::new();
    };
    let package = python.installed && manifest::has_package(files);
    let mut words = manifest::installs(files, package);
    let manifests = Manifests::Python(manifest::manifests(files));
    let declared = manifests.declared(files).unwrap_or_default();
    for tool in oracle.tool_packages() {
        if let Some(installed) = python.packages.get(tool)
            && !declared.iter().any(|d| d.name == tool)
        {
            words.push(format!("{tool}=={}", installed.version));
        }
    }
    words
}

fn python_commands(
    oracle: &Oracle,
    python: &Python,
    locked: Option<manifest::Manager>,
    files: &Files,
    installs: &[String],
) -> Vec<String> {
    let line = oracle.command_line();
    match locked {
        Some(manager) => {
            let package = python.installed && manifest::has_package(files);
            vec![
                manager.install_command(package).to_owned(),
                format!("{}{line}", manager.prefix()),
            ]
        }
        None if installs.is_empty() => vec![line],
        None => vec![
            format!("python -m pip install {}", manifest::quoted(installs)),
            line,
        ],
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
        // Part of Python, with the same version.
        Kind::Test { runner, .. } if runner.runner == Runner::Unittest => None,
        Kind::Test { runner, .. } => {
            Some(format!("{} {}", runner.runner.display(), runner.version))
        }
        _ => None,
    })
}

fn report(ui: &Ui, trials: &Trials, sources: &Files) {
    if trials.stopped_early {
        ui.warn("Time ran out, so a smaller result may exist. Raise --time-limit to continue.");
    }
    if trials.inconclusive > 0 {
        ui.warn(format!(
            "{} trials timed out or crashed and were rejected.",
            trials.inconclusive
        ));
    }
    // How a file that is gone was read no longer matters.
    let reasons: Vec<_> = trials
        .line_by_line
        .iter()
        .filter(|(name, _)| sources.contains_key(*name))
        .collect();
    if !reasons.is_empty() && reasons.iter().all(|(_, reason)| *reason == NO_PARSER) {
        ui.info("Reduced the code line by line, because the project has no TypeScript installed.");
        return;
    }
    for (name, reason) in reasons {
        ui.warn(format!("Reduced {name} line by line: {reason}"));
    }
}

/// A short form of `verified_status` for the terminal.
fn checked_with(installer: Option<&str>, linked: bool) -> &'static str {
    match installer {
        Some("npm ci") => "clean folder · fresh npm ci",
        Some(_) => "clean folder · fresh virtual environment",
        None if !linked => "clean folder · no packages needed",
        None => "clean folder · packages linked from your project · fresh install not tested",
    }
}

fn verified_status(installer: Option<&str>, linked: bool) -> String {
    if let Some(installer) = installer {
        format!("Verified twice in a clean directory after a fresh {installer}.")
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
