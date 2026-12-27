//! Start the app of a project and find out where it listens.

use std::fs;
use std::io;
use std::net::TcpListener;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use repro::http::Local;
use repro::json::Value;
use repro::oracle;
use repro::project::PackageManager;
use repro::python;
use repro::runner::App;

/// Stands for a free port in a command.
const PORT: &str = "{port}";

/// Ports of databases. An app that prints one of these is not listening on it.
const DATABASES: &[u16] = &[1433, 1521, 3306, 5432, 6379, 9200, 11211, 27017];

pub struct Server {
    app: App,
    pub address: Local,
}

impl Server {
    /// Start `line` in the project itself, where its settings and data are.
    pub fn start(root: &Path, line: &str, env: &[String], limit: Duration) -> io::Result<Self> {
        let port = free_port()?;
        let command = line.replace(PORT, &port.to_string());
        let mut command = oracle::shell(&command, root, env);
        python::activate(&mut command, root);
        // The names Node.js servers, Flask and Uvicorn read.
        for name in ["PORT", "FLASK_RUN_PORT", "UVICORN_PORT"] {
            if !env.iter().any(|given| given == name) {
                command.env(name, port.to_string());
            }
        }
        command
            .env("PYTHONUNBUFFERED", "1")
            .env("PYTHONIOENCODING", "utf-8");
        let mut server = Self {
            app: App::start(&mut command)?,
            address: Local::new(port),
        };
        server.wait(line, limit)?;
        Ok(server)
    }

    /// Wait until the app listens, on the port it was given or on its own.
    fn wait(&mut self, line: &str, limit: Duration) -> io::Result<()> {
        let end = Instant::now() + limit;
        let given = self.address.clone();
        let mut printed_since = None;
        loop {
            let printed = self.app.printed();
            if !self.app.is_running() {
                thread::sleep(Duration::from_millis(100));
                return Err(io::Error::other(format!(
                    "The app stopped before it listened. It was started with: {line}\n{}{}",
                    last_lines(&self.app.printed()),
                    "\n  Start it another way with --run \"<command>\". If it is running already, \
                     use it with --url http://localhost:3000."
                )));
            }
            if given.is_open() {
                self.address = given;
                return Ok(());
            }
            // Another program could have the address the app wanted. Then the
            // app stops soon.
            match (!line.contains(PORT))
                .then(|| listening(&printed))
                .flatten()
            {
                Some(own) if own.is_open() => {
                    let since = *printed_since.get_or_insert_with(Instant::now);
                    if since.elapsed() > Duration::from_millis(700) {
                        self.address = own;
                        return Ok(());
                    }
                }
                _ => printed_since = None,
            }
            if Instant::now() > end {
                return Err(io::Error::other(format!(
                    "The app did not listen within {} s. It was started with: {line}\n{}\n  Repro \
                     sets PORT and reads the address the app prints. If it needs its port another \
                     way, write {PORT} in --run. Or start the app yourself and use it with --url \
                     http://localhost:3000.",
                    limit.as_secs(),
                    last_lines(&printed)
                )));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn is_running(&mut self) -> bool {
        self.app.is_running()
    }

    pub fn forget(&mut self) {
        self.app.forget();
    }

    /// The error the app printed since [`Server::forget`].
    pub fn error(&mut self) -> Option<String> {
        // It can arrive a little after the answer.
        thread::sleep(Duration::from_millis(60));
        error_in(&oracle::clean(&self.app.printed(), &[]))
    }
}

fn free_port() -> io::Result<u16> {
    Ok(TcpListener::bind("127.0.0.1:0")?.local_addr()?.port())
}

/// The address an app says it listens on.
fn listening(printed: &str) -> Option<Local> {
    let printed = oracle::clean(printed, &[]);
    let address = printed.match_indices("http://").find_map(|(at, _)| {
        let rest = &printed[at..];
        let end = rest
            .find(|c: char| c.is_whitespace() || "\"'<>),".contains(c))
            .unwrap_or(rest.len());
        let found = Local::parse(rest[..end].trim_end_matches(['.', ':'])).ok()?;
        Some(Local::new(found.port))
    });
    // `Server listening on port 3000`
    let port = || {
        let lower = printed.to_ascii_lowercase();
        lower.match_indices("port").find_map(|(at, _)| {
            let digits: String = lower[at + 4..]
                .trim_start_matches([' ', ':', '='])
                .chars()
                .take_while(char::is_ascii_digit)
                .collect();
            let port = digits.parse().ok()?;
            (port >= 80 && !DATABASES.contains(&port)).then(|| Local::new(port))
        })
    };
    address.or_else(port)
}

/// The line that names an error, such as `TypeError: x is undefined`. The
/// last one is the one that was not handled.
fn error_in(printed: &str) -> Option<String> {
    let names_error = |line: &&str| {
        let name = line.split([':', ' ']).next().unwrap_or_default();
        let name = name.rsplit('.').next().unwrap_or_default();
        name.chars().next().is_some_and(char::is_uppercase)
            && (name.ends_with("Error") || name.ends_with("Exception"))
    };
    let found = printed
        .lines()
        .map(|line| {
            let line = line.trim();
            // Node.js writes an error without a stack as `[TypeError: x] {`.
            let plain = line
                .strip_prefix('[')
                .and_then(|line| line.trim_end_matches([' ', '{']).strip_suffix(']'));
            plain
                .unwrap_or(line)
                .trim_start_matches("Uncaught ")
                .trim_start_matches("⨯ ")
        })
        .rfind(names_error)?;
    Some(found.chars().take(200).collect())
}

/// The end of what the app printed, indented.
fn last_lines(printed: &str) -> String {
    let printed = oracle::clean(printed, &[]);
    let lines: Vec<&str> = printed.lines().filter(|l| !l.trim().is_empty()).collect();
    let start = lines.len().saturating_sub(12);
    let lines = lines[start..].iter();
    lines
        .map(|line| format!("  | {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The command that starts the app, if the project shows one.
pub fn command(root: &Path) -> Option<String> {
    script(root).or_else(|| python_server(root))
}

fn script(root: &Path) -> Option<String> {
    let manifest = fs::read_to_string(root.join("package.json")).ok()?;
    let manifest = Value::parse(&manifest).ok()?;
    let scripts = manifest.get("scripts")?;
    let name = ["dev", "start"]
        .into_iter()
        .find(|name| scripts.get(name).is_some())?;
    let manager = PackageManager::find(root).unwrap_or(PackageManager::Npm);
    Some(manager.run_script(name))
}

fn python_server(root: &Path) -> Option<String> {
    // Only Windows and virtual environments are sure to have `python`.
    let python = match cfg!(windows) || python::has_environment(root) {
        true => "python",
        false => "python3",
    };
    if root.join("manage.py").is_file() {
        return Some(format!(
            "{python} manage.py runserver 127.0.0.1:{PORT} --noreload"
        ));
    }
    let names = ["main", "app", "server", "api", "wsgi", "asgi", "run"];
    let folders = ["", "app/", "src/"];
    let files = folders
        .iter()
        .flat_map(|folder| names.iter().map(move |name| format!("{folder}{name}")))
        .chain(["app/__init__".to_owned()]);
    for file in files {
        let Ok(code) = fs::read_to_string(root.join(format!("{file}.py"))) else {
            continue;
        };
        let module = file.trim_end_matches("/__init__").replace('/', ".");
        for (class, asgi) in [
            ("Flask", false),
            ("FastAPI", true),
            ("Starlette", true),
            ("Quart", true),
        ] {
            if let Some(name) = made(&code, class) {
                return Some(match asgi {
                    true => format!("{python} -m uvicorn {module}:{name} --port {PORT}"),
                    false => format!("{python} -m flask --app {module}:{name} run --port {PORT}"),
                });
            }
        }
    }
    None
}

/// `app` from a line `app = Flask(__name__)`.
fn made<'a>(code: &'a str, class: &str) -> Option<&'a str> {
    code.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        // `app: FastAPI = FastAPI()`
        let name = name.split(':').next()?;
        let rest = value.trim_start().strip_prefix(class)?;
        let is_name = !name.starts_with(' ')
            && name
                .trim_end()
                .chars()
                .all(|c| c.is_alphanumeric() || c == '_');
        (is_name && rest.starts_with('(')).then(|| name.trim_end())
    })
}

#[cfg(test)]
mod tests {
    use repro::project::{Files, Workspace};

    use super::*;

    #[test]
    fn finds_where_an_app_listens() {
        let port = |printed: &str| listening(printed).map(|local| local.port);
        assert_eq!(
            port("  - Local:   \u{1b}[36mhttp://localhost:\u{1b}[1m3001\u{1b}[22m/\n"),
            Some(3001)
        );
        assert_eq!(
            port("INFO: Uvicorn running on http://0.0.0.0:8000 (Press CTRL+C)"),
            Some(8000)
        );
        assert_eq!(
            port("API is http://api.example.com\nServer listening on port 4000."),
            Some(4000)
        );
        assert_eq!(port("Connected to Postgres on port 5432"), None);
        assert_eq!(port("import report, support 12"), None);
    }

    #[test]
    fn finds_the_error_an_app_printed() {
        let node = "TypeError: no email\n    at contact (a.js:1:2) {\n  code: 1\n}\n";
        assert_eq!(error_in(node).as_deref(), Some("TypeError: no email"));
        let python = "KeyError: 'a'\n\nDuring handling:\n  File \"a.py\"\nshop.errors.EmptyCart: x\nfastapi.exceptions.ResponseValidationError: 1 error\n";
        assert_eq!(
            error_in(python).as_deref(),
            Some("fastapi.exceptions.ResponseValidationError: 1 error")
        );
        let short = "[TypeError: fetch failed] {\n  [cause]: Error: connect ECONNREFUSED\n}";
        assert_eq!(error_in(short).as_deref(), Some("TypeError: fetch failed"));
        assert_eq!(error_in("GET /a 200\nno Error here"), None);
    }

    #[test]
    fn finds_the_command_that_starts_an_app() {
        let find = |files: &[(&str, &str)]| {
            let files: Files = files
                .iter()
                .map(|(name, text)| ((*name).to_owned(), text.as_bytes().into()))
                .collect();
            command(Workspace::new(&files).unwrap().path())
        };
        let package = r#"{"scripts": {"start": "node a.js", "dev": "next dev"}}"#;
        assert_eq!(find(&[("package.json", package)]).unwrap(), "npm run dev");
        assert_eq!(
            find(&[
                ("package.json", r#"{"scripts": {"start": "x"}}"#),
                ("yarn.lock", "")
            ])
            .unwrap(),
            "yarn run start"
        );
        let has = |files: &[(&str, &str)], end: &str| {
            let found = find(files).unwrap();
            assert!(
                found.starts_with("python") && found.ends_with(end),
                "{found}"
            );
        };
        has(
            &[(
                "app.py",
                "from flask import Flask\nshop = Flask(__name__)\n",
            )],
            " -m flask --app app:shop run --port {port}",
        );
        has(
            &[("app/main.py", "app: FastAPI = FastAPI()\n")],
            " -m uvicorn app.main:app --port {port}",
        );
        has(
            &[("manage.py", "")],
            " manage.py runserver 127.0.0.1:{port} --noreload",
        );
        assert_eq!(find(&[("main.py", "print('tea')\n")]), None);
    }
}
