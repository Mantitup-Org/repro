//! The instructions that travel with a reproduction.

use std::fmt;

use crate::project::PackageManager;
use crate::typescript::Diagnostic;

pub struct Versions {
    pub typescript: String,
    pub node: String,
}

pub struct Readme<'a> {
    pub target: &'a Diagnostic,
    /// Errors from the original project that could not be removed.
    pub other_errors: usize,
    /// The compiler arguments that were used for every check.
    pub check_args: &'a [&'a str],
    pub versions: &'a Versions,
    pub package_manager: Option<PackageManager>,
    /// How the clean replay went, as one or more sentences.
    pub status: &'a str,
}

impl Readme<'_> {
    /// Install the dependencies, then run the compiler.
    pub fn commands(&self) -> [String; 2] {
        let install = match self.package_manager {
            Some(manager) => manager.install_command().to_owned(),
            None => format!(
                "npm install --no-save --ignore-scripts typescript@{}",
                self.versions.typescript
            ),
        };
        // Quote only when needed, so the usual command stays easy to read.
        let arguments: Vec<String> = self
            .check_args
            .iter()
            .map(|arg| match arg.contains(' ') {
                true => format!("\"{arg}\""),
                false => (*arg).to_owned(),
            })
            .collect();
        [install, format!("npx tsc {}", arguments.join(" "))]
    }
}

impl fmt::Display for Readme<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Versions { typescript, node } = self.versions;
        let [install, check] = self.commands();
        writeln!(
            f,
            "# Reproduction of {code}

Run these commands in this folder.

```sh
{install}
{check}
```

Expected error:

```text
{target}
```
",
            code = self.target.code,
            target = self.target,
        )?;
        if self.other_errors > 0 {
            writeln!(
                f,
                "The compiler also reports {} other error(s) that were in the original project.\n",
                self.other_errors
            )?;
        }
        writeln!(
            f,
            "Found with TypeScript {typescript} and Node.js {node}.\n\n**Status** · {}",
            self.status
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gives_a_command_for_each_kind_of_project() {
        let target = Diagnostic::parse("a.ts(1,2): error TS2322: No.").unwrap();
        let versions = Versions {
            typescript: "5.9.3".into(),
            node: "24.0.0".into(),
        };
        let mut readme = Readme {
            target: &target,
            other_errors: 0,
            check_args: &["--noEmit", "-p", "tsconfig.json"],
            versions: &versions,
            package_manager: Some(PackageManager::Pnpm),
            status: "Verified.",
        };
        let text = readme.to_string();
        assert!(text.contains("pnpm install --frozen-lockfile"));
        assert!(text.contains("npx tsc --noEmit -p tsconfig.json\n"));
        assert!(text.contains("a.ts(1,2): error TS2322: No.\n"));
        assert!(!text.contains("other error"));

        readme.package_manager = None;
        readme.check_args = &["-p", "my app/tsconfig.json"];
        let text = readme.to_string();
        assert!(text.contains("typescript@5.9.3"));
        assert!(text.contains("-p \"my app/tsconfig.json\""));
    }
}
