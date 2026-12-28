//! What a check reports, and whether a candidate still shows the target.

use std::fmt;

/// One failure a check reported: a compiler error, an uncaught exception, a
/// failing test or an error line from a build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    /// A short name, such as `TS2322`, `TypeError` or a test's name.
    pub label: String,
    /// The project file it is reported in, with forward slashes.
    pub file: Option<String>,
    /// What people read.
    pub text: String,
    /// What must stay the same. Line numbers and folders are left out.
    pub key: String,
}

impl Failure {
    pub fn same(&self, other: &Failure) -> bool {
        self.key == other.key
    }

    /// Whether a test found a wrong value, as in `AssertionError: 4 != 2`,
    /// `assert 4 == 2` or `expect(received).toBe(expected)`.
    pub fn is_assertion(&self) -> bool {
        let message = self
            .text
            .split_once('\n')
            .map_or("", |(_, message)| message);
        ["AssertionError", "assert ", "expect("]
            .iter()
            .any(|start| message.starts_with(start))
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// One run of a check. Only `Report` says anything about the code.
#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    Report(Vec<Failure>),
    Inconclusive(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Match,
    Mismatch,
    Inconclusive(String),
}

impl Check {
    /// The target must remain. Unless `allow_new` is set, nothing outside the
    /// first report may appear either, so a candidate cannot trade the bug
    /// for a different one.
    pub fn judge(&self, target: &Failure, known: &[Failure], allow_new: bool) -> Verdict {
        match self {
            Self::Inconclusive(reason) => Verdict::Inconclusive(reason.clone()),
            Self::Report(found)
                if found.iter().any(|f| f.same(target))
                    && (allow_new || found.iter().all(|f| known.iter().any(|k| k.same(f)))) =>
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

    fn failure(key: &str) -> Failure {
        Failure {
            label: key.to_owned(),
            file: None,
            text: key.to_owned(),
            key: key.to_owned(),
        }
    }

    #[test]
    fn knows_a_wrong_value_from_an_error() {
        let found = |message: &str| {
            let mut failure = failure("a");
            failure.text = format!("tests/test_a.py > test_a\n{message}");
            failure.is_assertion()
        };
        assert!(found("AssertionError: 4 != 2"));
        assert!(found("assert 4 == 2"));
        assert!(found("expect(received).toBe(expected)"));
        assert!(!found("TypeError: expect( is not a function"));
        assert!(!found("KeyError: 'coffee'"));
    }

    #[test]
    fn keeps_the_target_and_rejects_new_failures_unless_allowed() {
        let known = [failure("a"), failure("b")];
        let report = |keys: &[&str]| Check::Report(keys.iter().map(|k| failure(k)).collect());
        assert_eq!(
            report(&["a"]).judge(&known[0], &known, false),
            Verdict::Match
        );
        assert_eq!(
            report(&["b", "a"]).judge(&known[0], &known, false),
            Verdict::Match
        );
        assert_eq!(
            report(&["b"]).judge(&known[0], &known, false),
            Verdict::Mismatch
        );
        assert_eq!(
            report(&["a", "c"]).judge(&known[0], &known, false),
            Verdict::Mismatch
        );
        assert_eq!(
            report(&["a", "c"]).judge(&known[0], &known, true),
            Verdict::Match
        );
        let crashed = Check::Inconclusive("crash".into());
        assert!(matches!(
            crashed.judge(&known[0], &known, false),
            Verdict::Inconclusive(_)
        ));
    }
}
