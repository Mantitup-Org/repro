//! Recognize wrong output from a command that does not fail, such as a line
//! that says `Total: NaN`.

use super::command::without_positions;
use super::failure::{Check, Failure};

/// The label of an error the command printed besides the wrong output.
pub const LOGGED: &str = "Printed error";

/// Read the cleaned output of a finished command. Every line that contains
/// `wrong` is a failure of its own.
pub fn read(code: Option<i32>, output: &str, wrong: &str) -> Check {
    let mut found: Vec<Failure> = Vec::new();
    for line in output.lines().map(str::trim) {
        if line.contains(wrong) {
            add(
                &mut found,
                Failure {
                    label: wrong.to_owned(),
                    file: None,
                    text: line.to_owned(),
                    key: format!("output\u{1f}{}", key(line, wrong)),
                },
            );
        }
    }
    for other in others(code, output) {
        if !other.text.contains(wrong) {
            add(&mut found, other);
        }
    }
    Check::Report(found)
}

/// Errors the command printed, and a crash. A candidate must not add one:
/// broken code can end in the same wrong result for a different reason.
pub fn others(code: Option<i32>, output: &str) -> Vec<Failure> {
    let mut found = Vec::new();
    for line in output.lines().map(str::trim).filter(|l| is_error(l)) {
        add(
            &mut found,
            Failure {
                label: LOGGED.to_owned(),
                file: None,
                text: line.to_owned(),
                key: format!("printed\u{1f}{}", without_numbers(&without_positions(line))),
            },
        );
    }
    if code != Some(0) {
        found.push(Failure {
            label: "Crash".to_owned(),
            file: None,
            text: "The command did not end normally".to_owned(),
            key: "crash".to_owned(),
        });
    }
    found
}

fn add(found: &mut Vec<Failure>, failure: Failure) {
    if !found.iter().any(|f| f.same(&failure)) {
        found.push(failure);
    }
}

/// Lines such as `TypeError: x is not a function` or
/// `Error [ERR_X]: No`, also after a prefix such as `Uncaught`.
fn is_error(line: &str) -> bool {
    line.split_once(':').is_some_and(|(before, _)| {
        let name = before
            .split_whitespace()
            .rfind(|word| !word.starts_with('['));
        name.is_some_and(|name| {
            name.ends_with("Error")
                && name
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.'))
        })
    })
}

/// The line with its numbers left out, except in the text that is wrong. A
/// time or a duration is different on every run.
fn key(line: &str, wrong: &str) -> String {
    line.split(wrong)
        .map(without_numbers)
        .collect::<Vec<_>>()
        .join(wrong)
}

/// `text` with every number, such as `12` or `1,299.50`, written as `#`.
pub fn without_numbers(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if !c.is_ascii_digit() {
            out.push(c);
            continue;
        }
        out.push('#');
        loop {
            let mut ahead = chars.clone();
            match (ahead.next(), ahead.next()) {
                (Some(d), _) if d.is_ascii_digit() => {}
                (Some('.' | ','), Some(d)) if d.is_ascii_digit() => {}
                _ => break,
            }
            chars.next();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(code: i32, output: &str, wrong: &str) -> Vec<Failure> {
        match read(Some(code), output, wrong) {
            Check::Report(found) => found,
            stopped => panic!("{stopped:?}"),
        }
    }

    #[test]
    fn each_different_line_with_the_text_is_a_failure() {
        let output = "Items: 2\nTotal: NaN\n  Total: NaN\nAverage: NaN\n";
        let found = report(0, output, "NaN");
        let lines: Vec<&str> = found.iter().map(|f| f.text.as_str()).collect();
        assert_eq!(lines, ["Total: NaN", "Average: NaN"]);
        assert!(report(0, "Total: 12", "NaN").is_empty());
    }

    #[test]
    fn numbers_may_change_except_the_wrong_one() {
        let same =
            |a: &str, b: &str, wrong: &str| report(0, a, wrong)[0].same(&report(0, b, wrong)[0]);
        assert!(same(
            "12:30:01 total 1,299.50 NaN",
            "12:31:59 total 7 NaN",
            "NaN"
        ));
        assert!(same("took 12 ms, total 107", "took 9 ms, total 107", "107"));
        assert!(!same("Total: NaN", "Average: NaN", "NaN"));
        assert!(report(0, "total 117", "107").is_empty());
    }

    #[test]
    fn notices_printed_errors_and_crashes() {
        let output = "Total: NaN\nCould not save TypeError: x is not a function\nError [ERR_A]: b";
        let found = report(1, output, "NaN");
        let labels: Vec<&str> = found.iter().map(|f| f.label.as_str()).collect();
        assert_eq!(labels, ["NaN", LOGGED, LOGGED, "Crash"]);
        assert!(others(Some(0), "Errors: none\nNo error: ok").is_empty());
        // The wrong text can be an error message itself.
        assert_eq!(report(0, "TypeError: no", "no").len(), 1);
    }
}
