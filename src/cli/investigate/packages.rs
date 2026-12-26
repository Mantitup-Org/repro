//! Test one direct npm version rollback at a time against today's source.
use std::collections::BTreeSet;
use std::fs;
use std::io;
use std::path::{Component, Path};

use repro::json::Value;
use repro::project::{Files, Project, Workspace, declared};

use super::{ReduceOptions, Ui, fails, npm, observe, reduce};

fn json(bytes: &[u8]) -> io::Result<Value> {
    Value::parse(std::str::from_utf8(bytes).map_err(io::Error::other)?).map_err(io::Error::other)
}

fn packages(bytes: &[u8]) -> io::Result<Value> {
    json(bytes)?
        .get("packages")
        .filter(|v| v.get("").is_some())
        .cloned()
        .ok_or_else(|| {
            io::Error::other("Use an npm package-lock.json with a packages map (v2 or v3).")
        })
}

fn version(entry: &Value) -> Option<&str> {
    entry.get("version")?.as_str()
}

fn valid_package(name: &str) -> bool {
    let mut parts = name.split('/');
    let valid = |s: &str| {
        !s.is_empty()
            && !s.starts_with(['.', '-'])
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    };
    let first = parts.next().unwrap_or_default();
    let ok = if let Some(scope) = first.strip_prefix('@') {
        valid(scope) && parts.next().is_some_and(valid)
    } else {
        valid(first)
    };
    ok && parts.next().is_none()
}

fn spec(entry: &Value, old: &str) -> io::Result<String> {
    let source = entry
        .get("resolved")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if let Some(file) = source.strip_prefix("file:") {
        if file.ends_with(".tgz")
            && Path::new(file)
                .components()
                .all(|c| matches!(c, Component::Normal(_)))
        {
            return Ok(source.to_owned());
        }
        return Err(io::Error::other(
            "Only project-local tarballs are supported for file dependencies.",
        ));
    }
    if (!source.is_empty() && !source.starts_with("https://registry.npmjs.org/"))
        || !old.starts_with(|c: char| c.is_ascii_digit())
        || !old
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
    {
        return Err(io::Error::other("Unsupported registry or version."));
    }
    Ok(old.to_owned())
}

fn rollback(
    files: &Files,
    name: &str,
    entry: &Value,
    old: &str,
    check: &ReduceOptions,
) -> io::Result<Workspace> {
    let mut manifest = json(&files["package.json"])?;
    let pin = spec(entry, old)?;
    for section in ["dependencies", "devDependencies", "optionalDependencies"] {
        if let Some(slot) = manifest.get_mut(section).and_then(|v| v.get_mut(name)) {
            *slot = Value::String(pin.clone());
        }
    }
    let work = Workspace::new(files)?;
    fs::write(work.path().join("package.json"), manifest.write("  "))?;
    npm(&work, "install", check)?;
    let installed = json(&fs::read(
        work.path()
            .join("node_modules")
            .join(name)
            .join("package.json"),
    )?)?;
    if version(&installed) != Some(old) {
        return Err(io::Error::other(
            "npm did not install the requested version.",
        ));
    }
    Ok(work)
}

pub(super) fn search(
    root: &Path,
    previous: &Path,
    check: &ReduceOptions,
    ui: &Ui,
) -> io::Result<()> {
    let lock = if previous.is_file() {
        fs::read(previous)?
    } else {
        super::history::lockfile(root, &previous.to_string_lossy()).map_err(|err| {
            io::Error::other(format!(
                "Choose a previous lockfile or Git commit with --from: {err}"
            ))
        })?
    };
    let prior = packages(&lock)?;
    let project = Project::scan(root)?;
    let mut files = project.fixed;
    files.extend(project.sources);
    if files.contains_key("npm-shrinkwrap.json") {
        return Err(io::Error::other(
            "Use package-lock.json without npm-shrinkwrap.json.",
        ));
    }
    let manifest = files.get("package.json").ok_or_else(|| {
        io::Error::other("Missing package.json. This command works with npm projects.")
    })?;
    let current = packages(
        files
            .get("package-lock.json")
            .ok_or_else(|| io::Error::other("Missing package-lock.json"))?,
    )?;
    let names: BTreeSet<_> = declared(manifest)
        .map_err(io::Error::other)?
        .into_iter()
        .filter(|d| d.section != "peerDependencies")
        .map(|d| d.name)
        .collect();
    let mut changes = Vec::new();
    for name in names {
        let key = format!("node_modules/{name}");
        if !valid_package(&name) {
            return Err(io::Error::other("Invalid npm package name."));
        }
        if let (Some(entry), Some(new)) = (prior.get(&key), current.get(&key).and_then(version))
            && let Some(old) = version(entry)
            && old != new
        {
            changes.push((name, entry, old, new));
        }
    }
    if changes.is_empty() {
        return Err(io::Error::other(
            "No version changes among shared direct npm dependencies.",
        ));
    }
    ui.banner(
        "dependencies",
        format!("/   {} version changes", changes.len()),
    );
    let baseline = Workspace::new(&files)?;
    npm(&baseline, "ci", check)?;
    let report = observe((&baseline, root), check, None)?;
    let target = reduce::choose(&report, check)?;
    ui.info(format!("Tracking {target}"));
    let mut incomplete = 0;
    let mut passed = 0;
    for (name, entry, old, new) in changes {
        let label = format!("{name} {new} -> {old}");
        let result = rollback(&files, &name, entry, old, check)
            .and_then(|work| observe((&work, root), check, Some(target)))
            .and_then(|report| fails(&report, target));
        match result {
            Ok(false) => {
                ui.ok(format!("{label} passes twice"));
                repro::say!("{name}@{old}");
                passed += 1;
            }
            Ok(true) => ui.info(format!("{label} still fails")),
            Err(err) => {
                incomplete += 1;
                ui.warn(format!("{label} inconclusive: {err}"));
            }
        }
    }
    ui.info(format!(
        "{passed} passing rollback(s). npm may also change transitive versions."
    ));
    if incomplete != 0 {
        return Err(io::Error::other(format!(
            "{incomplete} inconclusive rollback(s). Use --install for missing npm cache entries."
        )));
    }
    Ok(())
}
