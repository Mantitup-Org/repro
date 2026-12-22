//! Find the checks a project already has: the TypeScript compiler, a test
//! runner and a build script.

use std::fs;
use std::path::Path;

use super::{Kind, TestRunner};
use crate::json::Value;
use crate::project::PackageManager;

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
/// replaces the TypeScript configurations Repro would find itself.
pub fn detect(root: &Path, config: Option<&str>, runs: &[String]) -> Vec<Plan> {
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
