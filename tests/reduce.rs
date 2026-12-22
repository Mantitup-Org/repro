//! Run `repro reduce` the way a developer would.
//!
//! The ignored tests use a real compiler. Install both examples once, then include them:
//!
//! ```text
//! npm ci --ignore-scripts --prefix examples/shop
//! npm ci --ignore-scripts --prefix examples/storefront
//! cargo test -- --include-ignored
//! ```

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use repro::project::{Files, Workspace, canonical};
use repro::runner::Limits;
use repro::typescript::Compiler;

const TARGET: &str = "error TS2322: Type 'string' is not assignable to type 'number'.";

fn example(name: &str) -> PathBuf {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    canonical(&examples.join(name)).unwrap()
}

fn shop() -> PathBuf {
    example("shop")
}

/// Every file below `dir` except installed packages.
fn read_tree(dir: &Path) -> Files {
    fn visit(root: &Path, dir: &Path, files: &mut Files) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                if !path.ends_with("node_modules") {
                    visit(root, &path, files);
                }
            } else {
                let name = path.strip_prefix(root).unwrap().to_string_lossy();
                files.insert(name.replace('\\', "/"), fs::read(&path).unwrap().into());
            }
        }
    }
    let mut files = BTreeMap::new();
    visit(dir, dir, &mut files);
    files
}

fn empty() -> Workspace {
    Workspace::new(&Files::new()).unwrap()
}

fn reduce(project: &Path, out: &Path, extra: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg("reduce")
        .arg(project)
        .args(["--diagnostic", "TS2322", "--out"])
        .arg(out)
        .args(extra)
        .output()
        .unwrap()
}

fn sources(files: &Files) -> Vec<&str> {
    files
        .keys()
        .filter(|name| name.starts_with("src/"))
        .map(String::as_str)
        .collect()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
#[ignore = "needs `npm ci` in examples/shop"]
fn exports_a_smaller_project_that_works_elsewhere() {
    let before = read_tree(&shop());
    let temporary = empty();
    let out = temporary.path().join("small");
    let output = reduce(&shop(), &out, &[]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(read_tree(&shop()), before, "the original was modified");

    let exported = read_tree(&out);
    assert_eq!(sources(&exported), ["src/cart.ts"]);
    assert!(exported["src/cart.ts"].len() < before["src/cart.ts"].len());
    let readme = String::from_utf8_lossy(&exported["README.md"]);
    assert!(readme.contains(TARGET), "{readme}");
    assert!(readme.contains("Verified twice"), "{readme}");

    // Check a second copy directly, without any of Repro's own code.
    let second = Workspace::new(&exported).unwrap();
    let replay = Command::new("node")
        .arg(shop().join("node_modules/typescript/bin/tsc"))
        .args(["--noEmit", "--pretty", "false", "-p", "tsconfig.json"])
        .current_dir(second.path())
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&replay.stdout);
    assert_eq!(report.lines().count(), 1, "{report}");
    assert!(report.starts_with("src/cart.ts("), "{report}");
    assert!(report.trim_end().ends_with(TARGET), "{report}");

    // Trying candidates side by side must not change the result.
    let one_at_a_time = temporary.path().join("one");
    let output = reduce(&shop(), &one_at_a_time, &["--jobs", "1"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(
        read_tree(&one_at_a_time)["src/cart.ts"],
        exported["src/cart.ts"]
    );
}

/// A React app made with Vite. Its configuration forbids unused code, which
/// must not stop Repro from deleting the last use of something.
#[test]
#[ignore = "needs `npm ci` in examples/storefront"]
fn reduces_a_react_app_to_the_files_behind_the_error() {
    let app = example("storefront");
    let before = read_tree(&app);
    let temporary = empty();
    let out = temporary.path().join("small");
    let output = reduce(&app, &out, &["--project", "tsconfig.app.json"]);
    assert!(output.status.success(), "{}", stderr(&output));
    assert_eq!(read_tree(&app), before, "the original was modified");
    let exported = read_tree(&out);
    // Everything the error needs is merged into the file that reports it.
    let file = "src/components/CartSummary.tsx";
    assert_eq!(sources(&exported), [file]);
    let code = String::from_utf8_lossy(&exported[file]);
    for needed in ["function Price", "formatMoney(", "cents={total}"] {
        assert!(code.contains(needed), "{needed} in {code}");
    }
    assert!(code.lines().count() < 45, "{code}");
    // React itself is not needed for this type error.
    let manifest = String::from_utf8_lossy(&exported["package.json"]);
    assert!(!manifest.contains("\"react\""), "{manifest}");
}

#[test]
#[ignore = "needs `npm ci` in examples/shop"]
fn asks_which_error_and_respects_the_time_limit() {
    let mut files = read_tree(&shop());
    files.insert(
        "src/second.ts".to_owned(),
        b"export const second: number = \"two\";\n"
            .as_slice()
            .into(),
    );
    let project = Workspace::new(&files).unwrap();
    let compiler = Compiler::new(shop(), "tsconfig.json", "TS2322", Limits::seconds(60));
    project.link_packages(&compiler, &[String::new()]).unwrap();
    let temporary = empty();
    let out = temporary.path().join("small");

    let ambiguous = reduce(project.path(), &out, &[]);
    assert_eq!(ambiguous.status.code(), Some(1));
    let message = stderr(&ambiguous);
    assert!(message.contains("--pick"), "{message}");
    assert!(message.contains("1. src/cart.ts("), "{message}");
    assert!(message.contains("2. src/second.ts("), "{message}");
    assert!(!out.exists());

    let limited = reduce(project.path(), &out, &["--pick", "2", "--time-limit", "1"]);
    let message = stderr(&limited);
    assert!(limited.status.success(), "{message}");
    assert!(message.contains("Time ran out"), "{message}");
    assert!(out.join("src/second.ts").exists());
}

#[test]
fn refuses_unsafe_destinations_before_doing_any_work() {
    let placeholder = |name: &str| (name.to_owned(), b"{}".as_slice().into());
    let project = Workspace::new(&Files::from([
        placeholder("tsconfig.json"),
        placeholder("node_modules/typescript/bin/tsc"),
    ]))
    .unwrap();

    let inside = project.path().join("new/small");
    let output = reduce(project.path(), &inside, &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("outside the project"));
    assert!(!project.path().join("new").exists());

    let occupied = Workspace::new(&Files::from([placeholder("notes.txt")])).unwrap();
    let output = reduce(project.path(), occupied.path(), &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("not an empty folder"));
    assert_eq!(read_tree(occupied.path()).len(), 1);
}

#[test]
fn explains_a_missing_compiler() {
    let project = Workspace::new(&Files::from([(
        "tsconfig.json".to_owned(),
        b"{}".as_slice().into(),
    )]))
    .unwrap();
    let temporary = empty();
    let output = reduce(project.path(), &temporary.path().join("small"), &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("Install the project's dependencies first"));
}
