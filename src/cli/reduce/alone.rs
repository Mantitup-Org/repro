//! The smallest test for the original project.
//!
//! Repro often moves the code a test calls into the test. That is best for a
//! folder to share, but such a test keeps failing after a fix in the project.
//! Here the same test is reduced again while all other files stay as they are.

use std::collections::BTreeSet;
use std::io;
use std::time::Duration;

use repro::oracle::{Failure, Kind, Oracle};
use repro::project::{Files, Project, Workspace, count_lines};
use repro::shrink::{Trials, shrink};

use super::super::ui::{Progress, Ui};

/// It runs after the search, and only the test gets smaller.
const TIME_LIMIT: Duration = Duration::from_secs(60);

/// The name and the text of the test, if `reduced` holds code that was moved
/// into it.
pub fn smallest_alone(
    oracle: &Oracle,
    project: &Project,
    reduced: &Files,
    (target, known): (&Failure, &[Failure]),
    jobs: usize,
    ui: &Ui,
) -> io::Result<Option<(String, String)>> {
    let (Some(_), Kind::Test { .. }, Some(name)) = (&oracle.python, &oracle.kind, &target.file)
    else {
        return Ok(None);
    };
    let mut fixed = project.fixed.clone();
    fixed.extend(project.sources.clone());
    let (Some(before), Some(after)) = (fixed.remove(name), reduced.get(name)) else {
        return Ok(None);
    };
    if !has_moved_code(&before, after) {
        return Ok(None);
    }
    let test = Files::from([(name.clone(), before)]);
    let mut workspaces = Vec::new();
    for _ in 0..jobs {
        let mut workspace = Workspace::new(&fixed)?;
        workspace.link_packages(&oracle.compiler, &project.package_dirs)?;
        workspace.set_sources(&test)?;
        workspaces.push(workspace);
    }
    let focus = oracle.focus(target, &test);
    let mut trials = Trials::new(oracle, workspaces, (target, known), focus, TIME_LIMIT);
    trials.start_servers(&test)?;
    let mut progress = Progress::new(ui, test.len(), count_lines(&test));
    let mut trials = trials.on_trial(move |count, files, accepted| {
        let size = (files.len(), count_lines(files));
        progress.update(count, accepted.then_some(size));
    });
    let smallest = shrink(&mut trials, test)?;
    let text = String::from_utf8_lossy(&smallest[name]).into_owned();
    Ok(Some((name.clone(), text)))
}

/// Whether the reduced test defines a name that the original did not.
fn has_moved_code(before: &[u8], after: &[u8]) -> bool {
    let before = String::from_utf8_lossy(before);
    let after = String::from_utf8_lossy(after);
    let known: BTreeSet<_> = before.lines().filter_map(defined).collect();
    after
        .lines()
        .filter_map(defined)
        .any(|name| !known.contains(name))
}

/// The name that a line at the top of a Python file defines.
fn defined(line: &str) -> Option<&str> {
    let rest = ["def ", "async def ", "class "]
        .iter()
        .find_map(|word| line.strip_prefix(word));
    let end = |c: char| !c.is_alphanumeric() && c != '_';
    let name = |text: &'_ str| text.find(end).unwrap_or(text.len());
    if let Some(rest) = rest {
        return Some(&rest[..name(rest)]);
    }
    let at = name(line);
    let after = line[at..].trim_start();
    let assigns = after.starts_with(':') || after.starts_with('=') && !after.starts_with("==");
    // `try:` and `else:` define nothing.
    (at > 0 && assigns && !after.trim_end().ends_with(':')).then_some(&line[..at])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_code_that_was_moved_into_a_test() {
        let before = b"from shop import total\nLIMIT = 3\ndef test_a():\n    assert total() == 1\n";
        let moved = |after: &str| has_moved_code(before, after.as_bytes());
        assert!(!moved("from shop import total\ndef test_a():\n    x = 1\n"));
        assert!(!moved(
            "LIMIT = 3\ntry:\n    import a\nexcept ImportError:\n    pass\n"
        ));
        assert!(moved(
            "def total():\n    return 2\ndef test_a():\n    pass\n"
        ));
        assert!(moved("RATE: int = 2\ndef test_a():\n    pass\n"));
        assert!(moved("class Cart:\n    pass\n"));
        assert!(!moved("LIMIT == 3\n"));
    }
}
