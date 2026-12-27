//! Saved requests, sent by the finished program to apps that need only
//! Node.js.

use std::fs;
use std::io::{BufRead, BufReader};
use std::net::TcpStream;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

use repro::project::{Files, Workspace};

const SHOP: &str = "\
const { createServer } = require('node:http');
let started = 0;
createServer(async (request, response) => {
  let body = '';
  for await (const chunk of request) body += chunk;
  const send = (status, data) => {
    response.writeHead(status, { 'content-type': 'application/json' });
    response.end(JSON.stringify(data));
  };
  if (request.url === '/products') return send(200, { items: [{ id: 1 }], count: 1 });
  if (request.url === '/cart') return send(200, { total: null, got: JSON.parse(body) });
  if (request.url === '/me') return send(request.headers.authorization === 'Bearer open-tea' ? 200 : 401, {});
  if (request.url === '/first-is-slow') return setTimeout(() => send(200, {}), started++ ? 0 : 900);
  if (request.url === '/crash') setTimeout(() => { throw new RangeError('no tea left'); });
  if (request.url === '/orders/5') {
    console.error(new TypeError('order has no email'));
    return send(500, { error: 'Something went wrong' });
  }
  if (request.url === '/setting') return send(200, { value: process.env.SHOP_SETTING ?? null });
}).listen(PORT_HERE, function () {
  console.log('Shop is on http://localhost:' + this.address().port);
});
";

struct Shop(Workspace);

impl Shop {
    /// `port` is the code for the port it listens on.
    fn new(port: &str) -> Self {
        let text = |text: &str| text.as_bytes().into();
        let package = r#"{"scripts": {"start": "node server.cjs"}}"#;
        let shop = SHOP.replace("PORT_HERE", port);
        Self(
            Workspace::new(&Files::from([
                ("package.json".to_owned(), text(package)),
                ("server.cjs".to_owned(), text(&shop)),
            ]))
            .unwrap(),
        )
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut repro = Command::new(env!("CARGO_BIN_EXE_repro"));
        repro
            .arg("api")
            .args(args)
            .current_dir(self.0.path())
            .env_remove("PORT");
        repro
    }

    fn api(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    fn add(&self, args: &[&str]) {
        let output = self.api(&[&["add"], args].concat());
        assert!(output.status.success(), "{}", stderr(&output));
    }

    fn file(&self) -> PathBuf {
        self.0.path().join(".repro/requests.json")
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Each line without the space between its parts.
fn lines(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn lists_what_is_wrong_with_each_answer() {
    let shop = Shop::new("process.env.PORT");
    shop.add(&[
        "/products",
        "--expect",
        "items.0.id=number",
        "--within",
        "20",
    ]);
    shop.add(&["GET /orders/5"]);
    shop.add(&[
        "POST /cart",
        "--body",
        r#"{"id": 5}"#,
        "--expect",
        "total=number",
        "--expect",
        "got.id=5",
    ]);
    shop.add(&["/first-is-slow", "--within", "0.8"]);
    shop.add(&["/crash"]);
    shop.add(&["/me", "--header", "Authorization: Bearer {{SHOP_TOKEN}}"]);

    let output = shop.api(&["run"]);
    assert!(stderr(&output).contains("Request 6 needs the environment variable SHOP_TOKEN"));

    let output = shop
        .command(&["run"])
        .env("SHOP_TOKEN", "open-tea")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        stderr(&output).contains("3 of 6 requests failed"),
        "{}{:#?}",
        stderr(&output),
        lines(&output)
    );
    let lines = lines(&output);
    let good = |at: usize, start: &str| {
        assert!(
            lines[at].starts_with(start) && lines[at].ends_with(" ms"),
            "{lines:?}"
        );
    };
    good(0, "✓ 1 GET /products 200 ");
    assert_eq!(
        lines[1..4],
        [
            "✗ 2 GET /orders/5 500 expected 200",
            "TypeError: order has no email",
            "✗ 3 POST /cart 200 total is null, expected a number",
        ]
    );
    good(4, "✓ 4 GET /first-is-slow 200 ");
    assert_eq!(
        lines[5..7],
        [
            "✗ 5 GET /crash - the connection closed without an answer",
            "RangeError: no tea left",
        ]
    );
    // The app started again after its crash.
    good(7, "✓ 6 GET /me 200 ");

    let saved = fs::read_to_string(shop.file()).unwrap();
    // Another computer can need another command, so a found one is not saved.
    assert!(
        !saved.contains("npm run start") && !saved.contains("open-tea"),
        "{saved}"
    );
    let output = shop.api(&["run", "1,4"]);
    assert!(output.status.success(), "{}", stderr(&output));
}

/// npm needs a moment to end after the app, and nodemon stays.
#[test]
fn starts_a_crashed_app_again_when_its_starter_stays() {
    let shop = Shop::new("process.env.PORT");
    let starter = "require('node:child_process').spawn(process.execPath, ['server.cjs'], \
                   { stdio: 'inherit' });\nsetInterval(() => {}, 1000);\n";
    fs::write(shop.0.path().join("starter.cjs"), starter).unwrap();
    shop.add(&["/crash"]);
    shop.add(&["/products"]);
    let output = shop.api(&["run", "--run", "node starter.cjs"]);
    let lines = lines(&output);
    assert!(
        stderr(&output).contains("1 of 2 requests failed"),
        "{}{lines:#?}",
        stderr(&output)
    );
    assert!(lines[2].starts_with("✓ 2 GET /products 200 "), "{lines:?}");
}

#[test]
fn keeps_requests_in_the_project() {
    let shop = Shop::new("0");
    assert!(stderr(&shop.api(&["list"])).contains("No requests are saved"));
    shop.add(&["/products"]);
    shop.add(&["DELETE /cart", "--status", "204"]);
    // The same request again changes what is expected.
    shop.add(&["/products", "--expect", "count=1"]);
    let list = || lines(&shop.api(&[]));
    assert_eq!(
        list(),
        ["1 GET /products 200 · count=1", "2 DELETE /cart 204"]
    );
    let output = shop.api(&["add", "/login", "--body", r#"{"password": "open-tea"}"#]);
    assert_eq!(output.status.code(), Some(2));
    assert!(
        !fs::read_to_string(shop.file())
            .unwrap()
            .contains("open-tea")
    );
    assert!(shop.api(&["remove", "1"]).status.success());
    assert_eq!(list(), ["1 DELETE /cart 204"]);
    assert!(stderr(&shop.api(&["remove", "2"])).contains("There is no request 2"));
}

#[test]
fn finds_an_app_on_its_own_port_and_stops_it() {
    let shop = Shop::new("0");
    shop.add(&["/setting", "--expect", "value=green"]);
    let run = |args: &[&str]| {
        let mut command = shop.command(&[&["run"], args].concat());
        command.env("SHOP_SETTING", "green").output().unwrap()
    };
    // Variables are only passed by name, and the name is remembered.
    assert_eq!(
        lines(&run(&[])),
        ["✗ 1 GET /setting 200 value is null, expected \"green\""]
    );
    let output = run(&["--env", "SHOP_SETTING", "--run", "node server.cjs"]);
    assert!(output.status.success(), "{}", stderr(&output));
    let output = run(&[]);
    assert!(output.status.success(), "{}", stderr(&output));
    let text = stderr(&output);
    assert!(text.contains("with: node server.cjs"), "{text}");
    let port = text
        .split("on port ")
        .nth(1)
        .unwrap()
        .lines()
        .next()
        .unwrap();
    assert!(
        TcpStream::connect(format!("127.0.0.1:{port}")).is_err(),
        "still running"
    );
}

#[test]
fn uses_an_app_that_already_runs() {
    let shop = Shop::new("0");
    shop.add(&["/products"]);
    let mut app = Command::new("node")
        .arg("server.cjs")
        .current_dir(shop.0.path())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(app.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let url = line.trim().strip_prefix("Shop is on ").unwrap();
    let output = shop.api(&["run", "--url", url]);
    let is_running = app.try_wait().unwrap().is_none();
    app.kill().unwrap();
    app.wait().unwrap();
    assert!(output.status.success() && is_running, "{}", stderr(&output));
    let output = shop.api(&["run", "--url", url]);
    assert!(
        stderr(&output).contains("Start the app first"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn explains_an_app_that_does_not_start() {
    let shop = Shop::new("0");
    shop.add(&["/products"]);
    let output = shop.api(&["run", "--run", "node missing.cjs"]);
    let message = stderr(&output);
    assert!(message.contains("stopped before it listened"), "{message}");
    assert!(
        message.contains("missing.cjs") && message.contains("--url"),
        "{message}"
    );
    let output = shop.api(&[
        "run",
        "--timeout",
        "2",
        "--run",
        "node -e \"setInterval(String, 999)\"",
    ]);
    let message = stderr(&output);
    assert!(message.contains("did not listen within 2 s"), "{message}");
    // Neither command worked, so neither is remembered.
    assert!(!fs::read_to_string(shop.file()).unwrap().contains("\"run\""));
}

// ---- Shrinking the code behind a request --------------------------------------

/// Asks another API for the customer. The prices hold the bug of `/cart`.
const STORE: &[(&str, &str)] = &[
    (
        "package.json",
        r#"{"scripts": {"dev": "node --watch server.cjs"}}"#,
    ),
    (
        "server.cjs",
        "\
const { createServer } = require('node:http');
const { total } = require('./cart.cjs');
const { contact } = require('./orders.cjs');
const { stock } = require('./stock.cjs');

const routes = {
  '/cart': async (body) => ({ total: total(JSON.parse(body)), currency: 'EUR' }),
  '/orders/5': async () => ({ contact: await contact(5) }),
  '/stock': async () => stock(),
};
const server = createServer(async (request, response) => {
  let body = '';
  for await (const chunk of request) body += chunk;
  const path = request.url.split('?')[0];
  if (path === '/crash') setTimeout(() => stock().missing.count);
  if (path === '/me' && request.headers.authorization !== 'Bearer open-tea-1234') {
    response.writeHead(401).end('{}');
    return;
  }
  if (path === '/me') return response.writeHead(503).end(JSON.stringify({ error: 'closed for tea' }));
  if (path === '/crash') return;
  try {
    const answer = await routes[path](body);
    response.writeHead(200, { 'content-type': 'application/json' });
    response.end(JSON.stringify(answer));
  } catch (error) {
    console.error(error);
    response.writeHead(500).end(JSON.stringify({ error: 'Something went wrong' }));
  }
});
server.listen(process.env.PORT || 3000, () => console.log('ready'));
",
    ),
    (
        "cart.cjs",
        "\
const prices = { 1: 3.5, 5: undefined };
exports.total = (items) => {
  console.log('counting', items.length);
  let sum = 0;
  for (const { id, count } of items) sum += prices[id] * count;
  return sum;
};
",
    ),
    (
        "orders.cjs",
        "\
const API = process.env.CUSTOMERS_URL;
exports.contact = async (id) => {
  const answer = await fetch(API + '/customers/' + id);
  const customer = await answer.json();
  console.log('found', customer.name);
  return customer.email.trim();
};
",
    ),
    ("stock.cjs", "exports.stock = () => ({ cups: 4 });\n"),
];

fn store() -> Shop {
    let files = STORE
        .iter()
        .map(|(name, text)| ((*name).to_owned(), text.as_bytes().into()));
    Shop(Workspace::new(&files.collect::<Files>()).unwrap())
}

/// The folder has the reproduction once this ends.
fn reduce(shop: &Shop, number: &str, env: &[(&str, &str)]) -> (Workspace, PathBuf, Output) {
    let temporary = Workspace::new(&Files::new()).unwrap();
    let out = temporary.path().join("small");
    let mut command = shop.command(&["reduce", number, "--jobs", "2", "--timeout", "20", "--out"]);
    command.arg(&out);
    for (name, value) in env {
        command.env(name, value).args(["--env", name]);
    }
    let output = command.output().unwrap();
    (temporary, out, output)
}

fn read(out: &std::path::Path, name: &str, output: &Output) -> String {
    assert!(output.status.success(), "{}", stderr(output));
    fs::read_to_string(out.join(name)).unwrap_or_default()
}

#[test]
fn shrinks_the_code_behind_a_wrong_value() {
    let shop = store();
    let body = r#"[{"id": 1, "count": 2}, {"id": 5, "count": 1}]"#;
    shop.add(&["POST /cart", "--body", body, "--expect", "total=number"]);
    shop.add(&["/stock", "--expect", "cups=4"]);
    let (_folder, out, output) = reduce(&shop, "1", &[]);
    let text = stderr(&output);
    assert!(
        text.contains("Starting the app with: node server.cjs"),
        "{text}"
    );
    let readme = read(&out, "README.md", &output);
    let wrong = "POST http://localhost/cart returned 200, but total is null, expected a number";
    assert!(readme.contains(wrong), "{readme}");
    let code: String = ["server.cjs", "cart.cjs"]
        .map(|name| read(&out, name, &output))
        .concat();
    assert!(code.contains("prices["), "{code}");
    assert!(
        !code.contains("counting") && !code.contains("/orders/5"),
        "{code}"
    );
    // Nothing of it stays in the project.
    assert!(!shop.0.path().join("repro-api.cjs").exists());

    let (_folder, _, output) = reduce(&shop, "2", &[]);
    assert!(
        stderr(&output).contains("as expected (200)"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn shrinks_an_error_with_the_answers_of_another_api() {
    let api = "\
        let asked = 0;\
        require('node:http').createServer((q, a) => {\
          if (q.url === '/asked') return a.end(String(asked));\
          asked++;\
          a.setHeader('content-type', 'application/json');\
          a.end(JSON.stringify({ name: 'Ada', email: null, apiToken: 'secret-of-ada' }));\
        }).listen(0, '127.0.0.1', function () { console.log(this.address().port); });";
    let mut upstream = Command::new("node")
        .args(["-e", api])
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut port = String::new();
    BufReader::new(upstream.stdout.take().unwrap())
        .read_line(&mut port)
        .unwrap();
    let address = format!("http://127.0.0.1:{}", port.trim());
    let shop = store();
    shop.add(&["/orders/5"]);
    let (_folder, out, output) = reduce(&shop, "1", &[("CUSTOMERS_URL", &address)]);
    let mut stream = TcpStream::connect(&address[7..]).unwrap();
    let mut asked = String::new();
    std::io::Write::write_all(&mut stream, b"GET /asked HTTP/1.0\r\n\r\n").unwrap();
    std::io::Read::read_to_string(&mut stream, &mut asked).unwrap();
    upstream.kill().unwrap();
    upstream.wait().unwrap();
    // The candidates only get the saved answer.
    assert!(asked.ends_with("\r\n1"), "{asked}\n{}", stderr(&output));
    let readme = read(&out, "README.md", &output);
    assert!(readme.contains("TypeError: Cannot read"), "{readme}");
    let code = read(&out, "orders.cjs", &output) + &read(&out, "server.cjs", &output);
    assert!(
        code.contains(".trim") && !code.contains("'found'"),
        "{code}"
    );
    let saved = read(&out, "repro-api.json", &output);
    assert!(
        saved.contains("Ada") && !saved.contains("secret-of-ada"),
        "{saved}"
    );
}

#[test]
fn shrinks_a_crash_and_never_saves_a_token() {
    let shop = store();
    shop.add(&["/crash"]);
    shop.add(&[
        "/me?full=1",
        "--header",
        "Authorization: Bearer {{SHOP_TOKEN}}",
    ]);
    let (_folder, out, output) = reduce(&shop, "1", &[]);
    let readme = read(&out, "README.md", &output);
    assert!(readme.contains("TypeError: Cannot read"), "{readme}");
    assert!(!read(&out, "server.cjs", &output).contains("/cart"));

    let (_folder, _, output) = reduce(&shop, "2", &[]);
    assert!(
        stderr(&output).contains("needs the environment variable SHOP_TOKEN"),
        "{}",
        stderr(&output)
    );
    let (_folder, out, output) = reduce(&shop, "2", &[("SHOP_TOKEN", "open-tea-1234")]);
    let readme = read(&out, "README.md", &output);
    assert!(readme.contains("returned 503\nclosed for tea"), "{readme}");
    assert!(
        readme.contains("The request holds `SHOP_TOKEN`"),
        "{readme}"
    );
    let saved = read(&out, "repro-api.json", &output);
    assert!(
        saved.contains("Bearer {{SHOP_TOKEN}}") && !saved.contains("open-tea-1234"),
        "{saved}"
    );
}

#[test]
fn says_what_it_cannot_shrink() {
    let shop = store();
    shop.add(&["/stock", "--within", "0.001"]);
    let manifest = shop.0.path().join("package.json");
    let refused = |text: &str| {
        let (_folder, _, output) = reduce(&shop, "1", &[]);
        assert!(stderr(&output).contains(text), "{}", stderr(&output));
        assert_eq!(output.status.code(), Some(1));
    };
    refused("not slow code");
    fs::write(manifest, r#"{"scripts": {"dev": "next dev"}}"#).unwrap();
    refused("`next dev` keeps running after it answered");
    let output = shop.api(&["reduce", "1"]);
    assert!(stderr(&output).contains("Choose a new folder with --out"));
}
