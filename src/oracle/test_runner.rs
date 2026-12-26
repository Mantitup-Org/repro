//! Find the project's test runner and read its report.
//!
//! Vitest and Jest both write the same JSON report, with a list of test
//! files and the result of every test in each. For pytest and unittest,
//! `python/tests.py` runs the tests and writes a smaller report.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::command::{clean, without_positions};
use super::failure::{Check, Failure};
use super::traceback;
use crate::json::Value;
use crate::project::Files;
use crate::python::Python;

/// The label of a test file that failed to load.
pub const FILE: &str = "(file)";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runner {
    Vitest,
    Jest,
    Pytest,
    /// Part of Python.
    Unittest,
}

/// A test runner installed in the project.
#[derive(Clone, Debug)]
pub struct TestRunner {
    pub runner: Runner,
    pub version: String,
    /// The runner's program, relative to the project.
    program: PathBuf,
}

/// Run only one test, from one file.
#[derive(Clone, Debug)]
pub struct Selected {
    pub file: String,
    pub name: String,
}

impl Runner {
    pub fn package(self) -> &'static str {
        match self {
            Runner::Vitest => "vitest",
            Runner::Jest => "jest",
            Runner::Pytest => "pytest",
            Runner::Unittest => "unittest",
        }
    }

    pub fn display(self) -> &'static str {
        match self {
            Runner::Vitest => "Vitest",
            Runner::Jest => "Jest",
            Runner::Pytest => "pytest",
            Runner::Unittest => "unittest",
        }
    }

    pub fn is_python(self) -> bool {
        matches!(self, Runner::Pytest | Runner::Unittest)
    }
}

impl TestRunner {
    /// Vitest or Jest from the project's `node_modules`, Vitest first.
    pub fn find(root: &Path) -> io::Result<Self> {
        for runner in [Runner::Vitest, Runner::Jest] {
            let dir = root.join("node_modules").join(runner.package());
            let Ok(text) = fs::read_to_string(dir.join("package.json")) else {
                continue;
            };
            let manifest = Value::parse(&text).map_err(io::Error::other)?;
            let bin = manifest.get("bin");
            let program = bin
                .and_then(Value::as_str)
                .or_else(|| bin?.get(runner.package())?.as_str());
            if let Some(program) = program {
                return Ok(Self {
                    runner,
                    version: manifest
                        .get("version")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown")
                        .to_owned(),
                    program: Path::new("node_modules")
                        .join(runner.package())
                        .join(program),
                });
            }
        }
        Err(io::Error::other(
            "Cannot find Vitest or Jest in the project's node_modules. Install the project's \
             dependencies first.",
        ))
    }

    /// pytest if it is installed, otherwise the unittest module. `None` if
    /// the project has no file either would look in.
    pub fn find_python(python: &Python, files: &Files) -> Option<Self> {
        let pytest = python.packages.get("pytest");
        let has_tests = files.keys().any(|name| {
            let name = name.rsplit('/').next().unwrap_or(name);
            name.ends_with(".py")
                && (name.starts_with("test") || pytest.is_some() && name.ends_with("_test.py"))
        });
        has_tests.then(|| Self {
            runner: match pytest {
                Some(_) => Runner::Pytest,
                None => Runner::Unittest,
            },
            version: match pytest {
                Some(package) => package.version.clone(),
                None => python.version.clone(),
            },
            program: PathBuf::new(),
        })
    }

    /// Arguments for `node`, or for the script that runs Python tests. The
    /// report is written to `report`.
    pub fn args(&self, report: &Path, only: Option<&Selected>) -> Vec<String> {
        let report = report.to_string_lossy();
        if self.runner.is_python() {
            let mut args = vec![report.into_owned(), self.runner.package().to_owned()];
            args.extend(only.map(node_id));
            return args;
        }
        let mut args = vec![self.program.to_string_lossy().into_owned()];
        match self.runner {
            Runner::Vitest => args.extend([
                "run".to_owned(),
                "--reporter=json".to_owned(),
                format!("--outputFile={report}"),
            ]),
            Runner::Jest => args.extend([
                "--ci".to_owned(),
                "--json".to_owned(),
                format!("--outputFile={report}"),
                "--watchman=false".to_owned(),
            ]),
            Runner::Pytest | Runner::Unittest => {}
        }
        if let Some(only) = only {
            if self.runner == Runner::Jest {
                args.push("--runTestsByPath".to_owned());
            }
            args.push(only.file.clone());
            if !only.name.is_empty() {
                args.extend(["-t".to_owned(), self.pattern(only)]);
            }
        }
        args
    }

    /// The command people run in the exported folder.
    pub fn command_line(&self, only: &Selected) -> String {
        let mut line = match self.runner {
            Runner::Vitest => format!("npx vitest run {}", only.file),
            Runner::Jest => format!("npx jest {}", only.file),
            Runner::Pytest => {
                let id = node_id(only).replace('"', "\\\"");
                return format!("python -m pytest \"{id}\"");
            }
            Runner::Unittest => {
                let module = only.file.trim_end_matches(".py").replace('/', ".");
                let test = match only.name.is_empty() || only.name.contains('(') {
                    true => module,
                    false => format!("{module}.{}", only.name),
                };
                return format!("python -m unittest {test}");
            }
        };
        if !only.name.is_empty() {
            let name = self.pattern(only).replace('"', "\\\"");
            line.push_str(&format!(" -t \"{name}\""));
        }
        line
    }

    /// The `-t` pattern for the selected test, or "" for a whole file.
    pub fn pattern(&self, only: &Selected) -> String {
        match only.name.is_empty() {
            true => String::new(),
            false => pattern(&only.name),
        }
    }

    /// A missing or skipped test is not evidence that a regression is absent.
    pub fn confirmed_pass(&self, dir: &Path, target: &Failure) -> io::Result<bool> {
        let text = fs::read_to_string(dir.join(super::REPORT))?;
        let value = Value::parse(&text).map_err(io::Error::other)?;
        if self.runner.is_python() {
            let id = node_id(&Selected {
                file: target.file.clone().unwrap_or_default(),
                name: target.label.clone(),
            });
            let passed = value.get("passed").map(Value::items).unwrap_or_default();
            return Ok(passed.iter().any(|test| test.as_str() == Some(&id)));
        }
        Ok(passed(self.runner, &value, dir, target))
    }

    /// Read the report a finished run wrote. `dirs` are removed from paths
    /// and messages.
    pub fn read_report(&self, report: &Path, stderr: &str, dirs: &[&Path]) -> Check {
        let Ok(text) = fs::read_to_string(report) else {
            let detail = stderr.lines().find(|line| !line.trim().is_empty());
            return Check::Inconclusive(format!(
                "The test runner wrote no report. {}",
                detail.unwrap_or_default()
            ));
        };
        match Value::parse(&text) {
            Ok(value) if self.runner.is_python() => python_report(&value, stderr, dirs),
            Ok(value) => Check::Report(failures(self.runner, &value, dirs)),
            Err(reason) => Check::Inconclusive(format!("Unreadable test report: {reason}")),
        }
    }
}

/// `tests/test_cart.py::TestCart::test_total`, or only the file.
fn node_id(only: &Selected) -> String {
    match only.name.is_empty() {
        true => only.file.clone(),
        false => format!("{}::{}", only.file, only.name),
    }
}

/// pytest's exit codes for its own errors: internal, and wrong usage.
const PYTEST_ERRORS: [&str; 2] = ["3", "4"];

fn python_report(report: &Value, stderr: &str, dirs: &[&Path]) -> Check {
    let failed = report.get("failed").map(Value::items).unwrap_or_default();
    let code = match report.get("code") {
        Some(Value::Number(code)) => code.as_str(),
        _ => "",
    };
    // pytest stops if it cannot load a `conftest.py`. That is a failure of
    // the project, not of pytest.
    if failed.is_empty()
        && code == "4"
        && let Some(failure) = broken_conftest(&clean(stderr, dirs))
    {
        return Check::Report(vec![failure]);
    }
    // A test that is not found is wrong usage too, and says so.
    let missing = stderr.contains("not found: ") || stderr.contains("found no collectors for");
    if failed.is_empty() && PYTEST_ERRORS.contains(&code) && !missing {
        return Check::Inconclusive(format!("pytest could not start. {}", stderr.trim()));
    }
    let found = failed.iter().map(|test| {
        let text = |key: &str| test.get(key).and_then(Value::as_str).unwrap_or_default();
        let (file, name) = (text("file"), text("name"));
        let message = clean(text("message"), dirs);
        // Explanations such as `+  where 3 = total([1, 2])` follow the code.
        let message = message
            .lines()
            .map(str::trim_end)
            .filter(|line| {
                let line = line.trim_start().strip_prefix('+').unwrap_or_default();
                let line = line.trim_start();
                !line.starts_with("where ") && !line.starts_with("and ")
            })
            .filter(|line| !line.is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        let mut shown = format!("{file} > {name}\n{message}");
        let mut function = "";
        if let Some([path, line, raised_in]) = test.get("frame").map(Value::items)
            && let (Some(path), Value::Number(line)) = (path.as_str(), line)
        {
            function = raised_in.as_str().unwrap_or_default();
            let path = clean(path, dirs);
            let place = format!("File \"{path}\", line {line}, in {function}");
            shown.push_str(&format!("\n    {}", traceback::short(&place)));
        }
        Failure {
            label: name.to_owned(),
            file: Some(file.to_owned()),
            text: shown,
            key: format!(
                "{file}\u{1f}{name}\u{1f}{}",
                traceback::key(&message, function)
            ),
        }
    });
    Check::Report(found.collect())
}

/// The error in a `conftest.py`, from lines such as
/// `ImportError while loading conftest '/w/tests/conftest.py'.` and
/// `E   ModuleNotFoundError: No module named 'shop'`.
fn broken_conftest(stderr: &str) -> Option<Failure> {
    let (_, rest) = stderr.split_once("while loading conftest '")?;
    let (file, rest) = rest.split_once('\'')?;
    let file = file.replace('\\', "/");
    let message = rest
        .lines()
        .filter_map(|line| line.strip_prefix("E "))
        .next_back()?
        .trim();
    Some(Failure {
        label: FILE.to_owned(),
        text: format!("{file} > {FILE}\n{message}"),
        key: format!("{file}\u{1f}{FILE}\u{1f}{}", traceback::key(message, "")),
        file: Some(file),
    })
}

/// Both runners read `-t` as a regular expression, matched against the
/// names of the test and its groups. This one matches only `name`.
fn pattern(name: &str) -> String {
    let mut escaped = String::from("^");
    for c in name.chars() {
        if "\\^$.*+?()[]{}|/".contains(c) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped.push('$');
    escaped
}

fn passed(runner: Runner, report: &Value, dir: &Path, target: &Failure) -> bool {
    let Some(results) = report.get("testResults") else {
        return false;
    };
    results.items().iter().any(|file| {
        let name = file.get("name").and_then(Value::as_str).unwrap_or_default();
        let path = clean(name, &[dir]).replace('\\', "/");
        if target.file.as_ref() != Some(&path) {
            return false;
        }
        let ok = |v: &Value| v.get("status").and_then(Value::as_str) == Some("passed");
        if target.label == FILE {
            return ok(file);
        }
        file.get("assertionResults").is_some_and(|tests| {
            tests
                .items()
                .iter()
                .any(|test| ok(test) && full_name(runner, test) == target.label)
        })
    })
}

fn failures(runner: Runner, report: &Value, dirs: &[&Path]) -> Vec<Failure> {
    let mut found = Vec::new();
    for file in report
        .get("testResults")
        .map(Value::items)
        .unwrap_or_default()
    {
        let path = file.get("name").and_then(Value::as_str).unwrap_or_default();
        let path = clean(path, dirs).replace('\\', "/");
        let tests = file
            .get("assertionResults")
            .map(Value::items)
            .unwrap_or_default();
        let mut failed = false;
        for test in tests {
            if test.get("status").and_then(Value::as_str) != Some("failed") {
                continue;
            }
            failed = true;
            let name = full_name(runner, test);
            let message = test
                .get("failureMessages")
                .map(Value::items)
                .unwrap_or_default()
                .first()
                .and_then(Value::as_str)
                .map(|m| headline(&clean(m, dirs)))
                .unwrap_or_default();
            found.push(failure(&path, &name, &message));
        }
        // A file that cannot load has a message and no failing tests.
        let message = file
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or_default();
        if !failed && !message.trim().is_empty() {
            found.push(failure(&path, FILE, &headline(&clean(message, dirs))));
        }
    }
    found
}

/// The name `-t` matches: Jest joins the names of the groups and the test
/// with spaces, Vitest with " > ".
fn full_name(runner: Runner, test: &Value) -> String {
    if runner == Runner::Jest
        && let Some(name) = test.get("fullName").and_then(Value::as_str)
    {
        return name.trim().to_owned();
    }
    let mut parts: Vec<&str> = test
        .get("ancestorTitles")
        .map(Value::items)
        .unwrap_or_default()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    parts.extend(test.get("title").and_then(Value::as_str));
    parts.join(match runner {
        Runner::Jest => " ",
        _ => " > ",
    })
}

/// The message without its stack trace or code frame.
fn headline(message: &str) -> String {
    message
        .lines()
        .take_while(|line| !line.trim_start().starts_with("at ") && !line.starts_with(" ❯"))
        .map(str::trim_end)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn failure(file: &str, name: &str, message: &str) -> Failure {
    Failure {
        label: name.to_owned(),
        file: Some(file.to_owned()),
        text: format!("{file} > {name}\n{message}"),
        key: format!("{file}\u{1f}{name}\u{1f}{}", without_positions(message)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPORT: &str = r#"{"numFailedTests": 1, "testResults": [
      {"name": "C:/w/src/cart.test.ts", "status": "failed", "message": "",
       "assertionResults": [
         {"ancestorTitles": ["cart"], "title": "adds", "fullName": "cart adds", "status": "passed", "failureMessages": []},
         {"ancestorTitles": ["cart"], "title": "totals", "fullName": "cart totals", "status": "failed",
          "failureMessages": ["AssertionError: expected 3 to be 4 // Object.is equality\n    at C:/w/src/cart.test.ts:9:21"]}
       ]},
      {"name": "C:/w/src/broken.test.ts", "status": "failed", "message": "SyntaxError: Unexpected token (3:4)\n    at x", "assertionResults": []}
    ]}"#;

    #[test]
    fn confirms_only_the_selected_test_passed() {
        let dir = Path::new("C:/w");
        let target = failure("src/cart.test.ts", "cart > adds", "original bug");
        let check =
            |report: &str| passed(Runner::Vitest, &Value::parse(report).unwrap(), dir, &target);
        assert!(check(REPORT));
        assert!(!check(&REPORT.replace("passed", "skipped")));
        assert!(!check(&REPORT.replace("adds", "renamed")));
        assert!(!check(&REPORT.replace("cart.test.ts", "other.test.ts")));
    }

    #[test]
    fn reads_failing_tests_and_files_that_cannot_load() {
        let dir = std::env::temp_dir().join(format!("repro-report-{}", std::process::id()));
        fs::write(&dir, REPORT).unwrap();
        let vitest = TestRunner {
            runner: Runner::Vitest,
            version: "5.0.0".into(),
            program: PathBuf::new(),
        };
        let check = vitest.read_report(&dir, "", &[Path::new("C:/w")]);
        fs::remove_file(&dir).unwrap();
        let Check::Report(found) = check else {
            panic!("{check:?}");
        };
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].label, "cart > totals");
        assert_eq!(found[0].file.as_deref(), Some("src/cart.test.ts"));
        assert_eq!(
            found[0].text,
            "src/cart.test.ts > cart > totals\nAssertionError: expected 3 to be 4 // Object.is equality"
        );
        assert_eq!(found[1].label, "(file)");
        assert!(
            found[1].key.ends_with("SyntaxError: Unexpected token "),
            "{}",
            found[1].key
        );
    }

    #[test]
    fn reads_the_report_of_python_tests() {
        let report = r#"{"code": 1, "passed": [], "failed": [
          {"file": "tests/test_cart.py", "name": "test_total",
           "message": "AssertionError: assert 3 == 4\n +  where 3 = total([1, 2])", "frame": null},
          {"file": "tests/test_cart.py", "name": "TestCart::test_empty",
           "message": "TypeError: no", "frame": ["C:\\w\\shop\\cart.py", 3, "price"]}]}"#;
        let read = |report: &str, stderr: &str| {
            python_report(
                &Value::parse(report).unwrap(),
                stderr,
                &[Path::new(r"C:\w")],
            )
        };
        let Check::Report(found) = read(report, "") else {
            panic!("no report");
        };
        assert_eq!(
            found[0].text,
            "tests/test_cart.py > test_total\nAssertionError: assert 3 == 4"
        );
        assert!(
            found[1]
                .text
                .ends_with("\n    File \"shop\\cart.py\", line 3, in price")
        );
        // The arguments may shrink; the values that differ may not.
        let Check::Report(smaller) = read(&report.replace("total([1, 2])", "total([3])"), "")
        else {
            panic!("no report");
        };
        assert!(smaller[0].same(&found[0]));

        let empty = |code: &str| format!(r#"{{"code": {code}, "passed": [], "failed": []}}"#);
        assert!(matches!(
            read(&empty("4"), "usage: pytest"),
            Check::Inconclusive(_)
        ));
        let conftest = "ImportError while loading conftest 'C:\\w\\tests\\conftest.py'.\n\
             tests\\conftest.py:2: in <module>\n    from shop import nothing\n\
             E   ModuleNotFoundError: No module named 'shop'";
        let Check::Report(found) = read(&empty("4"), conftest) else {
            panic!("no report");
        };
        assert_eq!(
            found[0].text,
            "tests/conftest.py > (file)\nModuleNotFoundError: No module named 'shop'"
        );
        let missing = "ERROR: not found: /w/tests/test_cart.py::test_total";
        assert_eq!(read(&empty("4"), missing), Check::Report(Vec::new()));
        assert_eq!(read(&empty("5"), ""), Check::Report(Vec::new()));
    }

    #[test]
    fn selects_one_test_by_its_exact_name() {
        assert_eq!(pattern("cart (total) 1+1"), r"^cart \(total\) 1\+1$");
        let runner = TestRunner {
            runner: Runner::Vitest,
            version: "3.0.0".into(),
            program: PathBuf::from("node_modules/vitest/vitest.mjs"),
        };
        let only = Selected {
            file: "src/a.test.ts".into(),
            name: "cart totals".into(),
        };
        let args = runner.args(Path::new("r.json"), Some(&only));
        assert_eq!(
            &args[1..4],
            ["run", "--reporter=json", "--outputFile=r.json"]
        );
        assert_eq!(&args[4..], ["src/a.test.ts", "-t", "^cart totals$"]);
        assert_eq!(
            runner.command_line(&only),
            "npx vitest run src/a.test.ts -t \"^cart totals$\""
        );
    }
}
