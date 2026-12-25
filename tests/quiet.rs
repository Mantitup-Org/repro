//! Bugs without an error message: wrong output, and wrong API answers. The
//! examples need only Node.js.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

use repro::project::{Files, Workspace};

fn examples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples")
}

fn reduce(name: &str, args: &[&str], env: &[(&str, &str)]) -> (Workspace, PathBuf, Output) {
    let temporary = Workspace::new(&Files::new()).unwrap();
    let out = temporary.path().join("small");
    let output = Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg("reduce")
        .arg(examples().join(name))
        .args(args)
        .arg("--out")
        .arg(&out)
        .envs(env.iter().copied())
        .output()
        .unwrap();
    (temporary, out, output)
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn read(out: &Path, name: &str) -> String {
    fs::read_to_string(out.join(name)).unwrap()
}

/// The stand-in API, stopped when dropped.
struct Api(Child, String);

impl Api {
    fn start() -> Self {
        let mut child = Command::new("node")
            .arg(examples().join("receipts-api.mjs"))
            .arg("0")
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut address = String::new();
        BufReader::new(child.stdout.take().unwrap())
            .read_line(&mut address)
            .unwrap();
        Self(child, address.trim().to_owned())
    }
}

impl Drop for Api {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn wrong_output_keeps_its_cause() {
    let command = ["--run", "node src/index.js", "--wrong", "NaN"];
    let (_temporary, _, output) = reduce("invoice", &command, &[]);
    let message = stderr(&output);
    assert!(!output.status.success());
    assert!(message.contains("Choose one with --pick"), "{message}");

    let (_temporary, out, output) =
        reduce("invoice", &[&command[..], &["--pick", "3"]].concat(), &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let code = read(&out, "src/index.js");
    // The mistake, and not only some code that prints the same line.
    assert!(code.contains("\"1 pallet\""), "{code}");
    assert!(code.contains("rates[country] ?? 0"), "{code}");
    assert!(
        !code.contains("Lamp") && !code.contains("dueDate"),
        "{code}"
    );
    let readme = read(&out, "README.md");
    assert!(readme.contains("wrong output"), "{readme}");
}

#[test]
fn explains_what_the_command_did_not_do() {
    let run = ["--run", "node src/index.js", "--wrong", "Infinity"];
    let message = stderr(&reduce("invoice", &run, &[]).2);
    assert!(message.contains("did not print \"Infinity\""), "{message}");

    let run = ["--run", "node src/index.js", "--record"];
    let message = stderr(&reduce("invoice", &run, &[]).2);
    assert!(message.contains("sent no request"), "{message}");

    let run = ["--run", "node -e \"setInterval(Date,99)\"", "--wrong", "x"];
    let limited = [&run[..], &["--timeout", "2"]].concat();
    let message = stderr(&reduce("invoice", &limited, &[]).2);
    assert!(message.contains("has to end by itself"), "{message}");
}

#[test]
fn a_recorded_crash_shows_offline_and_holds_no_secrets() {
    let api = Api::start();
    let run = ["--run", "node src/index.js", "--record", "--env", "API_URL"];
    let (_temporary, out, output) = reduce("receipts", &run, &[("API_URL", &api.1)]);
    assert!(output.status.success(), "{}", stderr(&output));

    let recording = read(&out, "repro-api.json");
    for secret in ["token-of-this-visit", "correct-horse", "cookie-of-this"] {
        assert!(!recording.contains(secret), "{secret} in {recording}");
    }
    // The empty value is the bug.
    assert!(recording.contains("\"email\": null"), "{recording}");

    let address = api.1.clone();
    drop(api);
    let run = Command::new("node")
        .arg("repro-api.cjs")
        .env("API_URL", address)
        .current_dir(&out)
        .output()
        .unwrap();
    let message = stderr(&run);
    assert_eq!(run.status.code(), Some(1), "{message}");
    assert!(
        message.contains("/orders/5 -> 200") && message.contains("(reading 'trim')"),
        "{message}"
    );
}

#[test]
fn keeps_the_request_that_gets_a_wrong_answer() {
    let api = Api::start();
    let run = ["--run", "node src/index.js", "--env", "API_URL"];
    let env = [("API_URL", api.1.as_str())];
    let status = ["--request", "POST /receipts", "--status", "500"];
    let (_temporary, out, output) = reduce("receipts", &[&run[..], &status].concat(), &env);
    let message = stderr(&output);
    assert!(output.status.success(), "{message}");
    assert!(message.contains("Recorded 5 API answers"), "{message}");
    let code = read(&out, "src/index.js");
    assert!(code.contains("amount: order.amount"), "{code}");
    assert!(!code.contains("toISOString"), "{code}");
    let readme = read(&out, "README.md");
    assert!(
        readme.contains("/receipts returned 500\namount.toFixed is not a function"),
        "{readme}"
    );
}

#[test]
fn reduces_a_bug_in_the_commands_own_server() {
    let project = Files::from([
        (
            "package.json".to_owned(),
            br#"{"type": "module"}"#[..].into(),
        ),
        ("check.js".to_owned(), OWN_SERVER.as_bytes().into()),
    ]);
    let project = Workspace::new(&project).unwrap();
    let path = project.path().to_string_lossy().into_owned();
    let run = ["--run", "node check.js", "--request", "GET /orders/5"];
    let (_temporary, out, output) = reduce(&path, &[&run[..], &["--status", "500"]].concat(), &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let code = read(&out, "check.js");
    assert!(code.contains("order.address.city"), "{code}");
    assert!(!code.contains("Delhi"), "{code}");
    let readme = read(&out, "README.md");
    assert!(readme.contains("(reading 'city')"), "{readme}");
}

const OWN_SERVER: &str = r#"import { createServer } from "node:http";
const orders = [
  { id: "1", address: { city: "Pune" } },
  { id: "5" },
  { id: "6", address: { city: "Delhi" } },
];
const server = createServer((request, response) => {
  try {
    const order = orders.find(({ id }) => request.url.endsWith(id));
    response.end(JSON.stringify({ city: order.address.city }));
  } catch (error) {
    response.statusCode = 500;
    response.end(JSON.stringify({ error: error.message }));
  }
});
await new Promise((resolve) => server.listen(0, resolve));
for (const id of ["1", "5"]) {
  const response = await fetch(`http://localhost:${server.address().port}/orders/${id}`);
  console.log(id, response.status);
}
server.close();
"#;

#[test]
fn keeps_the_request_that_gets_an_empty_field() {
    let api = Api::start();
    let run = ["--run", "node src/index.js", "--env", "API_URL"];
    let env = [("API_URL", api.1.as_str())];
    let empty = ["--request", "GET /orders/5", "--empty", "customer.email"];
    let (_temporary, out, output) = reduce("receipts", &[&run[..], &empty].concat(), &env);
    assert!(output.status.success(), "{}", stderr(&output));
    let readme = read(&out, "README.md");
    assert!(
        readme.contains("/orders/5 returned 200, but customer.email is null"),
        "{readme}"
    );

    let missing = ["--request", "GET /orders/4", "--empty", "customer.email"];
    let message = stderr(&reduce("receipts", &[&run[..], &missing].concat(), &env).2);
    assert!(
        message.contains("no JSON answer to GET /orders/4 in which customer.email is empty"),
        "{message}"
    );
}
