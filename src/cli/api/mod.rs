//! Save requests to an app with what their answer should be, send them and
//! list what is wrong. `reduce` shrinks the code behind one of them.
//!
//! They are in one file of the project that a team can commit, so passwords
//! and tokens are never written there. Requests only go to this computer.

mod reduce;
mod request;
mod server;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use repro::http::{self, Answer, Local};
use repro::json::Value;
use repro::oracle::api::message_in;
use repro::project::canonical;

use super::args::{Command, Settings, non_empty, parse_header, parse_number, parse_status};
use super::ui::{Color, Style, Ui, count};
use request::{Body, Expect, Request};
use server::Server;

const FILE: &str = ".repro/requests.json";

#[derive(Debug, PartialEq, Eq)]
pub struct ApiOptions {
    /// The project.
    dir: PathBuf,
    action: Action,
}

#[derive(Debug, PartialEq, Eq)]
enum Action {
    List,
    Add(Box<Request>),
    /// Counted from one, as printed.
    Remove(usize),
    Run(RunOptions),
    Reduce(Box<reduce::Options>),
}

#[derive(Debug, PartialEq, Eq)]
struct RunOptions {
    /// Only these, counted from one. All of them if empty.
    numbers: Vec<usize>,
    /// Starts the app instead of the command from last time.
    line: Option<String>,
    /// An app that already runs.
    url: Option<Local>,
    env: Vec<String>,
    /// Seconds for the app to start, and for each answer.
    timeout: u64,
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let action = args.next().unwrap_or_else(|| "list".to_owned());
    if matches!(action.as_str(), "help" | "--help" | "-h") {
        return Ok(Command::Help);
    }
    if !["add", "list", "run", "reduce", "remove"].contains(&action.as_str()) {
        return Err(format!(
            "Choose add, list, run, reduce or remove instead of {action}."
        ));
    }
    let mut dir = PathBuf::from(".");
    let mut words = Vec::new();
    let (mut body, mut headers, mut expect) = (None, Vec::new(), Expect::default());
    let mut run = RunOptions {
        numbers: Vec::new(),
        line: None,
        url: None,
        env: Vec::new(),
        timeout: 60,
    };
    let (mut out, mut settings) = (None, Settings::default());
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match (arg.as_str(), action.as_str()) {
            ("--help" | "-h", _) => return Ok(Command::Help),
            ("--dir", _) => dir = PathBuf::from(value()?),
            ("--header", "add") => headers.push(parse_header(&value()?)?),
            ("--body", "add") => body = Some(read_body(value()?)?),
            ("--status", "add") => expect.status = Some(parse_status(&value()?)?),
            ("--expect", "add") => expect.fields.push(Expect::field(&value()?)?),
            ("--within", "add") => expect.milliseconds = Some(parse_seconds(&value()?)?),
            ("--out", "reduce") => out = Some(PathBuf::from(value()?)),
            ("--run", "run" | "reduce") => run.line = Some(non_empty(&arg, value()?)?),
            ("--url", "run") => run.url = Some(Local::parse(&value()?)?),
            ("--env", "run") => run.env.push(value()?),
            ("--timeout", "run") => run.timeout = parse_number(&arg, &value()?)?,
            (_, "reduce") if settings.read(&arg, &mut value)? => {}
            (option, _) if option.starts_with('-') => {
                return Err(format!("Unknown option for api {action}: {option}"));
            }
            _ => words.push(arg),
        }
    }
    let numbers = || -> Result<Vec<usize>, String> {
        let parts = words.iter().flat_map(|word| word.split(','));
        parts
            .filter(|part| !part.is_empty())
            .map(|part| match part.parse() {
                Ok(number @ 1..) => Ok(number),
                _ => Err(format!("{part} is not the number of a request")),
            })
            .collect()
    };
    let action = match action.as_str() {
        "add" => {
            if words.is_empty() {
                return Err("Say which request, such as \"GET /orders/5\".".to_owned());
            }
            // Without quotes, the method and the address are two arguments.
            let mut request = Request::parse(&words.join(" "), body)?;
            request.headers = headers;
            request.expect = expect;
            if let Some(place) = request.secret() {
                return Err(format!(
                    "Repro does not save passwords and tokens, and {place} looks like one. Write \
                     it as {{{{NAME}}}} and set the environment variable NAME before `repro api run`."
                ));
            }
            Action::Add(Box::new(request))
        }
        "remove" => match numbers()?[..] {
            [number] => Action::Remove(number),
            _ => return Err("Choose the number of one request.".to_owned()),
        },
        "reduce" => match numbers()?[..] {
            [number] => Action::Reduce(Box::new(reduce::Options {
                number,
                out: out.ok_or("Choose a new folder with --out.")?,
                line: run.line,
                settings,
            })),
            _ => {
                return Err(
                    "Choose the number of one request, such as `repro api reduce 2`.".to_owned(),
                );
            }
        },
        "run" => {
            if run.url.is_some() && run.line.is_some() {
                return Err("Choose --run or --url, not both.".to_owned());
            }
            run.numbers = numbers()?;
            Action::Run(run)
        }
        _ => match words.first() {
            Some(extra) => return Err(format!("Unexpected argument: {extra}")),
            None => Action::List,
        },
    };
    Ok(Command::Api(ApiOptions { dir, action }))
}

/// The text itself, or the file after an `@`.
fn read_body(text: String) -> Result<Body, String> {
    match text.strip_prefix('@') {
        Some(file) => fs::read_to_string(file)
            .map(Body::parse)
            .map_err(|err| format!("Cannot read {file}: {err}")),
        None => Ok(Body::parse(text)),
    }
}

/// Milliseconds from seconds such as `2` or `0.5`.
fn parse_seconds(text: &str) -> Result<u64, String> {
    match text.parse::<f64>() {
        Ok(seconds) if (0.001..=86_400.0).contains(&seconds) => Ok((seconds * 1000.0) as u64),
        _ => Err(format!(
            "--within needs seconds, such as 2 or 0.5, not {text}"
        )),
    }
}

/// The file with the requests.
#[derive(Debug, Default, PartialEq, Eq)]
struct Saved {
    /// Starts the app.
    line: Option<String>,
    /// Names of environment variables the app gets.
    env: Vec<String>,
    requests: Vec<Request>,
}

impl Saved {
    fn read(root: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(root.join(FILE)) {
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            read => read?,
        };
        Self::parse(&text).map_err(|err| io::Error::other(format!("Cannot read {FILE}: {err}")))
    }

    fn parse(text: &str) -> Result<Self, String> {
        let saved = Value::parse(text)?;
        let version = Value::Number("1".to_owned());
        if saved.get("version") != Some(&version) {
            return Err("it was made by another version of Repro".to_owned());
        }
        let items = |name: &str| saved.get(name).map(Value::items).unwrap_or_default().iter();
        Ok(Self {
            line: saved.get("run").and_then(Value::as_str).map(str::to_owned),
            env: items("env")
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect(),
            requests: items("requests")
                .enumerate()
                .map(|(at, saved)| {
                    Request::read(saved).map_err(|err| format!("request {}: {err}", at + 1))
                })
                .collect::<Result<_, _>>()?,
        })
    }

    fn write(&self, root: &Path) -> io::Result<()> {
        let mut members = vec![("version".to_owned(), Value::Number("1".to_owned()))];
        if let Some(line) = &self.line {
            members.push(("run".to_owned(), Value::String(line.clone())));
        }
        if !self.env.is_empty() {
            let names = self.env.iter().cloned().map(Value::String).collect();
            members.push(("env".to_owned(), Value::Array(names)));
        }
        let requests = self.requests.iter().map(Request::write).collect();
        members.push(("requests".to_owned(), Value::Array(requests)));
        let file = root.join(FILE);
        fs::create_dir_all(file.parent().expect("inside the project"))?;
        fs::write(file, Value::Object(members).write("  ") + "\n")
    }
}

pub fn run(options: &ApiOptions, ui: &Ui) -> io::Result<()> {
    let root = canonical(&options.dir)
        .map_err(|err| io::Error::other(format!("Cannot open {}: {err}", options.dir.display())))?;
    let mut saved = Saved::read(&root)?;
    match &options.action {
        Action::List => list(&root, &saved, ui),
        Action::Add(request) => {
            let known = saved.requests.iter().position(|r| r.is_same(request));
            let number = match known {
                Some(at) => {
                    saved.requests[at] = (**request).clone();
                    at + 1
                }
                None => {
                    saved.requests.push((**request).clone());
                    saved.requests.len()
                }
            };
            saved.write(&root)?;
            ui.ok(format!(
                "{} request {number} in {FILE}: {} {}",
                if known.is_some() { "Changed" } else { "Saved" },
                request.method,
                request.path
            ));
            ui.info("Send them all with: repro api run");
            Ok(())
        }
        Action::Remove(number) => {
            check_numbers(&[*number], &saved)?;
            let request = saved.requests.remove(number - 1);
            saved.write(&root)?;
            ui.ok(format!("Removed {} {}", request.method, request.path));
            Ok(())
        }
        Action::Run(options) => send_all(&root, saved, options, ui),
        Action::Reduce(options) => reduce::run(&root, &saved, options, ui),
    }
}

fn list(root: &Path, saved: &Saved, ui: &Ui) -> io::Result<()> {
    ui.banner("api", format!("/   {}", root.display()));
    if saved.requests.is_empty() {
        ui.info("No requests are saved here. Add one with: repro api add \"GET /orders/5\"");
        return Ok(());
    }
    let width = name_width(&saved.requests);
    for (at, request) in saved.requests.iter().enumerate() {
        repro::say!(
            "{:>3}  {:<width$}  {}",
            at + 1,
            request.name(),
            request.expect.describe()
        );
    }
    Ok(())
}

fn name_width(requests: &[Request]) -> usize {
    let widths = requests.iter().map(|r| r.name().chars().count());
    widths.max().unwrap_or(0).min(60)
}

fn check_numbers(numbers: &[usize], saved: &Saved) -> io::Result<()> {
    match numbers
        .iter()
        .find(|number| **number > saved.requests.len())
    {
        Some(number) => Err(io::Error::other(format!(
            "There is no request {number}. `repro api list` shows them."
        ))),
        None => Ok(()),
    }
}

/// Where the requests go.
enum App<'a> {
    /// Started here, and started again if it crashes.
    Own {
        /// `None` only while it starts again.
        server: Option<Server>,
        start: Box<dyn Fn() -> io::Result<Server> + 'a>,
    },
    Running(Local),
}

fn send_all(root: &Path, mut saved: Saved, options: &RunOptions, ui: &Ui) -> io::Result<()> {
    ui.banner("api run", format!("/   {}", root.display()));
    if saved.requests.is_empty() {
        return Err(io::Error::other(
            "No requests are saved here. Add one with: repro api add \"GET /orders/5\"",
        ));
    }
    check_numbers(&options.numbers, &saved)?;
    let chosen: Vec<(usize, Request)> = (1..=saved.requests.len())
        .filter(|number| options.numbers.is_empty() || options.numbers.contains(number))
        .map(|number| (number, saved.requests[number - 1].clone()))
        .collect();
    // Before anything starts, because the first requests can change data.
    let mut filled = Vec::new();
    for (number, request) in &chosen {
        filled.push(fill(*number, request)?);
    }

    let limit = Duration::from_secs(options.timeout);
    let env = match options.env.is_empty() {
        true => saved.env.clone(),
        false => options.env.clone(),
    };
    let line = options.line.clone().or_else(|| saved.line.clone());
    let mut app = match &options.url {
        Some(url) if !url.is_open() => {
            return Err(io::Error::other(format!(
                "Nothing listens on port {} of this computer. Start the app first.",
                url.port
            )));
        }
        Some(url) => App::Running(url.clone()),
        None => {
            let line = line.or_else(|| server::command(root)).ok_or_else(|| {
                io::Error::other(format!(
                    "{} If it is running already, use it with --url http://localhost:3000.",
                    server::NO_COMMAND
                ))
            })?;
            ui.info(format!("Starting the app with: {line}"));
            let start = {
                let (line, env) = (line.clone(), env.clone());
                Box::new(move || Server::start(root, &line, &env, limit))
            };
            let server = start()?;
            ui.ok(format!("It listens on port {}", server.address.port));
            // A command Repro found itself can be another one on the computer of
            // a colleague, such as `python3`, so only a given one is kept.
            let given = options.line.clone().or_else(|| saved.line.clone());
            if (&saved.line, &saved.env) != (&given, &env) {
                saved.line = given;
                saved.env = env;
                saved.write(root)?;
            }
            App::Own {
                server: Some(server),
                start,
            }
        }
    };

    ui.blank();
    let style = Style::for_stdout();
    let width = name_width(&chosen.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>());
    let mut failed = 0;
    for ((number, request), filled) in chosen.iter().zip(&filled) {
        let result = ask(&mut app, filled, limit)?;
        let (mark, color) = match result.problems.is_empty() {
            true => ("✓", Color::Good),
            false => ("✗", Color::Bad),
        };
        let status = result.status.map_or("-".to_owned(), |s| s.to_string());
        let mut problems = result.problems.iter();
        let first = problems.next().cloned();
        repro::say!(
            "{} {number:>2}  {:<width$}  {status:<3}  {}",
            style.paint(color, mark),
            request.name(),
            match &first {
                Some(problem) => style.paint(Color::Bad, problem),
                None => style.paint(Color::Dim, format!("{} ms", result.milliseconds)),
            }
        );
        for more in problems.chain(&result.error) {
            repro::say!("{:width$}{more}", "", width = width + 13);
        }
        failed += usize::from(first.is_some());
    }
    ui.blank();
    let all = count(chosen.len(), "request");
    match failed {
        0 => {
            ui.ok(match chosen.len() {
                1 => "The answer is as expected".to_owned(),
                _ => format!("{all}, and every answer is as expected"),
            });
            Ok(())
        }
        failed => {
            // Another program's code can't be read.
            if options.url.is_none() {
                ui.info(
                    "Shrink the code behind one with: repro api reduce <number> --out <folder>",
                );
            }
            Err(io::Error::other(format!("{failed} of {all} failed")))
        }
    }
}

/// The request with the values of its `{{NAME}}`s.
fn fill(number: usize, request: &Request) -> io::Result<Request> {
    let names = request.variables();
    if let Some(name) = names.iter().find(|name| std::env::var(name).is_err()) {
        return Err(io::Error::other(format!(
            "Request {number} needs the environment variable {name}. Set it in this terminal first."
        )));
    }
    request
        .filled(|name| std::env::var(name).ok())
        .map_err(|err| io::Error::other(format!("Request {number}: {err}")))
}

struct Outcome {
    status: Option<u16>,
    milliseconds: u128,
    problems: Vec<String>,
    /// What the app said about it.
    error: Option<String>,
}

fn ask(app: &mut App, request: &Request, limit: Duration) -> io::Result<Outcome> {
    let address = match app {
        App::Own { server, start } => {
            if !server.as_mut().is_some_and(Server::is_up) {
                // What is left of it can still have a port the app needs.
                drop(server.take());
            }
            let server = match server {
                Some(server) => server,
                None => server.insert(start()?),
            };
            server.forget();
            server.address.clone()
        }
        App::Running(address) => address.clone(),
    };
    let body = request.body.as_ref().map(Body::text);
    let send = || {
        let request = http::Request {
            method: &request.method,
            path: &request.path,
            headers: &request.headers,
            body: body.as_deref(),
        };
        address.send(&request, limit)
    };
    let mut answer = send();
    // A development server builds a route when it is first asked for. Asking
    // again is only safe for a request that changes nothing.
    if matches!(request.method.as_str(), "GET" | "HEAD")
        && answer
            .as_ref()
            .is_ok_and(|a| request.expect.slow(a).is_some())
    {
        answer = send();
    }
    let problems = match &answer {
        Ok(answer) => request.expect.problems(answer),
        Err(problem) => vec![problem.clone()],
    };
    let printed = match app {
        App::Own {
            server: Some(server),
            ..
        } if !problems.is_empty() => server.error(),
        _ => None,
    };
    let answer = answer.ok();
    let is_failure = answer.as_ref().is_some_and(|a| a.status >= 400);
    let error = match printed {
        // It could belong to something else if the request worked.
        Some(error) if is_failure || answer.is_none() => Some(error),
        _ if is_failure && !problems.is_empty() => answer.as_ref().and_then(message),
        _ => None,
    };
    Ok(Outcome {
        status: answer.as_ref().map(|a| a.status),
        milliseconds: answer.as_ref().map_or(0, |a| a.time.as_millis()),
        problems,
        error,
    })
}

fn message(answer: &Answer) -> Option<String> {
    let json = request::json(answer)?;
    let text = match json.get("detail").map(Value::items) {
        // FastAPI: `{"detail": [{"loc": ["body", "id"], "msg": "..."}]}`
        Some([first, ..]) => {
            let place = first.get("loc").map(Value::items).unwrap_or_default();
            let place: Vec<&str> = place.iter().filter_map(Value::as_str).collect();
            format!("{}: {}", place.join("."), first.get("msg")?.as_str()?)
        }
        _ => message_in(&json)?.to_owned(),
    };
    Some(text.lines().next()?.chars().take(200).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(args: &[&str]) -> Result<ApiOptions, String> {
        match parse(args.iter().map(|arg| (*arg).to_owned()))? {
            Command::Api(options) => Ok(options),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn reads_the_documented_commands() {
        let options = read(&[
            "add",
            "POST /cart",
            "--body",
            r#"{"id": 5}"#,
            "--header",
            "X-Shop: tea",
            "--status",
            "201",
            "--expect",
            "total=number",
            "--within",
            "0.5",
            "--dir",
            "shop",
        ])
        .unwrap();
        assert_eq!(options.dir, PathBuf::from("shop"));
        let Action::Add(request) = options.action else {
            panic!("not add");
        };
        assert_eq!(
            request.expect.describe(),
            "201 · total=number · at most 500 ms"
        );
        assert_eq!(request.headers, [("X-Shop".to_owned(), "tea".to_owned())]);
        assert!(matches!(request.body, Some(Body::Json(_))));
        assert_eq!(read(&["add", "GET", "/a"]), read(&["add", "/a"]));
        assert_eq!(read(&[]), read(&["list"]));
        assert_eq!(read(&["remove", "2"]).unwrap().action, Action::Remove(2));
        let options = read(&["run", "1,3", "4", "--run", "node a.js", "--env", "KEY"]).unwrap();
        let Action::Run(run) = options.action else {
            panic!("not run");
        };
        assert_eq!(
            (run.numbers, run.env),
            (vec![1, 3, 4], vec!["KEY".to_owned()])
        );
        assert_eq!(run.line.as_deref(), Some("node a.js"));
    }

    #[test]
    fn explains_incorrect_arguments() {
        for (args, expected) in [
            (&["send"][..], "add, list, run, reduce or remove"),
            (&["add"], "Say which request"),
            (
                &["add", "/a", "--url", "http://localhost"],
                "Unknown option for api add: --url",
            ),
            (&["add", "/a", "--header", "Cookie: a=1"], "{{NAME}}"),
            (&["add", "/a", "--within", "0"], "--within needs seconds"),
            (
                &["add", "/a", "--body", "@no-such-file"],
                "Cannot read no-such-file",
            ),
            (&["run", "0"], "not the number"),
            (
                &["run", "--url", "https://example.com"],
                "not an address on this computer",
            ),
            (
                &["run", "--url", "http://localhost:1", "--run", "x"],
                "not both",
            ),
            (&["remove"], "one request"),
            (&["reduce", "--out", "x"], "repro api reduce 2"),
            (&["reduce", "1"], "--out"),
            (
                &["reduce", "1", "--url", "x"],
                "Unknown option for api reduce",
            ),
            (&["list", "x"], "Unexpected argument: x"),
        ] {
            let message = read(args).unwrap_err();
            assert!(message.contains(expected), "{args:?}: {message}");
        }
    }

    #[test]
    fn reads_the_message_of_an_answer() {
        let read = |body: &str| {
            message(&Answer {
                status: 422,
                headers: Vec::new(),
                body: body.into(),
                time: Duration::ZERO,
            })
        };
        let fastapi = r#"{"detail": [{"loc": ["body", "id"], "msg": "Field required"}]}"#;
        assert_eq!(read(fastapi).as_deref(), Some("body.id: Field required"));
        let plain = r#"{"error": {"message": "No tea\nat a.js"}}"#;
        assert_eq!(read(plain).as_deref(), Some("No tea"));
        assert_eq!(read("<p>"), None);
    }

    #[test]
    fn explains_a_broken_file() {
        for (text, expected) in [
            ("{", "Invalid JSON"),
            ("{}", "another version"),
            (
                r#"{"version": 1, "requests": [{"request": "/a"}, {}]}"#,
                "request 2: ",
            ),
            (
                r#"{"version": 1, "requests": [{"request": "/a", "expect": {"status": "x"}}]}"#,
                "\"status\"",
            ),
        ] {
            let message = Saved::parse(text).unwrap_err();
            assert!(message.contains(expected), "{text}: {message}");
        }
    }
}
