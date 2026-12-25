//! Errors of a running app, from catching them to a small reproduction. The
//! examples need only Node.js.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use repro::project::{Files, Workspace};

fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A server that prints its address, stopped when dropped.
struct Server(Child, String);

impl Server {
    fn start(command: &mut Command) -> Self {
        let mut child = command
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut address = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        Self(child, address.trim().to_owned())
    }

    fn api() -> Self {
        let script = repository().join("examples/receipts-api.mjs");
        Self::start(Command::new("node").arg(script).arg("0"))
    }

    /// Send a request and return the whole answer, which is empty if the
    /// server crashed.
    fn ask(&self, request: &str, body: &str) -> String {
        let host = self.1.trim_start_matches("http://");
        let mut stream = TcpStream::connect(host).unwrap();
        let length = body.len();
        write!(
            stream,
            "{request} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\
             Authorization: Bearer visitor-token-1234\r\nCookie: sid=visitor-cookie-1234\r\n\
             Content-Type: application/json\r\nContent-Length: {length}\r\n\r\n{body}"
        )
        .unwrap();
        let mut answer = String::new();
        let _ = stream.read_to_string(&mut answer);
        answer
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// An app in its own folder with the catcher installed.
struct App(Workspace);

impl App {
    fn new(files: &[(&str, &str)]) -> Self {
        let app = Self(Workspace::new(&Files::new()).unwrap());
        for (name, content) in files {
            let file = app.dir().join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content).unwrap();
        }
        let package = app.dir().join("node_modules/@mantitup/repro");
        fs::create_dir_all(package.join("lib")).unwrap();
        for (from, to) in [
            ("npm/repro/package.json", "package.json"),
            ("npm/repro/catch.cjs", "catch.cjs"),
            ("src/oracle/api.cjs", "lib/api.cjs"),
        ] {
            fs::copy(repository().join(from), package.join(to)).unwrap();
        }
        app
    }

    fn delivery() -> Self {
        let read = |name: &str| {
            fs::read_to_string(repository().join("examples/delivery").join(name)).unwrap()
        };
        let names = [
            "package.json",
            "src/server.js",
            "src/orders.js",
            "src/labels.js",
            "src/quotes.js",
        ];
        let files: Vec<(&str, String)> = names.iter().map(|name| (*name, read(name))).collect();
        let files: Vec<(&str, &str)> = files.iter().map(|(n, c)| (*n, c.as_str())).collect();
        Self::new(&files)
    }

    fn dir(&self) -> PathBuf {
        self.0.path().join("app")
    }

    fn node(&self, args: &[&str]) -> Command {
        let mut node = Command::new("node");
        node.args(["--require", "@mantitup/repro/catch"])
            .args(args)
            .current_dir(self.dir())
            .env("PORT", "0")
            .env_remove("REPRO_KEY");
        node
    }

    /// The saved crashes, once there are `count`.
    fn crashes(&self, count: usize) -> Vec<(String, String)> {
        let folder = self.dir().join(".repro/crashes");
        let end = Instant::now() + Duration::from_secs(10);
        loop {
            let mut found: Vec<(String, String)> = fs::read_dir(&folder)
                .into_iter()
                .flatten()
                .filter_map(|entry| {
                    let path = entry.unwrap().path();
                    let id = path.file_stem()?.to_str()?.to_owned();
                    (path.extension()? == "json").then(|| (id, fs::read_to_string(path).unwrap()))
                })
                .filter(|(_, text)| text.ends_with("}\n"))
                .collect();
            found.sort();
            if found.len() >= count || Instant::now() > end {
                assert_eq!(found.len(), count);
                return found;
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn reproduce(&self, id: &str, more: &[&str]) -> (PathBuf, Output) {
        let out = self.0.path().join("small");
        let output = Command::new(env!("CARGO_BIN_EXE_repro"))
            .arg("crash")
            .arg(self.dir())
            .arg(id)
            .args(more)
            .arg("--out")
            .arg(&out)
            .output()
            .unwrap();
        (out, output)
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_failed_request_becomes_a_small_reproduction() {
    let app = App::delivery();
    let api = Server::api();
    let server = Server::start(app.node(&["src/server.js"]).env("API_URL", &api.1));
    assert!(server.ask("GET /health", "").contains("200 OK"));
    let label = r#"{"orderId":5,"carrier":"express","password":"visitor-password"}"#;
    for _ in 0..2 {
        assert!(server.ask("POST /labels?key=1", label).contains(" 500 "));
    }
    // Another order gets through.
    let other = label.replace('5', "4");
    assert!(
        server
            .ask("POST /labels", &other)
            .contains("mina@example.com")
    );

    let crashes = app.crashes(1);
    let (id, saved) = &crashes[0];
    for secret in [
        "visitor-token",
        "visitor-cookie",
        "visitor-password",
        "correct-horse",
        "token-of-this-visit",
        "cookie-of-this",
    ] {
        assert!(!saved.contains(secret), "{secret} in {saved}");
    }
    assert!(saved.contains("(in contact)"), "{saved}");
    drop((api, server));

    let list = Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg("crash")
        .arg(app.dir())
        .output()
        .unwrap();
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    assert!(list.contains(id) && list.contains("POST /labels"), "{list}");

    // The API is gone, and here the app has another address for it.
    // How far it gets in this time depends on the computer.
    let (out, output) = app.reproduce(id, &["--time-limit", "20"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let read = |name: &str| fs::read_to_string(out.join(name)).unwrap();
    let code = read("src/server.js");
    let before = fs::read_to_string(app.dir().join("src/server.js")).unwrap();
    assert!(code.len() < before.len(), "{code}");
    let readme = read("README.md");
    assert!(
        readme.starts_with("# Reproduction of TypeError"),
        "{readme}"
    );
    assert!(readme.contains("(reading 'trim') (in contact)"), "{readme}");

    let replay = Command::new("node")
        .arg("repro-api.cjs")
        .current_dir(&out)
        .output()
        .unwrap();
    let message = stderr(&replay);
    assert!(
        message.contains("/labels?key=REDACTED -> 500") || message.contains("/labels?key=1 -> 500"),
        "{message}"
    );
    assert!(message.contains("(reading 'trim')"), "{message}");
}

const FRAGILE: &str = "\
const { createServer } = require('node:http');
const unused = () => 'nothing';
createServer((request, response) => {
  if (request.url === '/safe') return response.end(unused());
  setTimeout(() => {
    const settings = undefined;
    response.end(settings.color);
  }, 5);
}).listen(process.env.PORT, function () {
  console.log('http://127.0.0.1:' + this.address().port);
});
";

#[test]
fn a_crash_of_the_whole_app_can_be_repeated() {
    let app = App::new(&[("server.cjs", FRAGILE)]);
    let mut server = Server::start(&mut app.node(&["server.cjs"]));
    assert_eq!(server.ask("GET /colors", ""), "");
    // It still ends, as it would without the catcher.
    assert_eq!(server.0.wait().unwrap().code(), Some(1));
    let (id, _) = app.crashes(1).remove(0);
    let (out, output) = app.reproduce(&id, &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let code = fs::read_to_string(out.join("server.cjs")).unwrap();
    assert!(
        code.contains("settings.color") && !code.contains("nothing"),
        "{code}"
    );
}

#[test]
fn a_script_that_crashes_is_caught_with_its_answers() {
    let script = "
const extra = [1, 2, 3].map((n) => n * 2);
async function main() {
  const headers = { authorization: 'Bearer token-of-this-visit' };
  const order = await (await fetch((process.env.API_URL ?? 'http://api.local') + '/orders/5', { headers })).json();
  console.log(order.customer.email.trim(), extra);
}
main();
";
    let app = App::new(&[("job.cjs", script)]);
    let api = Server::api();
    let run = app
        .node(&["job.cjs"])
        .env("API_URL", &api.1)
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(1));
    let (id, saved) = app.crashes(1).remove(0);
    assert!(saved.contains("\"email\": null"), "{saved}");
    assert!(!saved.contains("token-of-this-visit"), "{saved}");
    drop(api);
    let (out, output) = app.reproduce(&id, &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let code = fs::read_to_string(out.join("job.cjs")).unwrap();
    assert!(!code.contains("n * 2"), "{code}");
}

#[test]
fn explains_what_cannot_be_started_or_repeated() {
    let app = App::new(&[("server.cjs", FRAGILE)]);
    let folder = app.dir().join(".repro/crashes");
    fs::create_dir_all(&folder).unwrap();
    let save = |command: &str, error: &str| {
        let text = format!(
            r#"{{"version": 1, "error": {{"text": "{error}"}}, "status": 500, "command": "{command}",
            "send": {{"method": "GET", "url": "/safe", "headers": [["cookie", "REDACTED"]]}}, "requests": []}}"#
        );
        fs::write(folder.join("0123456789.json"), text).unwrap();
        let (_, output) = app.reproduce("0123456789", &["--timeout", "10"]);
        assert!(!output.status.success());
        stderr(&output)
    };
    let message = save("node server.cjs; ls", "TypeError: a");
    assert!(message.contains("--run"), "{message}");
    let message = save("node dist/server.js", "TypeError: a");
    assert!(message.contains("--run"), "{message}");
    // The request works here, because it was sent without its sign-in.
    let message = save("node server.cjs", "TypeError: a");
    assert!(message.contains("no real cookie"), "{message}");
    assert!(!app.0.path().join("small").exists());
}
