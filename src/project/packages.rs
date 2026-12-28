//! Packages whose code is not in `node_modules`: the ones of a workspace, which
//! are links to their folders, and the ones installed above the project.

use std::io;
use std::path::{Path, PathBuf};

use super::files::canonical;
use super::{Project, in_packages, scan};
use crate::json::Value;

/// Folders a package can be built into. A scan leaves them out.
const BUILT: &[&str] = &["dist", "build", "out"];

/// What tools print before the name of a package they cannot find.
const NOT_FOUND: &[(&str, char)] = &[
    ("Cannot find module '", '\''),
    ("Cannot find package '", '\''),
    ("Can't resolve '", '\''),
    ("Failed to resolve import \"", '"'),
    ("Could not resolve \"", '"'),
];

/// A package the project uses from outside its folder.
#[derive(Debug, PartialEq, Eq)]
pub struct Outside {
    pub name: String,
    /// The nearest folder that holds both.
    pub folder: PathBuf,
}

/// The package a failure says is missing, if the original project does find
/// it. A copy holds only the project folder, so there it is another failure.
pub fn outside_package(root: &Path, package_dirs: &[String], failure: &str) -> Option<Outside> {
    NOT_FOUND
        .iter()
        .flat_map(|(before, end)| {
            let parts = failure.split(before).skip(1);
            parts.filter_map(|rest| package_name(rest.split(*end).next()?))
        })
        .find_map(|name| {
            let linked = package_dirs
                .iter()
                .filter_map(|dir| canonical(&root.join(dir).join("node_modules").join(&name)).ok())
                .find(|place| !place.starts_with(root));
            let place = linked.or_else(|| installed_above(root, &name))?;
            let folder = root.ancestors().find(|dir| place.starts_with(dir))?;
            Some(Outside {
                name,
                folder: folder.to_owned(),
            })
        })
}

/// Where Node finds the package `name` in a folder above `root`.
pub fn installed_above(root: &Path, name: &str) -> Option<PathBuf> {
    root.ancestors()
        .skip(1)
        .map(|dir| dir.join("node_modules").join(name))
        .find(|place| place.is_dir())
}

/// `@scope/name` of `@scope/name/file`. `None` for a path.
fn package_name(import: &str) -> Option<String> {
    let parts = if import.starts_with('@') { 2 } else { 1 };
    let name: Vec<&str> = import.split('/').take(parts).collect();
    let is_name = name.len() == parts
        && !import.starts_with(['.', '/', '#'])
        && !import.contains(['\\', ':'])
        && name.iter().all(|part| !part.is_empty());
    is_name.then(|| name.join("/"))
}

/// The build output of workspace packages that run from it. Nothing else in a
/// copy could stand in for it.
pub fn built_files(root: &Path, project: &Project) -> io::Result<Project> {
    let mut folders: Vec<String> = Vec::new();
    for (file, text) in &project.fixed {
        let Some(dir) = file.strip_suffix("/package.json") else {
            continue;
        };
        let Ok(manifest) = Value::parse(&String::from_utf8_lossy(text)) else {
            continue;
        };
        let Some(name) = manifest.get("name").and_then(Value::as_str) else {
            continue;
        };
        let home = root.join(dir);
        let is_linked = project.package_dirs.iter().any(|dir| {
            canonical(&root.join(dir).join("node_modules").join(name)).is_ok_and(|to| to == home)
        });
        if !is_linked {
            continue;
        }
        for entry in entries(&manifest) {
            if let Some(built) = built_folder(entry) {
                let folder = format!("{dir}/{built}");
                if !folders.contains(&folder) && root.join(&folder).is_dir() {
                    folders.push(folder);
                }
            }
        }
    }
    let mut built = Project::default();
    for folder in folders {
        if !in_packages(&folder) {
            scan::visit(root, &root.join(folder), &["node_modules"], &mut built)?;
        }
    }
    Ok(built)
}

/// Every file a manifest offers to other packages.
fn entries(manifest: &Value) -> Vec<&str> {
    fn collect<'a>(value: &'a Value, found: &mut Vec<&'a str>) {
        if let Some(text) = value.as_str() {
            found.push(text);
        }
        for item in value.items() {
            collect(item, found);
        }
        for (_, item) in value.members() {
            collect(item, found);
        }
    }
    let mut found = Vec::new();
    for key in [
        "main", "module", "browser", "types", "typings", "exports", "bin",
    ] {
        if let Some(value) = manifest.get(key) {
            collect(value, &mut found);
        }
    }
    found
}

/// `lib/dist` of `./lib/dist/index.js`.
fn built_folder(entry: &str) -> Option<String> {
    let parts: Vec<&str> = entry.trim_start_matches("./").split('/').collect();
    let last = parts.iter().position(|part| BUILT.contains(part))?;
    let is_inside = !parts.contains(&"..") && last + 1 < parts.len();
    is_inside.then(|| parts[..=last].join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_package_an_import_names() {
        for (import, name) in [
            ("@qa/shared", Some("@qa/shared")),
            ("@qa/shared/math.js", Some("@qa/shared")),
            ("lodash/get", Some("lodash")),
            ("./math", None),
            ("/work/shop/index.js", None),
            (r"C:\shop\index.js", None),
            ("node:fs", None),
            ("@qa", None),
        ] {
            assert_eq!(package_name(import).as_deref(), name, "{import}");
        }
    }

    #[test]
    fn finds_the_build_folder_of_an_entry() {
        assert_eq!(built_folder("./dist/index.js").as_deref(), Some("dist"));
        assert_eq!(built_folder("lib/build/*.js").as_deref(), Some("lib/build"));
        for other in ["./src/index.js", "dist", "../dist/index.js"] {
            assert_eq!(built_folder(other), None, "{other}");
        }
    }
}
