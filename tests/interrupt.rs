//! Stopping Repro with a signal also stops the commands it started, as a
//! job object does on Windows. Needs only Node.js.
#![cfg(unix)]

use std::fs;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use repro::project::{Files, Workspace};

const SIGINT: i32 = 2;
const SIGTERM: i32 = 15;

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

/// Whether `pid` is running. A process that ended but was not waited for
/// does not count.
fn running(pid: &str) -> bool {
    let output = Command::new("ps")
        .args(["-o", "stat=", "-p", pid])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&output.stdout);
    !state.trim().is_empty() && !state.trim().starts_with('Z')
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < Duration::from_secs(60), "{what}");
        thread::sleep(Duration::from_millis(50));
    }
}

fn stops_its_commands_on(signal: i32) {
    let temporary = Workspace::new(&Files::new()).unwrap();
    let pid_file = temporary.path().join("pid");
    // A command that records its id, then never ends.
    let hang = format!(
        "node -e \"require('fs').writeFileSync(process.argv[1], String(process.pid)); \
         setInterval(() => {{}}, 1000)\" {}",
        pid_file.display()
    );
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut repro = Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg("reduce")
        .arg(examples.join("orders"))
        .args(["--run", &hang, "--out"])
        .arg(temporary.path().join("small"))
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();

    until("the command did not start", || pid_file.exists());
    let mut pid = String::new();
    until("the command did not write its id", || {
        pid = fs::read_to_string(&pid_file).unwrap_or_default();
        !pid.is_empty()
    });
    assert!(running(&pid));

    // SAFETY: signals the Repro process this test started.
    unsafe { kill(repro.id() as i32, signal) };
    let status = repro.wait().unwrap();
    assert_eq!(status.signal(), Some(signal), "{status}");
    until(&format!("node {pid} is still running"), || !running(&pid));
}

#[test]
fn ctrl_c_stops_the_commands_it_started() {
    stops_its_commands_on(SIGINT);
}

#[test]
fn termination_stops_the_commands_it_started() {
    stops_its_commands_on(SIGTERM);
}
