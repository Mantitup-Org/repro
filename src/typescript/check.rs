//! Turn a compiler run into failures.

use super::diagnostic::{self, Diagnostic};
use crate::oracle::{Check, Failure};
use crate::runner;

/// Read one finished compiler run.
pub fn read(code: Option<i32>, stdout: &str, stderr: &str) -> Check {
    match (code, diagnostic::parse_output(stdout)) {
        (Some(0), Ok(found)) if found.is_empty() => Check::Report(Vec::new()),
        (Some(1 | 2), Ok(found)) if !found.is_empty() => {
            Check::Report(found.iter().map(failure).collect())
        }
        (_, Err(line)) => Check::Inconclusive(format!("Unexpected compiler output: {line}")),
        (code, Ok(_)) => {
            let detail = stderr.lines().find(|line| !line.trim().is_empty());
            Check::Inconclusive(format!(
                "The compiler ended with {}. {}",
                runner::describe_code(code),
                detail.unwrap_or_default()
            ))
        }
    }
}

/// The same code and message in the same file is the same error. Positions
/// may differ.
pub fn failure(diagnostic: &Diagnostic) -> Failure {
    Failure {
        label: diagnostic.code.clone(),
        file: diagnostic.file.clone(),
        text: diagnostic.to_string(),
        key: format!(
            "{}\u{1f}{}\u{1f}{}",
            diagnostic.file.as_deref().unwrap_or_default(),
            diagnostic.code,
            diagnostic.message
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::Verdict;

    const TARGET: &str = "a.ts(1,1): error TS2322: No.";
    const OTHER: &str = "a.ts(2,1): error TS2304: Cannot find name 'x'.";

    fn judge(code: i32, stdout: &str) -> Verdict {
        let known: Vec<Failure> = diagnostic::parse_output(&format!("{TARGET}\n{OTHER}"))
            .unwrap()
            .iter()
            .map(failure)
            .collect();
        read(Some(code), stdout, "").judge(&known[0], &known, false)
    }

    #[test]
    fn accepts_the_target_with_or_without_the_original_neighbors() {
        assert_eq!(judge(2, TARGET), Verdict::Match);
        assert_eq!(judge(1, &format!("{OTHER}\n{TARGET}")), Verdict::Match);
    }

    #[test]
    fn rejects_a_lost_target_or_a_new_error() {
        assert_eq!(judge(0, ""), Verdict::Mismatch);
        assert_eq!(judge(2, OTHER), Verdict::Mismatch);
        let new = "b.ts(1,1): error TS2307: Cannot find module './a'.";
        assert_eq!(judge(2, &format!("{TARGET}\n{new}")), Verdict::Mismatch);
    }

    #[test]
    fn a_crash_says_nothing_about_the_code() {
        for (code, stdout) in [
            (1, ""),
            (134, TARGET),
            (2, "Error: Debug Failure.\n    at check"),
        ] {
            let verdict = judge(code, stdout);
            assert!(matches!(verdict, Verdict::Inconclusive(_)), "{verdict:?}");
        }
    }
}
