//! The instructions that travel with a reproduction.

use std::fmt;

use crate::oracle::Failure;

pub struct Versions {
    /// For example `TypeScript 5.9.3` or `Vitest 3.2.4`.
    pub tool: Option<String>,
    /// For example `Node.js 24.0.0` or `Python 3.12.4`.
    pub runtime: String,
}

pub struct Readme<'a> {
    /// For example `TS2322` or `a failing test`.
    pub title: &'a str,
    pub target: &'a Failure,
    /// Failures from the original project that could not be removed.
    pub other_failures: usize,
    /// Install the dependencies, then show the failure.
    pub commands: &'a [String],
    /// What else people need to know about the failure or the folder.
    pub notes: &'a [String],
    pub removed_dependencies: &'a [String],
    /// The files they were removed from, such as `package.json`.
    pub manifests: &'a str,
    pub versions: &'a Versions,
    /// How the clean replay went, as one or more sentences.
    pub status: &'a str,
    /// The name and the text of the smallest test that works in the original
    /// project, if the one in this folder holds code of the project.
    pub alone: Option<(&'a str, &'a str)>,
}

impl fmt::Display for Readme<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "# Reproduction of {title}

Run these commands in this folder.

```sh
{commands}
```

Expected failure:

```text
{target}
```
",
            title = self.title,
            commands = self.commands.join("\n"),
            target = self.target,
        )?;
        for note in self.notes {
            writeln!(f, "{note}\n")?;
        }
        if self.other_failures > 0 {
            writeln!(
                f,
                "The original project also reported {} other failure(s) that are still here.\n",
                self.other_failures
            )?;
        }
        if !self.removed_dependencies.is_empty() {
            writeln!(
                f,
                "These dependencies were removed from {} because the failure \
                 does not need them: {}.\n",
                self.manifests,
                self.removed_dependencies.join(", ")
            )?;
        }
        let found_with = match &self.versions.tool {
            Some(tool) => format!("{tool} and {}", self.versions.runtime),
            None => self.versions.runtime.clone(),
        };
        writeln!(
            f,
            "Found with {found_with}.\n\n**Status** · {}",
            self.status
        )?;
        if let Some((name, text)) = self.alone {
            writeln!(
                f,
                "\n## For the original project\n\n\
                 The test in this folder holds a copy of the project's code, so it can't notice a \
                 fix there. This is the original test without the others in its file. It fails in \
                 the same way in the project itself, as `{name}`:\n\n\
                 ````python\n{}\n````",
                text.trim_end()
            )?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::typescript::{Diagnostic, failure};

    #[test]
    fn lists_the_commands_and_the_expected_failure() {
        let target = failure(&Diagnostic::parse("a.ts(1,2): error TS2322: No.").unwrap());
        let versions = Versions {
            tool: Some("TypeScript 5.9.3".into()),
            runtime: "Node.js 24.0.0".into(),
        };
        let commands = [
            "npm ci --ignore-scripts".to_owned(),
            "npx tsc -p tsconfig.json".to_owned(),
        ];
        let mut readme = Readme {
            title: "TS2322",
            target: &target,
            other_failures: 0,
            commands: &commands,
            notes: &["It prints the line above.".to_owned()],
            removed_dependencies: &[],
            manifests: "`package.json`",
            versions: &versions,
            status: "Verified.",
            alone: None,
        };
        let text = readme.to_string();
        assert!(text.starts_with("# Reproduction of TS2322\n"));
        assert!(text.contains("npm ci --ignore-scripts\nnpx tsc -p tsconfig.json\n"));
        assert!(text.contains("a.ts(1,2): error TS2322: No.\n"));
        assert!(text.contains("TypeScript 5.9.3 and Node.js 24.0.0"));
        assert!(text.contains("```\n\nIt prints the line above.\n\nFound with"));
        assert!(!text.contains("other failure"));
        assert!(!text.contains("removed"));

        let removed = ["left-pad".to_owned()];
        readme.removed_dependencies = &removed;
        readme.other_failures = 1;
        readme.alone = Some(("tests/test_a.py", "assert False\n"));
        let text = readme.to_string();
        assert!(text.contains("1 other failure(s)"));
        assert!(text.ends_with("`tests/test_a.py`:\n\n````python\nassert False\n````\n"));
        assert!(text.contains("does not need them: left-pad."));
    }
}
