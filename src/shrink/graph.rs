//! Which files import which, inside the project.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::io;

use super::Trials;
use super::code::is_code;
use crate::outline::{Import, Language};
use crate::project::Files;
use crate::python;

pub struct Graph {
    /// For each code file, its imports and the file each one names if the
    /// project has it.
    imports: BTreeMap<String, Vec<(Import, Option<String>)>>,
}

impl Graph {
    pub fn read(trials: &mut Trials, files: &Files) -> io::Result<Self> {
        let mut imports = BTreeMap::new();
        for name in files.keys().filter(|name| is_code(name)) {
            let found = trials.outline(files, name)?.imports;
            let resolved = found
                .into_iter()
                .map(|import| {
                    let file = match Language::of(name) {
                        Some(Language::Python) => python::resolve(name, &import.specifier, files),
                        _ => resolve(name, &import.specifier, files),
                    };
                    (import, file)
                })
                .collect();
            imports.insert(name.clone(), resolved);
        }
        Ok(Self { imports })
    }

    /// The imports of `name` that name a file in the project.
    pub fn local<'g>(&'g self, name: &str) -> impl Iterator<Item = (&'g Import, &'g str)> {
        self.imports
            .get(name)
            .into_iter()
            .flatten()
            .filter_map(|(import, file)| Some((import, file.as_deref()?)))
    }

    /// `starts` and every file they reach through imports, nearest first.
    pub fn reachable(&self, starts: &[String]) -> Vec<String> {
        let mut order = starts.to_vec();
        let mut queue = VecDeque::from(starts.to_vec());
        while let Some(name) = queue.pop_front() {
            for (_, file) in self.local(&name) {
                if !order.iter().any(|seen| seen == file) {
                    order.push(file.to_owned());
                    queue.push_back(file.to_owned());
                }
            }
        }
        order
    }

    /// Every file in `starts`, each after the files it imports that `within`
    /// accepts.
    pub fn dependencies_first<'n>(
        &self,
        starts: impl IntoIterator<Item = &'n str>,
        within: impl Fn(&str) -> bool,
    ) -> Vec<String> {
        let (mut started, mut order) = (BTreeSet::new(), Vec::new());
        for name in starts {
            self.visit(name, &within, &mut started, &mut order);
        }
        order
    }

    fn visit(
        &self,
        name: &str,
        within: &impl Fn(&str) -> bool,
        started: &mut BTreeSet<String>,
        order: &mut Vec<String>,
    ) {
        // An import cycle ends where it began.
        if !started.insert(name.to_owned()) {
            return;
        }
        for (_, file) in self.local(name).filter(|(_, file)| within(file)) {
            self.visit(file, within, started, order);
        }
        order.push(name.to_owned());
    }
}

/// The file a relative import names, the way TypeScript looks it up.
pub fn resolve(from: &str, specifier: &str, files: &Files) -> Option<String> {
    let dir = from.rsplit_once('/').map_or("", |(dir, _)| dir);
    let path = normalize(&format!("{dir}/{specifier}"))?;
    let mut options = vec![path.clone()];
    for (written, sources) in [
        (".js", &[".ts", ".tsx"][..]),
        (".jsx", &[".tsx"]),
        (".mjs", &[".mts"]),
        (".cjs", &[".cts"]),
    ] {
        if let Some(stem) = path.strip_suffix(written) {
            options.extend(sources.iter().map(|ext| format!("{stem}{ext}")));
        }
    }
    for ext in [".ts", ".tsx", ".d.ts", ".js", ".jsx"] {
        options.push(format!("{path}{ext}"));
        options.push(format!("{path}/index{ext}"));
    }
    options.into_iter().find(|name| files.contains_key(name))
}

/// `a/./b/../c` as `a/c`. `None` if it climbs out of the project.
fn normalize(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(names: &[&str]) -> Files {
        names
            .iter()
            .map(|name| ((*name).to_owned(), b"".as_slice().into()))
            .collect()
    }

    fn graph(edges: &[(&str, &[&str])]) -> Graph {
        let import = |file: &str| {
            let import = Import {
                start: 0,
                end: 0,
                specifier: format!("./{file}"),
            };
            (import, Some(file.to_owned()))
        };
        Graph {
            imports: edges
                .iter()
                .map(|(name, list)| ((*name).to_owned(), list.iter().map(|f| import(f)).collect()))
                .collect(),
        }
    }

    #[test]
    fn resolves_relative_imports_like_typescript() {
        let all = files(&[
            "src/a.ts",
            "src/lib/index.tsx",
            "src/b.mts",
            "types.ts",
            "src/d.json",
        ]);
        let found = |from, specifier| resolve(from, specifier, &all);
        assert_eq!(found("src/x.ts", "./a"), Some("src/a.ts".into()));
        assert_eq!(found("src/x.ts", "./a.js"), Some("src/a.ts".into()));
        assert_eq!(found("src/x.ts", "./lib"), Some("src/lib/index.tsx".into()));
        assert_eq!(found("src/x.ts", "./b.mjs"), Some("src/b.mts".into()));
        assert_eq!(found("src/x.ts", "./d.json"), Some("src/d.json".into()));
        assert_eq!(
            found("src/lib/y.ts", "../../types"),
            Some("types.ts".into())
        );
        assert_eq!(found("src/x.ts", "../../outside"), None);
        assert_eq!(found("src/x.ts", "./missing"), None);
    }

    #[test]
    fn orders_files_by_their_imports() {
        let cycle = graph(&[
            ("a", &["b", "c"]),
            ("b", &["c"]),
            ("c", &["a"]),
            ("d", &["a"]),
        ]);
        let all = |_: &str| true;
        assert_eq!(cycle.dependencies_first(["a"], all), ["c", "b", "a"]);
        assert_eq!(cycle.dependencies_first(["b", "a"], all), ["a", "c", "b"]);
        assert_eq!(cycle.dependencies_first(["a"], |f| f != "b"), ["c", "a"]);
        let starts = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
        assert_eq!(cycle.reachable(&starts(&["b"])), ["b", "c", "a"]);
        assert_eq!(cycle.reachable(&starts(&["d"])), ["d", "a", "b", "c"]);
        assert_eq!(cycle.reachable(&starts(&["c", "d"])), ["c", "d", "a", "b"]);
    }
}
