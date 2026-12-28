//! Read a project for a command, which may use any file in it.

use std::fs;
use std::io;
use std::path::Path;

use super::files::{read_into, relative};
use super::package_manager::PackageManager;
use super::{Project, looks_like_credentials, package_dirs, packages};
use crate::python;

/// Folders of installed packages, version control and build output.
const SKIPPED: &[&str] = &[
    "node_modules",
    ".repro",
    ".git",
    ".hg",
    ".svn",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".output",
    ".vercel",
    ".netlify",
    ".turbo",
    ".cache",
    ".vite",
    ".parcel-cache",
    "coverage",
    "__pycache__",
    ".pytest_cache",
    ".mypy_cache",
    ".ruff_cache",
    ".hypothesis",
    ".ipynb_checkpoints",
    ".tox",
    ".nox",
    ".eggs",
];

/// Files larger than this are left out.
const MAX_FILE: u64 = 4 * 1024 * 1024;

impl Project {
    /// Every file in the project except installed packages, build output,
    /// links and likely credentials. The build output of workspace packages is
    /// read if they run from it. Manifests, lockfiles and configuration are
    /// fixed. Everything else may be removed.
    pub fn scan(root: &Path) -> io::Result<Self> {
        let mut project = Project::default();
        visit(root, root, SKIPPED, &mut project)?;
        project.package_dirs =
            package_dirs(root, project.fixed.keys().chain(project.sources.keys()));
        let built = packages::built_files(root, &project)?;
        project.fixed.extend(built.fixed);
        project.sources.extend(built.sources);
        project.left_out.extend(built.left_out);
        Ok(project)
    }
}

/// Read `dir`, without the folders named in `skip`.
pub fn visit(root: &Path, dir: &Path, skip: &[&str], project: &mut Project) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<io::Result<_>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        let name = entry.file_name().to_string_lossy().into_owned();
        // A link could lead outside the project.
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            let skipped = skip.contains(&name.as_str())
                || name.ends_with(".egg-info")
                || python::is_environment(&path);
            if !skipped {
                visit(root, &path, skip, project)?;
            }
            continue;
        }
        let file = relative(root, &path)?;
        if looks_like_credentials(&file) {
            project.left_out.push((file, "it may contain credentials"));
        } else if entry.metadata()?.len() > MAX_FILE {
            project.left_out.push((file, "it is larger than 4 MiB"));
        } else if is_fixed(&file) {
            read_into(&mut project.fixed, root, &path)?;
        } else {
            read_into(&mut project.sources, root, &path)?;
        }
    }
    Ok(())
}

/// Manifests, lockfiles and configuration decide how everything else runs.
fn is_fixed(file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file);
    name == "package.json"
        || PackageManager::lockfiles().any(|lockfile| lockfile == name)
        || (name.starts_with("tsconfig") || name.starts_with("jsconfig")) && name.ends_with(".json")
        || name.contains(".config.")
        || name.starts_with('.')
        || python::manifest::is_configuration(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixes_configuration_and_reduces_the_rest() {
        for name in [
            "package.json",
            "package-lock.json",
            "tsconfig.app.json",
            "vite.config.ts",
            "web/next.config.mjs",
            ".babelrc",
            "pyproject.toml",
            "requirements-dev.txt",
        ] {
            assert!(is_fixed(name), "{name}");
        }
        for name in [
            "src/index.js",
            "index.html",
            "src/config.ts",
            "public/logo.svg",
            "shop/config.py",
            "notes.txt",
        ] {
            assert!(!is_fixed(name), "{name}");
        }
    }
}
