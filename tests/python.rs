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
    let text = stderr(&reduced.output);
    assert!(text.contains("test runner kept loaded"), "{text}");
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
    let requirements = reduced.read("requirements.txt");
    assert!(requirements.contains("pytest"), "{requirements}");
    assert!(!requirements.contains("requests"), "{requirements}");
    let text = stderr(&reduced.output);
    assert!(text.contains("test runner kept loaded"), "{text}");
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
