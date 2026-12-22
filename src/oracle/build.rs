//! Recognize the same build error in the output of any build tool.
//!
//! Vite, Next.js, webpack, esbuild and the TypeScript compiler all print
//! errors differently, but each error has a line that says what is wrong,
//! such as `Module not found: Can't resolve './theme'`. A failed build reports
//! those lines, without positions, as its failures.

use super::command::without_positions;
use super::failure::{Check, Failure};

/// Words that mark a line as an error.
const ERROR_WORDS: &[&str] = &[
    "error",
    "failed to",
    "cannot",
    "can't",
    "could not",
    "not found",
    "unexpected",
    "is not",
    "missing",
    "✘",
];

/// Read the cleaned output of a finished build. A build that succeeds
/// reports nothing. A failed build without a recognizable line reports its
/// exit code.
pub fn read(code: Option<i32>, output: &str) -> Check {
    if code == Some(0) {
        return Check::Report(Vec::new());
    }
    let mut found: Vec<Failure> = Vec::new();
    for line in output.lines().map(str::trim).filter(|line| is_error(line)) {
        let failure = failure(line);
        if !found.iter().any(|f| f.same(&failure)) {
            found.push(failure);
        }
    }
    if found.is_empty() {
        let code = code.map_or("a signal".to_owned(), |code| format!("exit code {code}"));
        found.push(failure(&format!("The build ended with {code}")));
    }
    Check::Report(found)
}

/// Summaries that only count errors, such as `Build failed with 1 error:`
/// or `Found 2 errors.`, which any failed build could print.
const SUMMARIES: &[&str] = &[
    "failed with",
    "found ",
    "errors occurred",
    "error occurred",
    "compiled with",
    "error during",
    "npm error",
    "npm err!",
    "elifecycle",
    "command failed",
];

fn is_error(line: &str) -> bool {
    let lower = line.to_lowercase();
    // Stack frames name the tool's own functions.
    if lower.starts_with("at ") || SUMMARIES.iter().any(|summary| lower.contains(summary)) {
        return false;
    }
    // Code frames draw boxes and arrows, which are not words.
    let words = lower
        .split_whitespace()
        .filter(|word| word.chars().any(char::is_alphanumeric))
        .count();
    // Headings such as `error during build:` or `Failed to compile.` say
    // nothing about which error it was.
    ERROR_WORDS.iter().any(|word| lower.contains(word)) && words > 3
}

fn failure(line: &str) -> Failure {
    Failure {
        label: "build".to_owned(),
        file: None,
        text: line.to_owned(),
        key: without_positions(line)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(output: &str) -> Vec<String> {
        match read(Some(1), output) {
            Check::Report(found) => found.into_iter().map(|f| f.text).collect(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn finds_the_lines_that_name_the_error() {
        let vite = "vite v7.0.0 building for production...\n\
                    x Build failed in 45ms\n\
                    error during build:\n\
                    [vite]: Rollup failed to resolve import \"./theme\" from \"src/main.tsx\".\n";
        assert_eq!(
            lines(vite),
            ["[vite]: Rollup failed to resolve import \"./theme\" from \"src/main.tsx\"."]
        );
        let next = "Failed to compile.\n\n./src/app/page.tsx:5:7\n\
                    Type error: Type 'string' is not assignable to type 'number'.\n";
        assert_eq!(
            lines(next),
            ["Type error: Type 'string' is not assignable to type 'number'."]
        );
        let rolldown = "error during build:\n  Build failed with 1 error:\n\n  \
                        [MISSING_EXPORT] \"formatDate\" is not exported by \"src/dates.ts\".\n  \
                        ╰────── Missing export\n  │               ╰────── Missing export\n      \
                        at aggregateBindingErrorsIntoJsError (file:///x/rolldown/error.mjs:142:18) and more\n\
                        npm error Lifecycle script `build` failed with error:\n";
        assert_eq!(
            lines(rolldown),
            ["[MISSING_EXPORT] \"formatDate\" is not exported by \"src/dates.ts\"."]
        );
        assert_eq!(lines("Killed\n"), ["The build ended with exit code 1"]);
        assert_eq!(read(Some(0), next), Check::Report(Vec::new()));
    }

    #[test]
    fn ignores_positions() {
        let first = failure("src/a.ts:3:7 - error TS2322: No.");
        assert!(first.same(&failure("src/a.ts:30:1 - error TS2322: No.")));
    }
}
