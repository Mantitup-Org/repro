//! Reduce the bundled JavaScript example.

use std::io::{self, Write};
use std::process::{Command, Stdio};

const DEMO: &str = include_str!("../../examples/checkout.cjs");
const TARGET: &str = "TypeError: Cannot read properties of undefined (reading 'code')";

use super::ui::Ui;

pub fn run(ui: &Ui) -> io::Result<()> {
    ui.banner("demo", "/   examples/checkout.cjs");
    verify(DEMO, "Original example")?;
    ui.ok("The original fails twice with the same TypeError");
    let lines: Vec<_> = DEMO.split_inclusive('\n').collect();
    let original = lines.len();
    let mut trials = 0;
    let reduced = repro::reduce(lines, |candidate| {
        trials += 1;
        run_node(&candidate.concat())
    })?;
    let result = reduced.concat();
    verify(&result, "Reduced example")?;
    ui.ok(format!(
        "{original} → {} lines in {trials} deletion trials · verified twice before and after",
        reduced.len()
    ));
    ui.info(format!("{TARGET} in formatCoupon"));
    ui.blank();
    repro::say!("{}", result.trim_end());
    Ok(())
}

fn verify(source: &str, stage: &str) -> io::Result<()> {
    for _ in 0..2 {
        if !run_node(source)? {
            return Err(io::Error::other(format!(
                "{stage} did not consistently reproduce {TARGET} in formatCoupon"
            )));
        }
    }
    Ok(())
}

// This runs the program itself, so it only ever receives the bundled example.
// Projects are type-checked through `repro::runner` and never executed.
fn run_node(source: &str) -> io::Result<bool> {
    let mut child = Command::new("node")
        .args(["--input-type=commonjs", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| io::Error::new(err.kind(), format!("Cannot start Node.js: {err}")))?;
    let written = child.stdin.take().unwrap().write_all(source.as_bytes());
    let output = child.wait_with_output()?;
    written?;
    Ok(matches_target(
        output.status.code(),
        &String::from_utf8_lossy(&output.stderr),
    ))
}

fn matches_target(status: Option<i32>, stderr: &str) -> bool {
    status == Some(1)
        && stderr.lines().any(|line| line == TARGET)
        && stderr
            .lines()
            .any(|line| line.trim().starts_with("at formatCoupon ("))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_exit_code_message_and_function() {
        let trace = format!("{TARGET}\n    at formatCoupon ([stdin]:3:8)");
        assert!(matches_target(Some(1), &trace));
        assert!(!matches_target(Some(0), &trace));
        assert!(!matches_target(
            Some(1),
            &trace.replace("formatCoupon", "other")
        ));
        assert!(!matches_target(
            Some(1),
            &trace.replace(TARGET, "SyntaxError: Unexpected token")
        ));
    }
}
