//! Repro keeps working when nobody reads its output, for example after
//! `| Select-Object -First 1` or `| head -1` has closed the pipe.

use std::process::{Command, ExitStatus, Stdio};

/// Run Repro with standard output or standard error already closed.
fn run_unread(args: &[&str], close_stdout: bool) -> ExitStatus {
    let mut command = Command::new(env!("CARGO_BIN_EXE_repro"));
    command.args(args).stdin(Stdio::null());
    if close_stdout {
        command.stdout(Stdio::piped()).stderr(Stdio::null());
    } else {
        command.stdout(Stdio::null()).stderr(Stdio::piped());
    }
    let mut child = command.spawn().unwrap();
    // Closing our end of the pipe makes every later write fail.
    drop(child.stdout.take());
    drop(child.stderr.take());
    child.wait().unwrap()
}

#[test]
fn a_closed_pipe_does_not_change_the_exit_code() {
    // Incorrect arguments print the usage to standard error.
    assert_eq!(run_unread(&[], false).code(), Some(2));
    assert_eq!(run_unread(&["--version"], true).code(), Some(0));
    assert_eq!(run_unread(&["--help"], true).code(), Some(0));
}
