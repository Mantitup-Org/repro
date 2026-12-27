//! Shrink the code behind a saved request whose answer is wrong.
//!
//! The app starts once in the project itself, gets the request, and what it
//! asks APIs and databases is saved. From then on, copies of the app get the
//! same request and the same answers, as for an error of `repro crash`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use repro::export;
use repro::http;
use repro::json::Value;
use repro::oracle::api::{self, Expected, Notes, Recording};
use repro::project::Workspace;
use repro::python;

use super::super::args::{ReduceOptions, Settings, Target};
use super::super::crash::Crash;
use super::super::reduce;
use super::super::ui::{Ui, count};
use super::request::{Body, Request};
use super::server::{self, Server};
use super::{Saved, check_numbers, fill, message};

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    /// Counted from one.
    pub number: usize,
    pub out: PathBuf,
    /// Starts the app instead of the command from last time.
    pub line: Option<String>,
    pub settings: Settings,
}

/// Copies of the app listen on a free port, whatever this says.
const ANY_PORT: &str = "8000";

pub fn run(root: &Path, saved: &Saved, options: &Options, ui: &Ui) -> io::Result<()> {
    check_numbers(&[options.number], saved)?;
    // Before the app starts, because the request can change data.
    export::check_destination(&options.out, root)?;
    let request = &saved.requests[options.number - 1];
    let filled = fill(options.number, request)?;
    let mut settings = options.settings.clone();
    for name in &saved.env {
        if !settings.env.contains(name) {
            settings.env.push(name.clone());
        }
    }
    let line = options
        .line
        .clone()
        .or_else(|| saved.line.clone())
        .or_else(|| server::command(root))
        .ok_or_else(|| io::Error::other(server::NO_COMMAND))?;
    let line = server::once(root, &line).map_err(io::Error::other)?;

    let caught = record(root, &line, &filled, &settings, ui)?;
    let copied = line.replace(server::PORT, ANY_PORT);
    let target = match caught.expected {
        Some(expected) => {
            let named = request.named();
            Target::Request {
                line: copied.clone(),
                request: api::Request {
                    method: request.method.clone(),
                    // Tokens in the query are not compared.
                    address: named.path.split('?').next().unwrap_or_default().to_owned(),
                    expected,
                },
            }
        }
        None => Target::Run(copied.clone()),
    };
    // The scripts read the values from there.
    for name in request.variables() {
        if !settings.env.contains(&name) {
            settings.env.push(name);
        }
    }
    let hints = hints(root, &caught.unsaved, &settings);
    let crash = Crash {
        error: caught.error,
        command: copied,
        send: Some(request.packed()),
        requests: caught.requests,
        alone: true,
    };
    reduce::run(
        &ReduceOptions {
            project: root.to_owned(),
            target,
            out: options.out.clone(),
            pick: None,
            config: "tsconfig.json".to_owned(),
            exact: None,
            runner: None,
            record: false,
            crash: Some(crash),
            settings,
        },
        ui,
    )
    .map_err(|err| io::Error::other(format!("{err}{hints}")))
}

/// What the app did with the request.
struct Caught {
    /// What is wrong with the answer. `None` if the app ended instead.
    expected: Option<Expected>,
    /// The error, or the wrong answer.
    error: String,
    /// The answers of APIs and databases.
    requests: Vec<Value>,
    unsaved: Vec<String>,
}

fn record(
    root: &Path,
    line: &str,
    request: &Request,
    settings: &Settings,
    ui: &Ui,
) -> io::Result<Caught> {
    let is_python = python::runs_python(root, line);
    let script = match is_python {
        true => &api::PYTHON,
        false => &api::NODE,
    };
    // Nothing is written into the project.
    let folder = Workspace::new(&api::app_files(script))?;
    let dir = folder.path();
    let limit = Duration::from_secs(settings.timeout);
    ui.info(format!("Starting the app with: {line}"));
    let mut server = Server::start_with(root, line, &settings.env, limit, |command| {
        api::attach_app(command, dir, script);
    })?;
    let before = Notes::read(dir)?.caught.len();
    let body = request.body.as_ref().map(Body::text);
    let answer = server.address.send(
        &http::Request {
            method: &request.method,
            path: &request.path,
            headers: &request.headers,
            body: body.as_deref(),
        },
        limit,
    );
    // Errors are often printed just after the answer.
    thread::sleep(Duration::from_millis(match &answer {
        Ok(answer) if answer.status < 500 => 100,
        _ => 700,
    }));
    let ended = !server.is_up();
    let printed = server.error();
    let notes = Notes::read(dir)?;
    let recording = Recording::read(dir, line)?;
    drop(server);

    let handled = notes.caught.into_iter().nth(before);
    let name = format!("{} {}", request.method, request.path);
    let (expected, error, shown) = match &answer {
        Ok(answer) => {
            let problems = request.expect.problems(answer);
            let Some(problem) = problems.first() else {
                return Err(io::Error::other(format!(
                    "The answer to {name} is as expected ({}), so there is nothing to shrink.",
                    answer.status
                )));
            };
            let Some(expected) = request.expect.wrong(answer) else {
                return Err(io::Error::other(format!(
                    "The answer to {name} is right, but {problem}. Repro can shrink wrong answers \
                     and errors, not slow code."
                )));
            };
            let error = match expected {
                Expected::Status(status) => handled
                    .or_else(|| message(answer))
                    .unwrap_or_else(|| format!("{name} returned {status}")),
                _ => format!("{name} returned {}, but {problem}", answer.status),
            };
            let shown = format!("{} · {problem}", answer.status);
            (Some(expected), error, shown)
        }
        Err(problem) if ended || notes.crashed.is_some() => {
            let error = notes.crashed.or(printed).ok_or_else(|| {
                io::Error::other(format!(
                    "The app ended without an error message after {name}: {problem}."
                ))
            })?;
            (None, error, "the app crashed".to_owned())
        }
        // Python's own server hangs up when the app fails, which counts as a 500.
        Err(problem) if is_python && handled.is_some() => (
            Some(Expected::Status(500)),
            handled.unwrap_or_default(),
            problem.clone(),
        ),
        Err(problem) => {
            return Err(io::Error::other(format!(
                "{name}: {problem}. Repro needs an answer or an error to shrink the code."
            )));
        }
    };
    ui.ok(format!("{name} · {shown}"));
    if !error.starts_with(&name) {
        ui.info(error.lines().next().unwrap_or_default());
    }
    if !recording.exchanges.is_empty() {
        ui.ok(format!(
            "Saved {}. Nothing real is called again",
            count(recording.exchanges.len(), "answer")
        ));
    }
    Ok(Caught {
        expected,
        error,
        requests: recording
            .exchanges
            .iter()
            .map(api::Exchange::write)
            .collect(),
        unsaved: notes.unsaved,
    })
}

/// What to try when the failure does not show up in a copy.
fn hints(root: &Path, unsaved: &[String], settings: &Settings) -> String {
    let mut hints = String::new();
    for name in unsaved {
        hints += &format!("\n  Repro could not save {name}.");
    }
    let names = variables(&root.join(".env"));
    let names: Vec<&String> = names
        .iter()
        .filter(|name| !settings.env.contains(name))
        .collect();
    if !names.is_empty() {
        let shown: Vec<&str> = names.iter().take(5).map(|name| name.as_str()).collect();
        hints += &format!(
            "\n  The copies do not get .env, because it can hold passwords. If the app needs one of \
             its variables ({}{}), set it in this terminal, a test value is enough, and pass it \
             with --env <name>.",
            shown.join(", "),
            if names.len() > shown.len() {
                ", ..."
            } else {
                ""
            }
        );
    } else if settings.env.is_empty() {
        hints += "\n  If the app needs environment variables, pass each one with --env <name>.";
    }
    hints
}

/// The names in a `.env` file, never the values.
fn variables(file: &Path) -> Vec<String> {
    let text = fs::read_to_string(file).unwrap_or_default();
    text.lines()
        .filter_map(|line| line.split_once('='))
        .map(|(name, _)| name.trim().trim_start_matches("export ").trim())
        .filter(|name| {
            !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        })
        .map(str::to_owned)
        .collect()
}
