//! Only dummy credentials and a loopback Cloud API are used.
use repro::project::Workspace;
use std::process::Command;

#[test]
fn share_and_logout_against_local_cloud() {
    let work = Workspace::new(&Default::default()).unwrap();
    let output = Command::new("node")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cloud.mjs"))
        .arg(env!("CARGO_BIN_EXE_repro"))
        .arg(work.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
