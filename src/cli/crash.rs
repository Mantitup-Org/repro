//! Show an error that `npm/repro/catch.cjs` caught in a running app again, and
//! reduce it.
//!
//! The catcher saved the request that failed and the API answers the app got.
//! Here the app starts in a copy of the project and gets the same request and
//! the same answers.

use std::fs;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};

use repro::json::Value;
use repro::oracle::api::{Expected, Request};
use repro::project::canonical;

use super::args::{ReduceOptions, Settings, Target};
use super::ui::{Ui, count};
use super::{cloud, reduce};

/// Where the catcher keeps its files, inside the project.
const FOLDER: &str = ".repro/crashes";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrashOptions {
    pub project: PathBuf,
    /// The id of a crash, or its file. Without one, all of them are listed.
    pub crash: Option<String>,
    pub out: Option<PathBuf>,
    /// Starts the app instead of the saved command.
    pub run: Option<String>,
    /// Replace headers of the request, such as a test sign-in.
    pub headers: Vec<(String, String)>,
    pub settings: Settings,
}

/// What a check needs to show the crash.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crash {
    /// The error message in the running app.
    pub error: String,
    pub command: String,
    pub send: Option<Value>,
    pub requests: Vec<Value>,
}

impl Crash {
    /// Whether `text` holds the same message. Numbers may differ, and so may
    /// the name of the function in a bundled app.
    pub fn is_same(&self, text: &str) -> bool {
        let first = message(&self.error);
        // Nothing but the status was known.
        first.contains(" returned ") || plain(text).contains(&plain(&first))
    }
}

/// The error without the function it came from.
fn message(error: &str) -> String {
    let line = error.lines().next().unwrap_or_default().trim();
    match line.rfind(" (in ") {
        Some(at) if line.ends_with(')') => line[..at].to_owned(),
        _ => line.to_owned(),
    }
}

fn plain(text: &str) -> String {
    text.chars().filter(|c| !c.is_ascii_digit()).collect()
}

pub fn run(options: &CrashOptions, ui: &Ui) -> io::Result<()> {
    let root = canonical(&options.project).map_err(|err| {
        io::Error::other(format!("Cannot open {}: {err}", options.project.display()))
    })?;
    let Some(name) = &options.crash else {
        return list(&root, ui);
    };
    let out = options
        .out
        .clone()
        .ok_or_else(|| io::Error::other("Choose a new folder with --out."))?;
    let (saved, from_cloud) = open(&root, name, ui)?;
    let crash = read(&saved, options, &root)?;
    let route = field(&saved, "route");
    ui.info(format!(
        "{}{}",
        message(&crash.error),
        match route.as_str() {
            "" => String::new(),
            route => format!(" · {route}"),
        }
    ));
    if from_cloud && options.run.is_none() {
        allow(&crash.command)?;
    }

    let target = match (&crash.send, saved.get("status")) {
        (Some(send), Some(Value::Number(status))) => Target::Request {
            line: crash.command.clone(),
            request: Request::parse(
                &format!("{} {}", field(send, "method"), field(send, "url")),
                Expected::Status(status.parse().map_err(io::Error::other)?),
            )
            .map_err(io::Error::other)?,
        },
        _ => Target::Run(crash.command.clone()),
    };
    let hints = hints(&saved, &crash, options);
    reduce::run(
        &ReduceOptions {
            project: root,
            target,
            out,
            pick: None,
            config: "tsconfig.json".to_owned(),
            exact: None,
            runner: None,
            record: false,
            crash: Some(crash),
            settings: options.settings.clone(),
        },
        ui,
    )
    .map_err(|err| io::Error::other(format!("{err}{hints}")))
}

/// The saved crash, and whether it came from Repro Pro.
fn open(root: &Path, name: &str, ui: &Ui) -> io::Result<(Value, bool)> {
    let is_id = name.len() == 10 && name.bytes().all(|b| b.is_ascii_hexdigit());
    let file = match is_id {
        true => root.join(FOLDER).join(format!("{name}.json")),
        false => PathBuf::from(name),
    };
    if is_id && !file.is_file() {
        let saved = cloud::crash(name, ui).map_err(io::Error::other)?;
        return Ok((saved, true));
    }
    let text = fs::read_to_string(&file)
        .map_err(|err| io::Error::other(format!("Cannot read {}: {err}", file.display())))?;
    let saved = Value::parse(&text)
        .map_err(|err| io::Error::other(format!("Cannot read {}: {err}", file.display())))?;
    Ok((saved, false))
}

fn read(saved: &Value, options: &CrashOptions, root: &Path) -> io::Result<Crash> {
    let error = saved.get("error").map(|error| field(error, "text"));
    let (Some(error), Some(Value::Number(_))) = (error, saved.get("version")) else {
        return Err(io::Error::other("This is not a crash Repro saved."));
    };
    let command = match &options.run {
        Some(line) => line.clone(),
        None => {
            let line = field(saved, "command");
            check_command(&line, root).map_err(|reason| {
                io::Error::other(format!(
                    "The app was started with `{line}`, but {reason}. \
                     Say how to start it here, such as --run \"node src/server.js\"."
                ))
            })?;
            line
        }
    };
    let mut send = saved.get("send").cloned();
    if let Some(Value::Object(members)) = &mut send
        && let Some((_, Value::Array(headers))) =
            members.iter_mut().find(|(name, _)| name == "headers")
    {
        for (name, value) in &options.headers {
            headers.retain(|header| {
                let sent = header.items().first().and_then(Value::as_str);
                !sent.is_some_and(|sent| sent.eq_ignore_ascii_case(name))
            });
            headers.push(Value::Array(vec![
                Value::String(name.clone()),
                Value::String(value.clone()),
            ]));
        }
    }
    Ok(Crash {
        error,
        command,
        send,
        requests: saved
            .get("requests")
            .map(|requests| requests.items().to_vec())
            .unwrap_or_default(),
    })
}

/// A saved command may only start a file of this project. It can come from
/// another computer, and a shell runs it.
fn check_command(line: &str, root: &Path) -> Result<(), String> {
    let plain = |word: &str| {
        word.chars()
            .all(|c| c.is_ascii_alphanumeric() || "./:=@,+-_".contains(c))
    };
    let mut words = line.split(' ');
    if words.next() != Some("node") || !line.split(' ').all(plain) {
        return Err("Repro only starts plain `node` commands by itself".to_owned());
    }
    let script = words
        .find(|word| !word.starts_with('-'))
        .ok_or("it names no file")?;
    let loads = |word: &str| {
        let name = word.split('=').next().unwrap_or_default();
        matches!(
            name,
            "-e" | "--eval"
                | "-p"
                | "--print"
                | "-pe"
                | "-r"
                | "--require"
                | "--import"
                | "--loader"
                | "--experimental-loader"
                | "--env-file"
                | "-c"
                | "--check"
        )
    };
    if line
        .split(' ')
        .take_while(|word| *word != script)
        .any(loads)
    {
        return Err("it loads other code first".to_owned());
    }
    let file = canonical(&root.join(script)).map_err(|_| format!("{script} is not here"))?;
    if !file.starts_with(root) {
        return Err(format!("{script} is outside the project"));
    }
    // Build output is not copied, because the source is what has the bug.
    if script
        .trim_start_matches("./")
        .split('/')
        .any(|part| matches!(part, "dist" | "build" | "out" | "node_modules"))
    {
        return Err(format!("{script} is not source code"));
    }
    Ok(())
}

fn allow(command: &str) -> io::Result<()> {
    if !io::stdin().is_terminal() {
        return Err(io::Error::other(format!(
            "This crash came from Repro Pro. To start the app, repeat its command: --run \"{command}\""
        )));
    }
    match cloud::ask(&format!(
        "This crash came from Repro Pro. Start the app here with `{command}`?"
    )) {
        true => Ok(()),
        false => Err(io::Error::other("Nothing was started.")),
    }
}

/// What to try when the failure does not show up here.
fn hints(saved: &Value, crash: &Crash, options: &CrashOptions) -> String {
    let mut hints = String::new();
    let headers = crash.send.as_ref().and_then(|send| send.get("headers"));
    let hidden: Vec<&str> = headers
        .map(Value::items)
        .unwrap_or_default()
        .iter()
        .filter_map(|header| match header.items() {
            [name, value] if value.as_str() == Some("REDACTED") => name.as_str(),
            _ => None,
        })
        .collect();
    if !hidden.is_empty() {
        hints += &format!(
            "\n  The saved request has no real {}. If the app checks it, give a test value: \
             --header \"{}: ...\"",
            hidden.join(" or "),
            hidden[0]
        );
    }
    for name in saved.get("missing").map(Value::items).unwrap_or_default() {
        hints += &format!(
            "\n  The answer to {} was too large to save, or never came.",
            clean(name.as_str().unwrap_or_default())
        );
    }
    if options.settings.env.is_empty() {
        hints += "\n  If the app needs environment variables, pass each one with --env <name>.";
    }
    hints
}

fn list(root: &Path, ui: &Ui) -> io::Result<()> {
    let mut found: Vec<Value> = match fs::read_dir(root.join(FOLDER)) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => Vec::new(),
        entries => entries?
            .filter_map(|entry| fs::read_to_string(entry.ok()?.path()).ok())
            .filter_map(|text| Value::parse(&text).ok())
            .filter(|crash| crash.get("error").is_some())
            .collect(),
    };
    ui.banner("crash", format!("/   {}", root.display()));
    if found.is_empty() {
        ui.info(
            "No crash was caught here. Start your app with: \
             node --require @mantitup/repro/catch server.js",
        );
        return Ok(());
    }
    found.sort_by_key(|crash| std::cmp::Reverse(field(crash, "time")));
    ui.ok(count(found.len(), "error"));
    for crash in &found {
        let error = crash.get("error").map(|error| field(error, "text"));
        repro::say!(
            "{}  {}  {}",
            field(crash, "id"),
            message(&error.unwrap_or_default()),
            field(crash, "route")
        );
    }
    ui.info("Reproduce one with: repro crash <project> <id> --out <folder>");
    Ok(())
}

fn field(value: &Value, name: &str) -> String {
    clean(value.get(name).and_then(Value::as_str).unwrap_or_default())
}

/// Without characters that could change the terminal.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_only_files_of_the_project() {
        let root = canonical(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        let check = |line: &str| check_command(line, &root);
        assert_eq!(check("node examples/checkout.cjs"), Ok(()));
        assert_eq!(
            check("node --max-old-space-size=512 ./examples/checkout.cjs --port=80"),
            Ok(())
        );
        for line in [
            "",
            "node",
            "rm -rf examples/checkout.cjs",
            "node examples/checkout.cjs; ls",
            "node examples/checkout.cjs && ls",
            "node examples/checkout.cjs $(ls)",
            "node examples/checkout.cjs\nls",
            "node -e examples/checkout.cjs",
            "node --eval=ls examples/checkout.cjs",
            "node --require ./other.js examples/checkout.cjs",
            "node examples/missing.cjs",
            "node ../../../Cargo.toml",
            "node -",
        ] {
            assert!(check(line).is_err(), "{line}");
        }
    }

    #[test]
    fn recognizes_the_same_error() {
        let crash = |error: &str| Crash {
            error: error.to_owned(),
            command: String::new(),
            send: None,
            requests: Vec::new(),
        };
        let text = "POST http://localhost/a returned 500\nTypeError: no row 17 (in b)";
        assert!(crash("TypeError: no row 5 (in total)").is_same(text));
        assert!(crash("POST returned 500").is_same(text));
        assert!(!crash("RangeError: no row 5").is_same(text));
    }
}
