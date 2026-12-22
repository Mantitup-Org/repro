//! Run `repro scan` the way a developer would. These need only Node.js.

use std::path::Path;
use std::process::{Command, Output};

use repro::project::{Workspace, canonical};

fn orders() -> std::path::PathBuf {
    canonical(&Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/orders")).unwrap()
}

fn scan(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg("scan")
        .arg(orders())
        .args(args)
        .output()
        .unwrap()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn lists_failures_without_reducing_them() {
    let output = scan(&["--run", "node src/index.js"]);
    let text = stderr(&output);
    assert!(output.status.success(), "{text}");
    assert!(text.contains("1 failure found"), "{text}");
    assert!(text.contains("1. [node src/index.js]  TypeError"), "{text}");
    assert!(text.contains("--pick"), "{text}");
}

#[test]
fn reduces_every_failure_into_its_own_folder() {
    let temporary = Workspace::new(&Default::default()).unwrap();
    let out = temporary.path().join("all");
    let out_text = out.to_string_lossy().into_owned();
    let output = scan(&["--run", "node src/index.js", "--all", "--out", &out_text]);
    assert!(output.status.success(), "{}", stderr(&output));
    let code = std::fs::read_to_string(out.join("1-error/src/index.js")).unwrap();
    assert!(code.contains("order.coupon.code"), "{code}");
}

#[test]
fn explains_when_there_is_nothing_to_run() {
    let output = scan(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--run"), "{}", stderr(&output));
    let output = scan(&["--run", "node src/index.js", "--pick", "2"]);
    assert!(
        stderr(&output).contains("There is no failure 2"),
        "{}",
        stderr(&output)
    );
}
