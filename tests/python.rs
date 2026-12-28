//! Python projects, reduced the way a developer would. Most of these need
//! only Python 3.8 or later; the ignored ones also need pytest and mypy.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::LazyLock;

use repro::project::{Files, Workspace};

/// The first Python that works, in the order Repro looks for it. Windows can
/// have a `python3` that only opens its store.
static PYTHON: LazyLock<&str> = LazyLock::new(|| {
    let mut names = ["python3", "python"];
    if cfg!(windows) {
        names.reverse();
    }
    names
        .into_iter()
        .find(|name| {
            let version = Command::new(name).arg("--version").output();
            version.is_ok_and(|output| output.status.success())
        })
        .expect("these tests need Python")
});

/// A project with these files.
fn project(files: &[(&str, &str)]) -> Workspace {
    let files = files
        .iter()
        .map(|(name, text)| ((*name).to_owned(), text.as_bytes().into()));
    Workspace::new(&files.collect::<Files>()).unwrap()
}

/// `project` with an empty virtual environment, so that nothing installed on
/// this computer matters.
fn isolated(files: &[(&str, &str)]) -> Workspace {
    let project = project(files);
    let made = Command::new(*PYTHON)
        .args(["-m", "venv", "--without-pip", ".venv"])
        .current_dir(project.path())
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", stderr(&made));
    project
}

fn packages(project: &Workspace) -> PathBuf {
    let environment = project.path().join(".venv");
    if cfg!(windows) {
        return environment.join("Lib/site-packages");
    }
    let mut versions = fs::read_dir(environment.join("lib")).unwrap();
    versions
        .next()
        .unwrap()
        .unwrap()
        .path()
        .join("site-packages")
}

fn repro(command: &str, root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg(command)
        .arg(root)
        .args(args)
        .output()
        .unwrap()
}

struct Reduced {
    _temporary: Workspace,
    out: PathBuf,
    output: Output,
}

impl Reduced {
    /// The text of an exported file. The reduction must have worked.
    fn read(&self, name: &str) -> String {
        assert!(self.output.status.success(), "{}", stderr(&self.output));
        fs::read_to_string(self.out.join(name))
            .unwrap_or_else(|_| panic!("no {name}\n{}", stderr(&self.output)))
    }
}

fn reduce(root: &Path, args: &[&str]) -> Reduced {
    let temporary = project(&[]);
    let out = temporary.path().join("small");
    let out_text = out.to_string_lossy().into_owned();
    let args = [args, &["--jobs", "2", "--out", &out_text]].concat();
    Reduced {
        output: repro("reduce", root, &args),
        _temporary: temporary,
        out,
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const SHOP: &[(&str, &str)] = &[
    (
        "main.py",
        "import sys\n\nfrom shop import cart, stock\nfrom shop.text import title\n\n\n\
         def main():\n    print(title(\"Café ☕\"))\n    stock.check()\n    \
         print(cart.total(cart.CART))\n\n\nif __name__ == \"__main__\":\n    sys.exit(main())\n",
    ),
    ("shop/__init__.py", ""),
    (
        "shop/cart.py",
        "\"\"\"What people buy.\"\"\"\nfrom .prices import PRICES\n\nCART = [\n    \
         {\"item\": \"tea\", \"count\": 2},\n    {\"item\": \"coffee\", \"count\": 1},\n]\n\n\n\
         def total(cart):\n    # The sum of every line.\n    result = 0\n    \
         for line in cart:\n        result += PRICES[line[\"item\"]] * line[\"count\"]\n    \
         return result\n",
    ),
    (
        "shop/prices.py",
        "PRICES = {\"tea\": 3, \"cake\": 5, \"milk\": 1}\n",
    ),
    (
        "shop/stock.py",
        "def check():\n    for name in (\"tea\", \"cake\"):\n        print(\"checked\", name)\n",
    ),
    (
        "shop/text.py",
        "def title(text):\n    return text.upper()\n",
    ),
];

#[test]
fn reduces_a_crash_to_one_file() {
    let project = isolated(SHOP);
    let reduced = reduce(project.path(), &["--run", "python main.py"]);
    let code = reduced.read("main.py");
    assert!(code.contains("\"coffee\""), "{code}");
    assert!(code.contains("PRICES["), "{code}");
    for gone in ["stock", "title", "from shop", "cart.total", "milk"] {
        assert!(!code.contains(gone), "{gone} in\n{code}");
    }
    assert!(!reduced.out.join("shop").exists());
    let readme = reduced.read("README.md");
    assert!(readme.contains("KeyError: 'coffee'"), "{readme}");
    assert!(readme.contains("\npython main.py\n"), "{readme}");
    assert!(readme.contains("Verified twice"), "{readme}");
    let text = stderr(&reduced.output);
    assert!(text.contains("no packages needed"), "{text}");
}

#[test]
fn wrong_output_keeps_its_cause() {
    let project = isolated(&[(
        "main.py",
        "RATES = {\"NL\": 21, \"DE\": 19}\n\n\ndef rate(country):\n    \
         for name, value in RATES.items():\n        if name == country:\n            \
         return value\n\n\ndef greet():\n    print(\"hello\")\n\n\n\
         greet()\nprint(\"Rate:\", rate(\"nl\"))\n",
    )]);
    let args = ["--run", "python main.py", "--wrong", "Rate: None"];
    let reduced = reduce(project.path(), &args);
    let code = reduced.read("main.py");
    // The lookup still looks. An empty function would print the same.
    assert!(code.contains("return value"), "{code}");
    assert!(!code.contains("hello"), "{code}");
}

const TESTS: &[(&str, &str)] = &[
    (
        "shop.py",
        "def half(value):\n    return value // 2\n\n\ndef twice(value):\n    return value * 2\n",
    ),
    ("tests/__init__.py", ""),
    (
        "tests/test_shop.py",
        "import unittest\n\nimport shop\n\n\nclass ShopTest(unittest.TestCase):\n    \
         def setUp(self):\n        self.value = 5\n\n    def test_twice(self):\n        \
         self.assertEqual(shop.twice(self.value), 10)\n\n    def test_half(self):\n        \
         print(\"printed by a test\")\n        self.assertEqual(shop.half(self.value), 2.5)\n\n    \
         def test_other(self):\n        self.assertTrue(shop.half(2))\n",
    ),
];

#[test]
fn reduces_a_unittest_test() {
    let project = isolated(TESTS);
    let reduced = reduce(project.path(), &["--test", "test_half"]);
    let code = reduced.read("tests/test_shop.py");
    assert!(code.contains("value // 2"), "{code}");
    assert!(
        !code.contains("twice") && !code.contains("test_other"),
        "{code}"
    );
    let readme = reduced.read("README.md");
    let command = "python -m unittest tests.test_shop.ShopTest.test_half";
    assert!(readme.contains(command), "{readme}");
    assert!(readme.contains("AssertionError: 2 != 2.5"), "{readme}");
    // The copy of `half` can't notice a fix, so the README has a test that can.
    let (_, alone) = readme.split_once("## For the original project").unwrap();
    assert!(alone.contains("import shop"), "{alone}");
    assert!(alone.contains("shop.half(self.value), 2.5"), "{alone}");
    assert!(
        !alone.contains("def half") && !alone.contains("twice"),
        "{alone}"
    );
    let text = stderr(&reduced.output);
    assert!(text.contains("test runner kept loaded"), "{text}");
}

/// The bug ignores an argument that has a default.
const SESSIONS: &[(&str, &str)] = &[
    (
        "memory.py",
        "class Memory:\n    def __init__(self):\n        self.turns = []\n\n    \
         def add(self, text, session=\"default\"):\n        \
         self.turns.append((text, session))\n\n    \
         def recent(self, session=\"default\"):\n        \
         return [turn for turn in self.turns]\n",
    ),
    (
        "test_memory.py",
        "import json\nimport unittest\n\nfrom memory import Memory\n\n\n\
         class MemoryTest(unittest.TestCase):\n    \
         def setUp(self):\n        self.memory = Memory()\n\n    \
         def test_default(self):\n        \
         self.memory.add(json.dumps(1))\n        \
         self.assertEqual(len(self.memory.recent()), 1)\n\n    \
         def test_sessions(self):\n        \
         self.memory.add(\"one\", session=\"s1\")\n        \
         self.memory.add(\"two\", session=\"s2\")\n        \
         turns = self.memory.recent(\"s1\") + self.memory.recent(\"s2\")\n        \
         self.assertEqual(len(turns), 2)\n",
    ),
];

/// The README's test fails with the bug and passes without it.
fn notices_a_fix(root: &Path, readme: &str, command: &[&str]) {
    let (_, alone) = readme.split_once("## For the original project").unwrap();
    let (_, code) = alone.split_once("````python\n").unwrap();
    let (code, _) = code.split_once("\n````").unwrap();
    for gone in ["test_default", "json"] {
        assert!(!code.contains(gone), "{gone} in\n{code}");
    }
    fs::write(root.join("test_memory.py"), code).unwrap();
    let passes = || {
        let mut python = Command::new(*PYTHON);
        python.args(command).current_dir(root);
        python.env("PYTHONDONTWRITEBYTECODE", "1");
        python.output().unwrap().status.success()
    };
    assert!(!passes(), "{code}");
    let (file, bug) = SESSIONS[0];
    let fixed = bug.replace("in self.turns]", "in self.turns if turn[1] == session]");
    assert_ne!(fixed, bug);
    fs::write(root.join(file), fixed).unwrap();
    assert!(passes(), "{code}");
}

#[test]
fn a_test_keeps_the_arguments_that_show_the_bug() {
    let project = isolated(SESSIONS);
    let reduced = reduce(project.path(), &["--test", "test_sessions"]);
    let code = reduced.read("test_memory.py");
    for needed in ["session=\"s1\"", "recent(\"s1\")", "recent(\"s2\")"] {
        assert!(code.contains(needed), "{needed} not in\n{code}");
    }
    let readme = reduced.read("README.md");
    notices_a_fix(project.path(), &readme, &["-m", "unittest", "test_memory"]);
}

#[test]
fn takes_the_name_of_a_test_as_it_was_printed() {
    let test = "import unittest\n\n\nclass A(unittest.TestCase):\n    \
                def test(self):\n        self.assertEqual(1, 2)\n\n    \
                def test_two(self):\n        self.assertEqual(1, 3)\n";
    let project = isolated(&[("test_chat.py", test), ("test_more.py", test)]);
    let several = reduce(project.path(), &["--test", "A.test"]);
    let text = stderr(&several.output);
    assert!(text.contains("  1. test_chat.py > A.test\n"), "{text}");
    for name in ["test_chat.py > A.test", "test_chat.py::A.test"] {
        let reduced = reduce(project.path(), &["--test", name]);
        assert!(reduced.output.status.success(), "{name}");
        let code = reduced.read("test_chat.py");
        assert!(code.contains("1, 2") && !code.contains("1, 3"), "{code}");
    }
}

#[test]
fn scan_finds_python_tests() {
    let project = isolated(TESTS);
    let output = repro("scan", project.path(), &["--run", "python shop.py"]);
    let text = stderr(&output);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 failure found"), "{text}");
    assert!(text.contains("test_half"), "{text}");
}

/// An editable install imports the original files. A search that used them
/// would remove everything and still see the bug.
#[test]
fn an_editable_install_does_not_hide_what_the_bug_needs() {
    let project = isolated(&[
        (
            "pyproject.toml",
            "[project]\nname = \"shop\"\nversion = \"1.0\"\n",
        ),
        ("run.py", "from shop.cart import total\n\nprint(total())\n"),
        ("src/shop/__init__.py", "NAME = \"shop\"\n"),
        (
            "src/shop/cart.py",
            "from .tax import tax\n\n\ndef total():\n    return 1 + tax()\n",
        ),
        ("src/shop/tax.py", "def tax():\n    return {}[\"rate\"]\n"),
    ]);
    let packages = packages(&project);
    let root = project.path().to_string_lossy().replace('\\', "/");
    fs::write(packages.join("shop.pth"), format!("{root}/src\n")).unwrap();
    let info = packages.join("shop-1.0.dist-info");
    fs::create_dir(&info).unwrap();
    fs::write(info.join("METADATA"), "Name: shop\nVersion: 1.0\n").unwrap();
    let url = format!(
        "{{\"url\": \"file:///{}\", \"dir_info\": {{\"editable\": true}}}}",
        root.trim_start_matches('/')
    );
    fs::write(info.join("direct_url.json"), url).unwrap();

    let reduced = reduce(project.path(), &["--run", "python run.py"]);
    let code = reduced.read("run.py");
    assert!(code.contains("\"rate\""), "{code}");
    assert!(!code.contains("import"), "{code}");
}

#[test]
fn bisects_python_history() {
    let project = isolated(&[(".gitignore", ".venv\n")]);
    let root = project.path();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .current_dir(root)
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
            ])
            .args([
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.hooksPath=.empty-hooks",
            ])
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q"]);
    let mut commits = Vec::new();
    for n in 0..4 {
        let code = if n < 2 {
            "pass"
        } else {
            "raise ValueError('late')"
        };
        fs::write(root.join("main.py"), format!("# {n}\n{code}\n")).unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "fixture"]);
        commits.push(git(&["rev-parse", "HEAD"]));
    }
    let output = repro(
        "bisect",
        root,
        &["--good", &commits[0], "--run", "python main.py"],
    );
    assert!(output.status.success(), "{}", stderr(&output));
    let found = String::from_utf8_lossy(&output.stdout);
    assert_eq!(found.trim(), commits[2]);
}

#[test]
fn says_what_does_not_work_with_python_yet() {
    let project = isolated(SHOP);
    let run = ["--run", "python main.py"];
    let reduced = reduce(project.path(), &[&run[..], &["--record"]].concat());
    let text = stderr(&reduced.output);
    assert!(!reduced.output.status.success());
    assert!(text.contains("Python"), "{text}");
}

fn bookings() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/bookings")
}

#[test]
#[ignore = "needs pytest"]
fn reduces_a_pytest_test_and_its_dependencies() {
    let reduced = reduce(&bookings(), &["--test", "test_a_week_is_cheaper"]);
    let code = reduced.read("tests/test_prices.py");
    assert!(code.contains("8900") && code.contains("56070"), "{code}");
    assert!(!code.contains("from bookings"), "{code}");
    let readme = reduced.read("README.md");
    let (_, alone) = readme.split_once("## For the original project").unwrap();
    assert!(alone.contains("from bookings"), "{alone}");
    let requirements = reduced.read("requirements.txt");
    assert!(requirements.contains("pytest"), "{requirements}");
    assert!(!requirements.contains("requests"), "{requirements}");
    let text = stderr(&reduced.output);
    assert!(text.contains("test runner kept loaded"), "{text}");
}

#[test]
#[ignore = "needs pytest"]
fn a_pytest_test_keeps_the_arguments_that_show_the_bug() {
    let tests = "import json\n\nimport pytest\n\nfrom memory import Memory\n\n\n\
         @pytest.fixture\ndef memory():\n    return Memory()\n\n\n\
         def test_default(memory):\n    memory.add(json.dumps(1))\n    \
         assert len(memory.recent()) == 1\n\n\n\
         def test_sessions(memory):\n    \
         memory.add(\"one\", session=\"s1\")\n    memory.add(\"two\", session=\"s2\")\n    \
         assert len(memory.recent(\"s1\") + memory.recent(\"s2\")) == 2\n";
    let project = project(&[SESSIONS[0], ("test_memory.py", tests)]);
    let reduced = reduce(project.path(), &["--test", "test_sessions"]);
    let code = reduced.read("test_memory.py");
    assert!(code.contains("recent(\"s1\")"), "{code}");
    let readme = reduced.read("README.md");
    notices_a_fix(project.path(), &readme, &["-m", "pytest", "-q"]);
}

#[test]
#[ignore = "needs mypy"]
fn reduces_a_mypy_error() {
    let project = project(&[
        ("mypy.ini", "[mypy]\ncheck_untyped_defs = True\n"),
        (
            "app.py",
            "from prices import price\n\n\ndef label(name: str) -> str:\n    return \"Price: \" + price(name)\n\n\ndef other() -> int:\n    return 1\n",
        ),
        (
            "prices.py",
            "def price(name: str) -> int:\n    return len(name)\n\n\ndef unused() -> None:\n    print(\"unused\")\n",
        ),
    ]);
    let reduced = reduce(project.path(), &["--build", "mypy ."]);
    let code = reduced.read("app.py");
    assert!(code.contains("price(") && !code.contains("other"), "{code}");
    let readme = reduced.read("README.md");
    assert!(readme.contains("Unsupported operand types"), "{readme}");
}

#[test]
#[ignore = "creates a virtual environment with pip"]
fn verifies_in_a_fresh_environment() {
    let project = isolated(SHOP);
    let args = ["--run", "python main.py", "--install"];
    let reduced = reduce(project.path(), &args);
    let readme = reduced.read("README.md");
    assert!(readme.contains("fresh pip install"), "{readme}");
}

// ---- Errors of a running app -----------------------------------------------

/// Answers with the total of an order, and asks another API for the prices.
const APP: &[(&str, &str)] = &[
    (
        "app.py",
        r#"import repro_catch
import json
from http.server import BaseHTTPRequestHandler, HTTPServer
from shop.orders import total
from shop.mail import remind


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        order = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        remind(order)
        try:
            status, answer = 200, {"total": total(order)}
        except Exception as error:
            repro_catch.report(error)
            status, answer = 500, {"error": "failed"}
        body = json.dumps(answer).encode()
        self.send_response(status)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


if __name__ == "__main__":
    HTTPServer(("", 8000), Handler).serve_forever()
"#,
    ),
    ("shop/__init__.py", ""),
    (
        "shop/mail.py",
        "def remind(order):\n    print(\"order\", order[\"items\"])\n",
    ),
    (
        "shop/orders.py",
        r#"import json
import urllib.request

API = "http://prices.internal:9200"


class NoPrice(Exception):
    pass


def ask(path, data):
    body = json.dumps(data).encode()
    request = urllib.request.Request(API + path, body, {"Content-Type": "application/json"})
    with urllib.request.urlopen(request, timeout=5) as answer:
        return json.load(answer)


def total(order):
    prices = ask("/prices", {"token": "price-token-1234", "items": order["items"]})
    for item in order["items"]:
        if prices[str(item)] is None:
            raise NoPrice("no price for {}".format(item))
    return sum(prices.values())
"#,
    ),
    (
        "repro_catch.py",
        "raise RuntimeError(\"only Repro's own script may run here\")\n",
    ),
];

/// What `repro_catch.py` saved for it. The last value of the first request is
/// the fingerprint of its body, without the token.
const CAUGHT: &str = r#"{
  "version": 1,
  "id": "0a1b2c3d4e",
  "time": "2026-12-26T10:00:00.000Z",
  "count": 1,
  "error": { "text": "shop.orders.NoPrice: no price for 5 (in total)", "where": "total (shop/orders.py:23)" },
  "route": "POST /orders",
  "status": 500,
  "command": "python app.py",
  "python": "3.12.1",
  "database": null,
  "requests": [
    {
      "request": { "method": "POST", "url": "http://prices.internal:9200/prices", "headers": ["content-type"], "body": "30527e088e9142c9" },
      "answer": { "status": 200, "statusText": "OK", "headers": [["Content-Type", "application/json"]], "json": { "5": null } }
    }
  ],
  "missing": [],
  "send": {
    "method": "POST",
    "url": "/orders?token=REDACTED",
    "host": "localhost:8000",
    "headers": [["Content-Type", "application/json"]],
    "body": "{\"items\": [5]}"
  }
}
"#;

fn crash(root: &Path, args: &[&str]) -> Reduced {
    let temporary = project(&[]);
    let out = temporary.path().join("small");
    let out_text = out.to_string_lossy().into_owned();
    let args = [args, &["--jobs", "2", "--out", &out_text]].concat();
    Reduced {
        output: repro("crash", root, &args),
        _temporary: temporary,
        out,
    }
}

#[test]
fn a_failed_request_of_a_python_app_becomes_a_small_reproduction() {
    let files = [APP, &[(".repro/crashes/0a1b2c3d4e.json", CAUGHT)]].concat();
    let app = isolated(&files);
    let reduced = crash(app.path(), &["0a1b2c3d4e"]);
    let code = reduced.read("app.py");
    assert!(code.contains("raise NoPrice"), "{code}");
    assert!(!code.contains("remind") && !code.contains("sum("), "{code}");
    assert!(!reduced.out.join("repro_catch.py").exists());
    let readme = reduced.read("README.md");
    assert!(readme.contains("\npython repro_api.py\n"), "{readme}");
    let failure = "POST http://localhost/orders?token=REDACTED returned 500\n\
                   NoPrice: no price for 5 (in total)\n";
    assert!(readme.contains(failure), "{readme}");

    // People run it without Repro.
    let run = Command::new(*PYTHON)
        .arg("repro_api.py")
        .current_dir(&reduced.out)
        .output()
        .unwrap();
    let text = stderr(&run);
    assert!(run.status.success(), "{text}");
    for line in [
        "[repro] POST http://prices.internal:9200/prices -> 200",
        "[repro] POST http://localhost/orders?token=REDACTED -> 500",
        "[repro] NoPrice: no price for 5 (in total)",
    ] {
        assert!(text.contains(line), "{line}\n{text}");
    }
}

#[test]
fn a_python_script_that_crashes_gets_its_answers_again() {
    let caught = CAUGHT
        .split_once("  \"send\"")
        .map(|(start, _)| format!("{}\n}}\n", start.trim_end().trim_end_matches(',')))
        .unwrap()
        .replace("python app.py", "python report.py")
        .replace("\"status\": 500", "\"status\": null");
    let script = "import repro_catch\nfrom shop.orders import total\n\n\
                  print(\"starting\")\nprint(total({\"items\": [5]}))\n";
    let files = [
        &APP[1..4],
        &[
            ("report.py", script),
            ("repro_catch.py", ""),
            (".repro/crashes/0a1b2c3d4e.json", &caught),
        ],
    ]
    .concat();
    let app = isolated(&files);
    let reduced = crash(app.path(), &["0a1b2c3d4e"]);
    let code = reduced.read("report.py");
    assert!(code.contains("raise NoPrice"), "{code}");
    assert!(!code.contains("starting"), "{code}");
    let readme = reduced.read("README.md");
    assert!(readme.contains("NoPrice: no price for 5"), "{readme}");
}

/// A shop with its prices in SQLite, and what the catcher saved for it.
const STORE: &[(&str, &str)] = &[
    (
        "app.py",
        r#"import repro_catch
import json
from http.server import BaseHTTPRequestHandler, HTTPServer
from shop.orders import total


class Handler(BaseHTTPRequestHandler):
    def do_POST(self):
        order = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        body = json.dumps({"total": total(order)}).encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


if __name__ == "__main__":
    HTTPServer(("", 8000), Handler).serve_forever()
"#,
    ),
    ("shop/__init__.py", ""),
    (
        "shop/orders.py",
        r#"import sqlite3


class NoPrice(Exception):
    pass


def total(order):
    shop = sqlite3.connect("shop.db")
    amount = 0
    for item in order["items"]:
        name, price = shop.execute("SELECT name, price FROM items WHERE id = ?", (item,)).fetchone()
        if price is None:
            raise NoPrice("no price for {}".format(name))
        amount += price
    return amount
"#,
    ),
    ("repro_catch.py", ""),
    (
        ".repro/crashes/0a1b2c3d4e.json",
        r#"{
  "version": 1,
  "id": "0a1b2c3d4e",
  "time": "2026-12-26T10:00:00.000Z",
  "count": 1,
  "error": { "text": "shop.orders.NoPrice: no price for Cup (in total)", "where": "total (shop/orders.py:14)" },
  "route": "POST /orders",
  "status": 500,
  "command": "python app.py",
  "python": "3.12.1",
  "database": null,
  "requests": [
    { "request": { "sql": "CONNECT", "values": [], "kind": "sqlite" }, "answer": {} },
    {
      "request": { "sql": "SELECT name, price FROM items WHERE id = ?", "values": ["ef2d127d"], "kind": "sqlite" },
      "answer": { "sets": [{ "columns": [["name"], ["price"]], "rows": [["Cup", null]], "changed": -1, "id": 0 }] }
    }
  ],
  "missing": [],
  "send": { "method": "POST", "url": "/orders", "host": "localhost:8000", "headers": [], "body": "{\"items\": [5]}" }
}
"#,
    ),
];

#[test]
fn a_python_app_gets_the_answers_of_its_database_again() {
    let app = isolated(STORE);
    let reduced = crash(app.path(), &["0a1b2c3d4e"]);
    let code = reduced.read("app.py");
    assert!(code.contains("raise NoPrice"), "{code}");
    assert!(!code.contains("amount += price"), "{code}");
    assert!(!app.path().join("shop.db").exists());

    // The second run is the one of the playground: one process, without sockets and threads.
    for alone in [false, true] {
        let mut command = Command::new(*PYTHON);
        command.arg("repro_api.py").current_dir(&reduced.out);
        if alone {
            command.env("REPRO_IN_PROCESS", "1");
        }
        let run = command.output().unwrap();
        let text = stderr(&run);
        assert!(run.status.success(), "{text}");
        for line in [
            "[repro] SELECT name, price FROM items WHERE id = ? -> 1 row",
            "[repro] POST http://localhost/orders -> 500",
            "[repro] NoPrice: no price for Cup (in total)",
        ] {
            assert!(text.contains(line), "{line}\n{text}");
        }
    }
}

// ---- Requests saved with `repro api` -----------------------------------------

/// Counts the items of an order, whose prices are in SQLite and whose
/// customer another API knows.
const ORDERS: &[(&str, &str)] = &[
    (
        "app.py",
        r#"import json
import os
from http.server import BaseHTTPRequestHandler, HTTPServer
from shop.orders import contact, total


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        print("asked for", self.path)
        if self.path == "/total":
            answer = {"total": total([1, 5]), "currency": "EUR"}
        else:
            answer = {"contact": contact(7)}
        body = json.dumps(answer).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


if __name__ == "__main__":
    HTTPServer(("127.0.0.1", int(os.environ.get("PORT", 8000))), Handler).serve_forever()
"#,
    ),
    ("shop/__init__.py", ""),
    (
        "shop/orders.py",
        r#"import json
import os
import sqlite3
import urllib.request


def total(items):
    shop = sqlite3.connect("shop.db")
    prices = [shop.execute("SELECT price FROM items WHERE id = ?", (item,)).fetchone()[0] for item in items]
    print("prices", prices)
    if None in prices:
        return None
    return sum(prices)


def contact(customer):
    with urllib.request.urlopen(os.environ["CUSTOMERS_URL"] + "/customers/{}".format(customer)) as answer:
        found = json.load(answer)
    print("found", found["name"])
    return found["email"].strip()
"#,
    ),
];

/// Saves a request in the project and reduces it.
fn reduce_request(app: &Workspace, request: &[&str], env: Option<(&str, &str)>) -> Reduced {
    let api = |args: &[&str]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_repro"));
        command.arg("api").args(args).current_dir(app.path());
        command
    };
    let saved = api(&[&["add"], request].concat()).output().unwrap();
    assert!(saved.status.success(), "{}", stderr(&saved));
    let temporary = project(&[]);
    let out = temporary.path().join("small");
    let mut command = api(&["reduce", "1", "--jobs", "2", "--timeout", "20"]);
    command.args(["--run", "python app.py", "--out"]).arg(&out);
    if let Some((name, value)) = env {
        command.env(name, value).args(["--env", name]);
    }
    Reduced {
        output: command.output().unwrap(),
        _temporary: temporary,
        out,
    }
}

#[test]
fn a_wrong_value_from_a_database_becomes_a_small_reproduction() {
    let app = isolated(ORDERS);
    let made = Command::new(*PYTHON)
        .args([
            "-c",
            "import sqlite3; shop = sqlite3.connect('shop.db'); shop.executescript(\
             'create table items(id, price); insert into items values (1, 3.5), (5, null)')",
        ])
        .current_dir(app.path())
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", stderr(&made));
    let reduced = reduce_request(&app, &["/total", "--expect", "total=number"], None);
    let readme = reduced.read("README.md");
    let wrong = "GET http://localhost/total returned 200, but total is null, expected a number";
    assert!(readme.contains(wrong), "{readme}");
    let code = reduced.read("app.py");
    assert!(
        code.contains("SELECT price") && code.contains("return None"),
        "{code}"
    );
    assert!(
        !code.contains("urlopen") && !code.contains("print("),
        "{code}"
    );
    assert!(!app.path().join("repro_api.py").exists());

    // People run it without Repro, and without the database.
    let run = Command::new(*PYTHON)
        .arg("repro_api.py")
        .current_dir(&reduced.out)
        .output()
        .unwrap();
    let text = stderr(&run);
    assert!(run.status.success(), "{text}");
    assert!(
        text.contains("SELECT price FROM items WHERE id = ? -> 1 row"),
        "{text}"
    );
}

#[test]
fn an_error_of_a_python_app_gets_the_answers_of_the_api_again() {
    let api = r#"
import http.server, sys
class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        body = b'{"name": "Ada", "email": null, "api_token": "secret-of-ada"}'
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
server = http.server.HTTPServer(("127.0.0.1", 0), Handler)
print(server.server_port, flush=True)
server.handle_request()
"#;
    let mut upstream = Command::new(*PYTHON)
        .args(["-c", api])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let mut port = String::new();
    let mut printed = std::io::BufReader::new(upstream.stdout.take().unwrap());
    std::io::BufRead::read_line(&mut printed, &mut port).unwrap();
    let address = format!("http://127.0.0.1:{}", port.trim());
    let app = isolated(ORDERS);
    let env = Some(("CUSTOMERS_URL", address.as_str()));
    let reduced = reduce_request(&app, &["/contact"], env);
    let _ = upstream.kill();
    upstream.wait().unwrap();
    let readme = reduced.read("README.md");
    assert!(
        readme.contains("AttributeError: 'NoneType' object has no attribute 'strip'"),
        "{readme}"
    );
    let code = reduced.read("app.py");
    assert!(
        code.contains(".strip()") && !code.contains("sqlite3"),
        "{code}"
    );
    let saved = reduced.read("repro-api.json");
    assert!(
        saved.contains("Ada") && !saved.contains("secret-of-ada"),
        "{saved}"
    );
}
