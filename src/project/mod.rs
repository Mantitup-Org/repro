//! Read a project and decide which files take part in a check.

mod dependencies;
mod files;
mod package_manager;
mod packages;
mod scan;
mod workspace;

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

pub use dependencies::{Dependency, Manifests, PackageGraph, declared, prune_lock};
pub use files::{Files, canonical, count_lines, write_files};
pub use package_manager::PackageManager;
pub use packages::{Outside, built_files, installed_above, outside_package};
pub use workspace::Workspace;

use crate::typescript::Compiler;
use files::{read_into, relative};

/// The parts of a project that take part in a check.
#[derive(Default)]
pub struct Project {
    /// Configuration, manifests and lockfile. These are never reduced.
    pub fixed: Files,
    pub sources: Files,
    /// Project-relative directories that contain `node_modules`.
    pub package_dirs: Vec<String>,
    /// Files left out, with the reason.
    pub left_out: Vec<(String, &'static str)>,
}

impl Project {
    /// The files TypeScript reads, without writing to the project.
    pub fn load(compiler: &Compiler) -> io::Result<Self> {
        let root = &compiler.root;
        let mut fixed = Files::new();
        for path in compiler.config_files()? {
            if !in_packages(&path.to_string_lossy()) {
                read_into(&mut fixed, root, &path)?;
            }
        }
        let mut sources = Files::new();
        let mut left_out = Vec::new();
        for path in compiler.list_files(root)? {
            if in_packages(&path) {
                continue;
            }
            if looks_like_credentials(&path) {
                left_out.push((
                    relative(root, Path::new(&path))?,
                    "it may contain credentials",
                ));
                continue;
            }
            read_into(&mut sources, root, Path::new(&path))?;
        }

        // Manifests decide module formats.
        for dir in parents(fixed.keys().chain(sources.keys())) {
            let manifest = root.join(&dir).join("package.json");
            if manifest.is_file() {
                read_into(&mut fixed, root, &manifest)?;
            }
        }
        let package_dirs = package_dirs(root, fixed.keys().chain(sources.keys()));
        for name in PackageManager::lockfiles() {
            if root.join(name).is_file() {
                read_into(&mut fixed, root, &root.join(name))?;
            }
        }
        sources.retain(|name, _| !fixed.contains_key(name));
        Ok(Self {
            fixed,
            sources,
            package_dirs,
            left_out,
        })
    }
}

/// Packages can be installed in any directory above a file.
fn package_dirs<'a>(root: &Path, files: impl Iterator<Item = &'a String>) -> Vec<String> {
    parents(files)
        .into_iter()
        .filter(|dir| root.join(dir).join("node_modules").is_dir())
        .collect()
}

fn in_packages(path: &str) -> bool {
    path.split(['/', '\\']).any(|part| part == "node_modules")
}

/// Every directory that contains one of the files, starting with the root, "".
fn parents<'a>(files: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    files
        .flat_map(|name| {
            std::iter::once("").chain(name.match_indices('/').map(|(end, _)| &name[..end]))
        })
        .map(str::to_owned)
        .collect()
}

/// Keep local exports and Cloud uploads aligned with the Cloud engine's exclusions.
pub fn looks_like_credentials(path: &str) -> bool {
    path.split(['/', '\\'])
        .any(|part| sensitive_name(&part.to_ascii_lowercase()))
}

fn sensitive_name(name: &str) -> bool {
    name.starts_with(".env")
        || name == ".dev.vars"
        || name.starts_with(".dev.vars.")
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
        || [".pem", ".key", ".pfx", ".p12", ".keystore"]
            .iter()
            .any(|end| name.ends_with(end))
        || [
            ".npmrc",
            ".pypirc",
            ".netrc",
            "credentials.json",
            "secrets.json",
            "secrets.toml",
            "service-account.json",
        ]
        .contains(&name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_credentials_without_blocking_source_names() {
        for name in ["/a/.env.local", r"C:\a\credentials.json", "/a/server.pem"] {
            assert!(looks_like_credentials(name), "{name}");
        }
        for name in ["/a/key.ts", "/a/credentials.ts", "/a/env.d.ts"] {
            assert!(!looks_like_credentials(name), "{name}");
        }
    }
}
