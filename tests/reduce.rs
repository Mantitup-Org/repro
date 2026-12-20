//! Run `repro reduce` the way a developer would.
//!
//! The ignored tests use a real compiler. Install it once, then include them:
//!
//! ```text
//! npm ci --ignore-scripts --prefix examples/shop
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

fn shop() -> PathBuf {
    canonical(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/shop")).unwrap()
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
    assert!(!exported.contains_key("src/receipt.ts"));
    assert!(!exported.contains_key("src/index.ts"));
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
    let compiler = Compiler {
        config: "tsconfig.json".to_owned(),
        limits: Limits::seconds(60),
        root: shop(),
    };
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
