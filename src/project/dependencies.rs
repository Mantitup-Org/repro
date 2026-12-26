//! The dependencies a project declares, and the installed packages they use.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;
use std::path::Path;

use super::Files;
use crate::json::Value;
use crate::python::{INSTALLERS, Python, manifest};
use crate::typescript::Compiler;

/// The parts of `package.json` that name dependencies.
pub const SECTIONS: &[&str] = &[
    "dependencies",
    "devDependencies",
    "optionalDependencies",
    "peerDependencies",
];

/// A dependency named in `package.json` or a Python manifest.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Dependency {
    pub file: String,
    pub section: String,
    pub name: String,
}

/// Every dependency the manifest declares, in order.
pub fn declared(manifest: &[u8]) -> Result<Vec<Dependency>, String> {
    let value = parse(manifest)?;
    Ok(SECTIONS
        .iter()
        .flat_map(|section| {
            let members = value.get(section).map(Value::members).unwrap_or_default();
            members.iter().map(|(name, _)| Dependency {
                file: "package.json".to_owned(),
                section: (*section).to_owned(),
                name: name.clone(),
            })
        })
        .collect())
}

/// The manifest without `removed`, with its original indentation.
pub fn without(manifest: &[u8], removed: &[Dependency]) -> Result<Vec<u8>, String> {
    let mut value = parse(manifest)?;
    for section in SECTIONS {
        if let Some(Value::Object(members)) = value.get_mut(section) {
            members.retain(|(name, _)| {
                !removed
                    .iter()
                    .any(|d| d.section == *section && d.name == *name)
            });
        }
    }
    Ok(write_like(&value, manifest))
}

/// The files that name a project's dependencies, and how to edit them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Manifests {
    /// `package.json`
    #[default]
    Npm,
    /// These requirements files and `pyproject.toml`.
    Python(Vec<String>),
}

impl Manifests {
    /// The names of the files.
    pub fn names(&self) -> Vec<&str> {
        match self {
            Self::Npm => vec!["package.json"],
            Self::Python(names) => names.iter().map(String::as_str).collect(),
        }
    }

    /// Every dependency the manifests among `files` declare.
    pub fn declared(&self, files: &Files) -> Result<Vec<Dependency>, String> {
        let mut found = Vec::new();
        for name in self.names() {
            let Some(text) = files.get(name) else {
                continue;
            };
            match self {
                Self::Npm => found.extend(declared(text)?),
                Self::Python(_) => {
                    let entries = manifest::entries(name, &String::from_utf8_lossy(text));
                    found.extend(entries.into_iter().map(|entry| Dependency {
                        file: name.to_owned(),
                        section: entry.section,
                        name: entry.name,
                    }));
                }
            }
        }
        Ok(found)
    }

    /// The manifests among `files` without `removed`.
    pub fn without(&self, files: &Files, removed: &[Dependency]) -> Result<Files, String> {
        let mut smaller = Files::new();
        for name in self.names() {
            let Some(text) = files.get(name) else {
                continue;
            };
            let text = match self {
                Self::Npm => without(text, removed)?,
                Self::Python(_) => {
                    manifest::without(name, &String::from_utf8_lossy(text), |entry| {
                        removed.iter().any(|d| {
                            d.file == name && d.section == entry.section && d.name == entry.name
                        })
                    })
                    .into_bytes()
                }
            };
            smaller.insert(name.to_owned(), text.into());
        }
        Ok(smaller)
    }
}

/// Installed packages, each with the installed packages it uses.
#[derive(Debug, Default)]
pub struct PackageGraph {
    uses: BTreeMap<String, Vec<String>>,
    pub manifests: Manifests,
    /// Packages that are needed even if no manifest names them.
    always: Vec<String>,
}

impl PackageGraph {
    /// Read the packages in a `node_modules` folder.
    pub fn read(compiler: &Compiler, modules: &Path) -> io::Result<Self> {
        Ok(Self::from_listing(&compiler.list_packages(modules)?))
    }

    /// The packages `python` has installed. `tools` run the check.
    pub fn python(python: &Python, manifests: Vec<String>, tools: &[&str]) -> Self {
        let packages = python.packages.iter();
        Self {
            uses: packages
                .map(|(name, package)| (name.clone(), package.uses.clone()))
                .collect(),
            manifests: Manifests::Python(manifests),
            always: INSTALLERS
                .iter()
                .chain(tools)
                .map(|name| (*name).to_owned())
                .collect(),
        }
    }

    /// Lines of tab-separated names: a package, then the packages it uses.
    pub(crate) fn from_listing(listing: &str) -> Self {
        let uses = listing
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| {
                let mut names = line.split('\t').map(str::to_owned);
                let name = names.next().unwrap_or_default();
                (name, names.collect())
            })
            .collect();
        Self {
            uses,
            ..Self::default()
        }
    }

    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.uses.keys()
    }

    /// The installed packages that the dependencies in `manifests` need, all
    /// the way down. `None` if a manifest cannot be read.
    pub fn needed(&self, manifests: &Files) -> Option<BTreeSet<String>> {
        let mut needed = BTreeSet::new();
        let declared = self.manifests.declared(manifests).ok()?;
        let mut queue: VecDeque<String> = declared
            .into_iter()
            .map(|d| d.name)
            .chain(self.always.iter().cloned())
            .collect();
        while let Some(name) = queue.pop_front() {
            if let Some(uses) = self.uses.get(&name)
                && needed.insert(name)
            {
                queue.extend(uses.iter().cloned());
            }
        }
        Some(needed)
    }
}

/// An npm lockfile with only what `manifest` needs. `None` for lockfiles
/// written before npm 7, which have no list of installed folders.
pub fn prune_lock(lock: &[u8], manifest: &[u8]) -> Option<Vec<u8>> {
    let mut value = parse(lock).ok()?;
    let manifest_value = parse(manifest).ok()?;
    let Some(Value::Object(installed)) = value.get("packages").cloned() else {
        return None;
    };
    let entry = |location: &str| {
        installed
            .iter()
            .find(|(l, _)| l == location)
            .map(|(_, v)| v)
    };

    // The project's own entry repeats its manifest's dependencies.
    let mut root = entry("")?.clone();
    if let Value::Object(members) = &mut root {
        members.retain(|(key, _)| {
            !SECTIONS.contains(&key.as_str()) || manifest_value.get(key).is_some()
        });
        for section in SECTIONS {
            let Some(list) = manifest_value.get(section) else {
                continue;
            };
            match members.iter_mut().find(|(key, _)| key == section) {
                Some((_, value)) => *value = list.clone(),
                None => members.push(((*section).to_owned(), list.clone())),
            }
        }
    }

    // Follow every dependency the way Node finds it: in node_modules beside
    // the package, then in each folder above.
    let mut kept: BTreeSet<String> = BTreeSet::new();
    let mut queue: VecDeque<(String, String)> = VecDeque::new();
    let names = |value: &Value, sections: &[&str]| -> Vec<String> {
        sections
            .iter()
            .flat_map(|s| value.get(s).map(Value::members).unwrap_or_default())
            .map(|(name, _)| name.clone())
            .collect()
    };
    queue.extend(
        names(&root, SECTIONS)
            .into_iter()
            .map(|n| (String::new(), n)),
    );
    while let Some((from, name)) = queue.pop_front() {
        let Some(location) = resolve(&from, &name, |l| entry(l).is_some()) else {
            continue;
        };
        if !kept.insert(location.clone()) {
            continue;
        }
        let found = entry(&location).expect("resolved");
        // A workspace package is a link to a folder in the project.
        let location = match found.get("resolved").and_then(Value::as_str) {
            Some(target) if found.get("link").is_some() && entry(target).is_some() => {
                kept.insert(target.to_owned());
                target.to_owned()
            }
            _ => location,
        };
        let sections = ["dependencies", "optionalDependencies", "peerDependencies"];
        for dependency in names(entry(&location).expect("kept"), &sections) {
            queue.push_back((location.clone(), dependency));
        }
    }

    let pruned: Vec<(String, Value)> = installed
        .iter()
        .filter(|(location, _)| location.is_empty() || kept.contains(location))
        .map(|(location, entry)| match location.is_empty() {
            true => (location.clone(), root.clone()),
            false => (location.clone(), entry.clone()),
        })
        .collect();
    if let Some(packages) = value.get_mut("packages") {
        *packages = Value::Object(pruned);
    }
    // Lockfile version 2 also keeps the older tree for npm 6.
    if let Some(Value::Object(legacy)) = value.get_mut("dependencies") {
        legacy.retain(|(name, _)| kept.contains(&format!("node_modules/{name}")));
    }
    Some(write_like(&value, lock))
}

/// Where Node finds `name` when it is required from the package at `from`.
fn resolve(from: &str, name: &str, exists: impl Fn(&str) -> bool) -> Option<String> {
    let mut at = from.to_owned();
    loop {
        let candidate = match at.is_empty() {
            true => format!("node_modules/{name}"),
            false => format!("{at}/node_modules/{name}"),
        };
        if exists(&candidate) {
            return Some(candidate);
        }
        if at.is_empty() {
            return None;
        }
        // `node_modules/a/node_modules/b` is inside `node_modules/a`.
        at = match at.rfind("/node_modules/") {
            Some(end) => at[..end].to_owned(),
            None => String::new(),
        };
    }
}

fn parse(text: &[u8]) -> Result<Value, String> {
    Value::parse(&String::from_utf8_lossy(text))
}

/// `value` written with the indentation and line endings of `original`.
fn write_like(value: &Value, original: &[u8]) -> Vec<u8> {
    let text = String::from_utf8_lossy(original);
    let indent: String = text
        .lines()
        .nth(1)
        .map(|line| {
            line.chars()
                .take_while(|c| *c == ' ' || *c == '\t')
                .collect()
        })
        .filter(|indent: &String| !indent.is_empty())
        .unwrap_or_else(|| "  ".to_owned());
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut written = value.write(&indent).replace('\n', newline);
    if text.ends_with('\n') {
        written.push_str(newline);
    }
    written.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "{\n    \"name\": \"app\",\n    \"dependencies\": {\n        \"left\": \"^1.0.0\",\n        \"right\": \"^2.0.0\"\n    },\n    \"devDependencies\": {\n        \"typescript\": \"5.9.3\"\n    }\n}\n";

    fn dependency(section: &str, name: &str) -> Dependency {
        Dependency {
            file: "package.json".into(),
            section: section.into(),
            name: name.into(),
        }
    }

    #[test]
    fn removes_dependencies_and_keeps_the_layout() {
        let all = declared(MANIFEST.as_bytes()).unwrap();
        assert_eq!(all.len(), 3);
        let fewer = without(MANIFEST.as_bytes(), &[dependency("dependencies", "right")]).unwrap();
        let expected = MANIFEST.replace(",\n        \"right\": \"^2.0.0\"", "");
        assert_eq!(String::from_utf8(fewer).unwrap(), expected);
    }

    #[test]
    fn finds_what_packages_need_all_the_way_down() {
        let packages = PackageGraph {
            uses: [
                ("left", vec!["shared"]),
                ("right", vec![]),
                ("shared", vec!["left"]),
                ("typescript", vec![]),
                ("extra", vec![]),
            ]
            .into_iter()
            .map(|(name, uses)| {
                (
                    name.to_owned(),
                    uses.into_iter().map(String::from).collect(),
                )
            })
            .collect(),
            ..PackageGraph::default()
        };
        let files = Files::from([("package.json".to_owned(), MANIFEST.as_bytes().into())]);
        let removed = [dependency("dependencies", "right")];
        let manifests = packages.manifests.without(&files, &removed).unwrap();
        let needed = packages.needed(&manifests).unwrap();
        assert_eq!(
            needed.into_iter().collect::<Vec<_>>(),
            ["left", "shared", "typescript"]
        );
    }

    #[test]
    fn prunes_an_npm_lockfile_to_what_the_manifest_needs() {
        let lock = r#"{
  "name": "app",
  "lockfileVersion": 3,
  "requires": true,
  "packages": {
    "": {
      "name": "app",
      "dependencies": {
        "left": "^1.0.0",
        "right": "^2.0.0"
      }
    },
    "node_modules/left": {
      "version": "1.0.0",
      "dependencies": {
        "shared": "^1.0.0"
      }
    },
    "node_modules/left/node_modules/shared": {
      "version": "1.5.0"
    },
    "node_modules/right": {
      "version": "2.0.0",
      "dependencies": {
        "shared": "^2.0.0"
      }
    },
    "node_modules/shared": {
      "version": "2.0.0"
    }
  }
}
"#;
        let manifest =
            "{\n  \"name\": \"app\",\n  \"dependencies\": {\n    \"left\": \"^1.0.0\"\n  }\n}\n";
        let pruned =
            String::from_utf8(prune_lock(lock.as_bytes(), manifest.as_bytes()).unwrap()).unwrap();
        let value = Value::parse(&pruned).unwrap();
        let locations: Vec<&str> = value
            .get("packages")
            .unwrap()
            .members()
            .iter()
            .map(|(l, _)| l.as_str())
            .collect();
        assert_eq!(
            locations,
            [
                "",
                "node_modules/left",
                "node_modules/left/node_modules/shared"
            ]
        );
        let root = &value.get("packages").unwrap().members()[0].1;
        assert_eq!(root.get("dependencies").unwrap().members().len(), 1);
        assert!(pruned.ends_with("}\n"));
        assert!(
            prune_lock(
                b"{\"lockfileVersion\": 1, \"dependencies\": {}}",
                manifest.as_bytes()
            )
            .is_none()
        );
    }
}
