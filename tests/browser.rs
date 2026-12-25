//! The script that reports errors in a visitor's browser.

use std::path::Path;
use std::process::Command;

#[test]
fn errors_in_a_page_are_reported_without_private_text() {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/browser.mjs");
    let output = Command::new("node").arg(script).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
