//! Find the checks a project already has: the TypeScript compiler, mypy, test
//! runners and a build script.

use std::fs;
use std::path::Path;

use super::{Kind, TestRunner};
use crate::json::Value;
use crate::project::{Files, PackageManager};
use crate::python::Python;

/// One check to run on a project.
#[derive(Clone)]
pub struct Plan {
    /// For example "TypeScript · tsconfig.app.json" or "npm run build".
    pub name: String,
    pub kind: Kind,
    /// The TypeScript configuration, for TypeScript checks.
    pub config: String,
}

/// Every check found in `root`, plus the commands in `runs`. `config`
/// replaces the TypeScript configurations Repro would find itself. `python`
/// is set for Python projects.
pub fn detect(
    root: &Path,
    files: &Files,
    python: Option<&Python>,
    config: Option<&str>,
    runs: &[String],
) -> Vec<Plan> {
    let mut plans = Vec::new();
    if root.join("node_modules/typescript/bin/tsc").is_file() {
        let configs = match config {
            Some(config) => vec![config.to_owned()],
            None => typescript_configs(root),
        };
        plans.extend(configs.into_iter().map(|config| Plan {
            name: format!("TypeScript · {config}"),
            kind: Kind::TypeScript,
            config,
        }));
    }
    if let Ok(runner) = TestRunner::find(root) {
        plans.push(Plan {
            name: format!("{} {}", runner.runner.display(), runner.version),
            kind: Kind::Test { runner, only: None },
            config: String::new(),
        });
    }
    if let Some(python) = python {
        plans.extend(python_plans(files, python));
    }
    if has_script(root, "build") {
        let manager = PackageManager::find(root).unwrap_or(PackageManager::Npm);
        let line = manager.run_script("build");
        plans.push(Plan {
            name: line.clone(),
            kind: Kind::Build(line),
            config: String::new(),
        });
    }
    plans.extend(runs.iter().map(|line| Plan {
        name: line.clone(),
        kind: Kind::Run(line.clone()),
        config: String::new(),
    }));
    plans
}

/// mypy, if the project configures it, and pytest or unittest.
fn python_plans(files: &Files, python: &Python) -> Vec<Plan> {
    let mut plans = Vec::new();
    let text = |name: &str| {
        let text = files.get(name).map(|text| String::from_utf8_lossy(text));
        text.unwrap_or_default().into_owned()
    };
    let settings = [
        ("mypy.ini", "[mypy]"),
        (".mypy.ini", "[mypy]"),
        ("setup.cfg", "[mypy]"),
        ("pyproject.toml", "[tool.mypy]"),
    ]
    .into_iter()
    .find_map(|(name, table)| {
        text(name)
            .split_once(table)
            .map(|(_, rest)| rest.to_owned())
    });
    if let Some(settings) = settings
        && python.packages.contains_key("mypy")
    {
        // The settings can name what to check. Otherwise it is everything.
        let table = settings.split("\n[").next().unwrap_or_default();
        let named = table.lines().any(|line| {
            let key = line.split('=').next().unwrap_or_default().trim();
            line.contains('=') && ["files", "packages", "modules"].contains(&key)
        });
        let line = match named {
            true => "python -m mypy",
            false => "python -m mypy .",
        };
        plans.push(Plan {
            name: "mypy".to_owned(),
            kind: Kind::Build(line.to_owned()),
            config: String::new(),
        });
    }
    if let Some(runner) = TestRunner::find_python(python, files) {
        plans.push(Plan {
            name: match runner.runner {
                super::Runner::Pytest => format!("pytest {}", runner.version),
                _ => "unittest".to_owned(),
            },
            kind: Kind::Test { runner, only: None },
            config: String::new(),
        });
    }
    plans
}

/// `tsconfig.json` and the configurations it references, as Vite projects
/// use them.
fn typescript_configs(root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(root.join("tsconfig.json")) else {
        return Vec::new();
    };
    let mut configs = vec!["tsconfig.json".to_owned()];
    for path in referenced(&text) {
        let path = path.replace('\\', "/");
        let path = path.trim_start_matches("./");
        let file = match root.join(path).is_dir() {
            true => format!("{}/tsconfig.json", path.trim_end_matches('/')),
            false => path.to_owned(),
        };
        if root.join(&file).is_file() && !configs.contains(&file) {
            configs.push(file);
        }
    }
    configs
}

/// The `path` values after `"references"`. Configurations may contain
/// comments, so this reads the text instead of parsing it.
fn referenced(text: &str) -> Vec<String> {
    let Some(start) = text.find("\"references\"") else {
        return Vec::new();
    };
    let mut found = Vec::new();
    let mut rest = &text[start..];
    while let Some(at) = rest.find("\"path\"") {
        rest = &rest[at + 6..];
        let after = rest.trim_start().strip_prefix(':').map(str::trim_start);
        if let Some(value) = after.and_then(|a| a.strip_prefix('"'))
            && let Some(end) = value.find('"')
        {
            found.push(value[..end].to_owned());
        }
    }
    found
}

fn has_script(root: &Path, name: &str) -> bool {
    let Ok(text) = fs::read_to_string(root.join("package.json")) else {
        return false;
    };
    Value::parse(&text)
        .ok()
        .and_then(|manifest| {
            manifest
                .get("scripts")?
                .get(name)?
                .as_str()
                .map(str::to_owned)
        })
        .is_some_and(|script| !script.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_references_despite_comments() {
        let text = r#"{
  // Vite splits the project.
  "files": [],
  "references": [{ "path": "./tsconfig.app.json" }, { "path" : "./tsconfig.node.json" }]
}"#;
        assert_eq!(
            referenced(text),
            ["./tsconfig.app.json", "./tsconfig.node.json"]
        );
        assert!(referenced(r#"{"compilerOptions": {"paths": {}}}"#).is_empty());
    }
}
