//! Find every failure in a project, then reduce the ones people choose.

use std::fs;
use std::io::{self, BufRead, IsTerminal};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use repro::export;
use repro::json::Value;
use repro::oracle::{Check, Failure, Kind, Oracle, Plan, detect};
use repro::project::{Project, Workspace, canonical};
use repro::python::{self, Python};
use repro::runner::Limits;
use repro::typescript::Compiler;

use super::args::{self, Choice, ReduceOptions, ScanOptions, Target};
use super::reduce;
use super::ui::{Color, Ui, count};

/// A failure and the check that reported it.
struct Found {
    plan: Plan,
    failure: Failure,
}

pub fn run(options: &ScanOptions, ui: &Ui) -> io::Result<()> {
    ui.banner("scan", format!("/   {}", options.project.display()));
    let root = canonical(&options.project).map_err(|err| {
        io::Error::other(format!("Cannot open {}: {err}", options.project.display()))
    })?;
    let project = Project::scan(&root)?;
    let runs = options
        .run
        .iter()
        .map(|line| match python::runs_python(&root, line) {
            true => python::command_line(&root, line),
            false => Ok(line.clone()),
        })
        .collect::<io::Result<Vec<String>>>()?;
    let python = find_python(&root, &runs, ui)?;
    let mut files = project.fixed.clone();
    files.extend(project.sources.clone());
    let config = options.config.as_deref();
    let plans = detect(&root, &files, python.as_deref(), config, &runs);
    if plans.is_empty() {
        return Err(io::Error::other(
            "Found nothing to run: no TypeScript, Vitest or Jest in node_modules, no build \
             script and no Python tests. Install the project's dependencies, or name a command \
             with --run.",
        ));
    }
    // The embedded adapter keeps identities private to this MCP session. Check
    // the plan and normalized failure key before creating any reduction output.
    let mcp = std::env::var_os("REPRO_MCP_SCAN").is_some();
    let mut expected = String::new();
    if mcp && matches!(options.choice, Choice::Numbers(_)) {
        io::stdin().read_line(&mut expected)?;
    }
    let (found, incomplete) = run_checks(&root, &project, &plans, python, options, ui)?;
    ui.blank();
    if incomplete && (found.is_empty() || mcp) {
        return Err(io::Error::other(
            "Scan incomplete. Resolve the unfinished checks and scan again.",
        ));
    }
    if mcp {
        let identity = |item: &Found| {
            Value::Array(vec![
                Value::String(item.plan.name.clone()),
                Value::String(item.plan.config.clone()),
                Value::String(item.failure.key.clone()),
            ])
        };
        if let Choice::Numbers(numbers) = &options.choice {
            let selected = found.get(numbers[0] - 1).map(identity);
            if selected.is_none() || selected != Value::parse(&expected).ok() {
                return Err(io::Error::other(
                    "The selected failure changed. Run repro_scan again.",
                ));
            }
        } else {
            repro::say!(
                "{}",
                Value::Array(found.iter().map(identity).collect()).write("")
            );
        }
    }
    if found.is_empty() {
        ui.ok("No failures found.");
        ui.info(
            "A bug that prints no error, such as wrong output, cannot be found this way. \
             Write a test that fails because of it, then scan again.",
        );
        return Ok(());
    }
    ui.section(&format!("{} found", count(found.len(), "failure")));
    for (number, item) in (1..).zip(&found) {
        repro::note!(
            "  {:>2}. {}  {}",
            number,
            ui.paint(Color::Dim, format!("[{}]", item.plan.name)),
            first_line(&item.failure)
        );
    }

    let chosen = match choose(&options.choice, found.len(), ui)? {
        Some(chosen) if !chosen.is_empty() => chosen,
        _ if incomplete => {
            return Err(io::Error::other(
                "Scan incomplete. Some checks could not finish.",
            ));
        }
        _ => return Ok(()),
    };
    let base = destination(options, &root)?;
    fs::create_dir_all(&base)?;
    let mut results = Vec::new();
    for (step, &number) in (1..).zip(&chosen) {
        let item = &found[number - 1];
        ui.blank();
        ui.section(&format!("Failure {number} · {step} of {}", chosen.len()));
        let reduce_options = reduce_options(options, &root, &base, number, item);
        let result = reduce::run(&reduce_options, ui).map(|()| reduce_options.out.clone());
        results.push((number, result));
    }
    report(ui, &results)
}

/// The project's Python, if a check could need it. A JavaScript project with
/// a few scripts can do without.
fn find_python(root: &Path, runs: &[String], ui: &Ui) -> io::Result<Option<Arc<Python>>> {
    let asked = runs.iter().any(|line| python::runs_python(root, line));
    if !asked && !python::is_project(root) {
        return Ok(None);
    }
    match Python::find(root) {
        Ok(python) => Ok(Some(Arc::new(python))),
        Err(err) if !asked && root.join("package.json").is_file() => {
            ui.warn(format!("Skipped the Python checks. {err}"));
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

/// Run each check once in a copy of the project, so build output never
/// reaches the project.
fn run_checks(
    root: &Path,
    project: &Project,
    plans: &[Plan],
    python: Option<Arc<Python>>,
    options: &ScanOptions,
    ui: &Ui,
) -> io::Result<(Vec<Found>, bool)> {
    for (name, reason) in &project.left_out {
        ui.warn(format!("Left out {name} because {reason}."));
    }
    let limits = Limits::seconds(options.settings.timeout);
    let linker = Compiler::new(root.to_owned(), "tsconfig.json", "", limits);
    let mut workspace = Workspace::new(&project.fixed)?;
    workspace.link_packages(&linker, &project.package_dirs)?;
    let mut found: Vec<Found> = Vec::new();
    let mut incomplete = false;
    for plan in plans {
        // Each check starts from the project as it is, without the files
        // the last one wrote.
        workspace.set_sources(&project.sources)?;
        let compiler = Compiler::new(root.to_owned(), &plan.config, "", limits);
        let runs_python = match &plan.kind {
            Kind::Test { runner, .. } => runner.runner.is_python(),
            Kind::Run(line) | Kind::Build(line) => python::runs_python(root, line),
            _ => false,
        };
        let python = python.clone().filter(|_| runs_python);
        let env = options.settings.env.clone();
        let oracle = Oracle::new(compiler, plan.kind.clone(), python, env);
        ui.info(format!("Running {}…", plan.name));
        match oracle.check(workspace.path())? {
            Check::Report(failures) => {
                let target = match &plan.kind {
                    Kind::TypeScript => Target::Diagnostic(String::new()),
                    Kind::Run(line) => Target::Run(line.clone()),
                    Kind::Build(line) => Target::Build(line.clone()),
                    _ => Target::Test(String::new()),
                };
                if let Some(problem) =
                    reduce::outside(root, project, (&target, &plan.config), &failures)
                {
                    incomplete = true;
                    ui.warn(format!("{} could not finish. {problem}", plan.name));
                    continue;
                }
                let mut new = 0;
                for failure in failures {
                    if !found
                        .iter()
                        .any(|f| f.failure.same(&failure) || repeats(f, &failure))
                    {
                        found.push(Found {
                            plan: plan.clone(),
                            failure,
                        });
                        new += 1;
                    }
                }
                let noun = match plan.kind {
                    Kind::Test { .. } => "failing test",
                    _ => "error",
                };
                ui.ok(format!("{} · {}", plan.name, count(new, noun)));
            }
            Check::Inconclusive(reason) => {
                incomplete = true;
                ui.warn(format!("{} could not finish: {reason}", plan.name));
            }
        }
    }
    Ok((found, incomplete))
}

/// A build that runs `tsc` prints the TypeScript errors found already.
fn repeats(earlier: &Found, failure: &Failure) -> bool {
    matches!(earlier.plan.kind, Kind::TypeScript)
        && failure.text.contains(&earlier.failure.label)
        && earlier
            .failure
            .file
            .as_deref()
            .is_some_and(|file| failure.text.contains(file))
}

/// The numbers to reduce, or `None` to only list the failures.
fn choose(choice: &Choice, total: usize, ui: &Ui) -> io::Result<Option<Vec<usize>>> {
    let numbers = match choice {
        Choice::All => return Ok(Some((1..=total).collect())),
        Choice::Numbers(numbers) => numbers.clone(),
        Choice::Ask if io::stdin().is_terminal() => loop {
            ui.blank();
            repro::note!(
                "Which failures should Repro reduce? Numbers such as 1,3, or all. Enter to stop."
            );
            let mut line = String::new();
            io::stdin().lock().read_line(&mut line)?;
            let line = line.trim();
            if line.is_empty() {
                return Ok(None);
            }
            if line.eq_ignore_ascii_case("all") {
                return Ok(Some((1..=total).collect()));
            }
            match args::parse_numbers(line) {
                Ok(numbers) if numbers.iter().all(|&n| n <= total) => break numbers,
                Ok(_) => ui.warn(format!("Choose numbers from 1 to {total}.")),
                Err(message) => ui.warn(message),
            }
        },
        Choice::Ask => {
            ui.blank();
            ui.info("Reduce them with --all, or choose some with --pick, such as --pick 1,3.");
            return Ok(None);
        }
    };
    match numbers.iter().find(|&&n| n > total) {
        Some(n) => Err(io::Error::other(format!(
            "There is no failure {n}. The scan found {total}."
        ))),
        None => Ok(Some(numbers)),
    }
}

/// `--out`, or a folder beside the project named after it.
fn destination(options: &ScanOptions, root: &Path) -> io::Result<PathBuf> {
    let out = match &options.out {
        Some(out) => out.clone(),
        None => {
            let name = root
                .file_name()
                .map_or("project".into(), |n| n.to_string_lossy());
            let parent = root.parent().unwrap_or(root);
            parent.join(format!("{name}-repro"))
        }
    };
    export::check_destination(&out, root)
}

fn reduce_options(
    options: &ScanOptions,
    root: &Path,
    base: &Path,
    number: usize,
    item: &Found,
) -> ReduceOptions {
    let label = &item.failure.label;
    let (target, folder) = match &item.plan.kind {
        Kind::TypeScript => (Target::Diagnostic(label.clone()), label.to_lowercase()),
        Kind::Test { .. } => (Target::Test(label.clone()), "test".to_owned()),
        Kind::Build(line) => {
            let folder = match item.plan.name.as_str() {
                "mypy" => "mypy",
                _ => "build",
            };
            (Target::Build(line.clone()), folder.to_owned())
        }
        // A scan never looks for the kinds that need more than a command.
        Kind::Run(line) | Kind::Output { line, .. } | Kind::Request { line, .. } => {
            (Target::Run(line.clone()), "error".to_owned())
        }
    };
    ReduceOptions {
        project: root.to_owned(),
        target,
        out: base.join(format!("{number}-{folder}")),
        pick: None,
        config: match item.plan.config.is_empty() {
            true => "tsconfig.json".to_owned(),
            false => item.plan.config.clone(),
        },
        exact: Some(item.failure.key.clone()),
        runner: match &item.plan.kind {
            Kind::Test { runner, .. } => Some(runner.runner),
            _ => None,
        },
        record: false,
        crash: None,
        settings: options.settings.clone(),
    }
}

fn report(ui: &Ui, results: &[(usize, io::Result<PathBuf>)]) -> io::Result<()> {
    ui.blank();
    ui.section("Scan results");
    for (number, result) in results {
        match result {
            Ok(out) => ui.ok(format!("{number}. {}", out.display())),
            Err(err) => repro::note!("{} {number}. {err}", ui.paint(Color::Bad, "×")),
        }
    }
    let failed = results.iter().filter(|(_, r)| r.is_err()).count();
    match failed {
        0 => Ok(()),
        _ => Err(io::Error::other(format!(
            "{} could not be reproduced",
            count(failed, "failure")
        ))),
    }
}

fn first_line(failure: &Failure) -> &str {
    failure.text.lines().next().unwrap_or_default()
}
