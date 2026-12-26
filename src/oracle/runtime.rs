//! Recognize the same uncaught error after the code has moved. Python errors
//! are read by `traceback`.
//!
//! Node.js prints the code location, the error and its stack:
//!
//! ```text
//! /app/src/cart.js:3
//!   return order.coupon.code;
//!                       ^
//!
//! TypeError: Cannot read properties of undefined (reading 'code')
//!     at couponCode (/app/src/cart.js:3:23)
//! ```
//!
//! The error and the function that threw it must stay the same. The file and
//! line may change, so that code can move between files.

use super::command::without_positions;
use super::failure::{Check, Failure};
use super::traceback;

/// Read the cleaned output of a finished command.
pub fn read(code: Option<i32>, stderr: &str) -> Check {
    if code == Some(0) {
        return Check::Report(Vec::new());
    }
    match traceback::parse(stderr).or_else(|| parse(stderr)) {
        Some(failure) => Check::Report(vec![failure]),
        None => Check::Inconclusive("Command failed without a recognizable error".to_owned()),
    }
}

fn parse(stderr: &str) -> Option<Failure> {
    let lines: Vec<&str> = stderr.lines().collect();
    let Some(first_frame) = lines.iter().position(|line| is_frame(line)) else {
        return fallback(&lines);
    };
    // The error is the block of lines just above the stack.
    let start = lines[..first_frame]
        .iter()
        .rposition(|line| line.trim().is_empty())
        .map_or(0, |blank| blank + 1);
    let message = lines[start..first_frame].join("\n");
    if message.trim().is_empty() {
        return fallback(&lines);
    }
    let frame = lines[first_frame].trim();
    let function = function_name(frame);
    let label = message
        .split([':', ' ', '\n'])
        .next()
        .unwrap_or("Error")
        .to_owned();
    Some(Failure {
        label,
        file: frame_file(frame),
        text: format!("{message}\n    {frame}"),
        key: format!("{}\u{1f}{function}", without_positions(&message)),
    })
}

/// A crash without a stack, such as `throw "text"`: the first line after
/// the quoted code and its `^` marker.
fn fallback(lines: &[&str]) -> Option<Failure> {
    let after_code = lines
        .iter()
        .position(|line| line.trim_start().starts_with('^'))
        .map_or(0, |marker| marker + 1);
    let line = lines[after_code..]
        .iter()
        .map(|line| line.trim())
        .find(|line| {
            !line.is_empty() && !line.starts_with("Node.js v") && !line.starts_with("(Use `node")
        })?;
    Some(Failure {
        label: "Error".to_owned(),
        file: None,
        text: line.to_owned(),
        key: without_positions(line),
    })
}

fn is_frame(line: &str) -> bool {
    line.starts_with("    at ")
}

/// `couponCode` from `at couponCode (file:3:23)`, and `<anonymous>` for a
/// frame that only names a file.
fn function_name(frame: &str) -> String {
    let frame = frame.trim_start_matches("at ").trim_start_matches("async ");
    match frame.rsplit_once(" (") {
        Some((name, _)) => name.trim().to_owned(),
        None => "<anonymous>".to_owned(),
    }
}

/// The project file in a frame, without its position.
fn frame_file(frame: &str) -> Option<String> {
    let location = match frame.rsplit_once(" (") {
        Some((_, rest)) => rest.trim_end_matches(')'),
        None => frame.trim_start_matches("at ").trim_start_matches("async "),
    };
    let file = without_positions(location).replace('\\', "/");
    let inside = !file.starts_with("node:")
        && !file.contains("node_modules/")
        && !file.starts_with('/')
        && !file.contains(":/")
        && !file.is_empty();
    inside.then_some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CRASH: &str = "src/cart.js:3
  return order.coupon.code;
                      ^

TypeError: Cannot read properties of undefined (reading 'code')
    at couponCode (src/cart.js:3:23)
    at main (src/index.js:5:3)

Node.js v24.0.0
";

    #[test]
    fn keeps_the_error_and_the_throwing_function() {
        let Check::Report(found) = read(Some(1), CRASH) else {
            panic!("no report");
        };
        let failure = &found[0];
        assert_eq!(failure.label, "TypeError");
        assert_eq!(failure.file.as_deref(), Some("src/cart.js"));
        assert!(failure.text.ends_with("at couponCode (src/cart.js:3:23)"));

        let moved = CRASH.replace("src/cart.js:3:23", "src/index.js:40:2");
        let Check::Report(again) = read(Some(1), &moved) else {
            panic!("no report");
        };
        assert!(again[0].same(failure));
        let other = CRASH.replace("at couponCode", "at total");
        let Check::Report(other) = read(Some(1), &other) else {
            panic!("no report");
        };
        assert!(!other[0].same(failure));
    }

    #[test]
    fn a_silent_failure_is_inconclusive() {
        assert!(matches!(read(Some(1), ""), Check::Inconclusive(_)));
    }

    #[test]
    fn a_clean_exit_reports_nothing() {
        assert_eq!(read(Some(0), CRASH), Check::Report(Vec::new()));
    }

    #[test]
    fn reads_errors_without_a_stack() {
        let Check::Report(found) = read(
            Some(1),
            "src/a.js:1\nthrow 'no';\n^\nno\n(Use `node --trace-uncaught ...`)\n",
        ) else {
            panic!("no report");
        };
        assert_eq!(found[0].text, "no");
    }
}
