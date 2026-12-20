//! Decide what a compiler run says about a candidate.

use super::diagnostic::{self, Diagnostic};
use crate::runner;

/// One compiler run. Only `Report` says anything about the code.
#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    Report(Vec<Diagnostic>),
    Inconclusive(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Match,
    Mismatch,
    Inconclusive(String),
}

impl Check {
    /// Read one finished compiler run.
    pub fn read(code: Option<i32>, stdout: &str, stderr: &str) -> Self {
        match (code, diagnostic::parse_output(stdout)) {
            (Some(0), Ok(found)) if found.is_empty() => Self::Report(found),
            (Some(1 | 2), Ok(found)) if !found.is_empty() => Self::Report(found),
            (_, Err(line)) => Self::Inconclusive(format!("Unexpected compiler output: {line}")),
            (code, Ok(_)) => {
                let detail = stderr.lines().find(|line| !line.trim().is_empty());
                Self::Inconclusive(format!(
                    "The compiler ended with {}. {}",
                    runner::describe_code(code),
                    detail.unwrap_or_default()
                ))
            }
        }
    }

    /// The target must remain and nothing outside the first report may appear.
    pub fn judge(&self, target: &Diagnostic, known: &[Diagnostic]) -> Verdict {
        match self {
            Self::Inconclusive(reason) => Verdict::Inconclusive(reason.clone()),
            Self::Report(found)
                if found.iter().any(|d| d.same_error(target))
                    && found.iter().all(|d| known.iter().any(|k| k.same_error(d))) =>
            {
                Verdict::Match
            }
            Self::Report(_) => Verdict::Mismatch,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TARGET: &str = "a.ts(1,1): error TS2322: No.";
    const OTHER: &str = "a.ts(2,1): error TS2304: Cannot find name 'x'.";

    fn judge(code: i32, stdout: &str) -> Verdict {
        let known = diagnostic::parse_output(&format!("{TARGET}\n{OTHER}")).unwrap();
        Check::read(Some(code), stdout, "").judge(&known[0], &known)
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
