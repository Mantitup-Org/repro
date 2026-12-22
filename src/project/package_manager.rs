//! Recognize the package manager from its lockfile.

use std::path::Path;

use super::Files;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageManager {
    Npm,
    Pnpm,
    Yarn,
    Bun,
}

const LOCKFILES: &[(&str, PackageManager)] = &[
    ("package-lock.json", PackageManager::Npm),
    ("npm-shrinkwrap.json", PackageManager::Npm),
    ("pnpm-lock.yaml", PackageManager::Pnpm),
    ("yarn.lock", PackageManager::Yarn),
    ("bun.lock", PackageManager::Bun),
    ("bun.lockb", PackageManager::Bun),
];

impl PackageManager {
    pub fn lockfiles() -> impl Iterator<Item = &'static str> {
        LOCKFILES.iter().map(|(name, _)| *name)
    }

    /// Look for a lockfile at the top of the project.
    pub fn detect(files: &Files) -> Option<Self> {
        LOCKFILES
            .iter()
            .find(|(name, _)| files.contains_key(*name))
            .map(|(_, manager)| *manager)
    }

    /// The manager whose lockfile is at the top of `root`.
    pub fn find(root: &Path) -> Option<Self> {
        LOCKFILES
            .iter()
            .find(|(name, _)| root.join(name).is_file())
            .map(|(_, manager)| *manager)
    }

    /// The command that runs a `package.json` script.
    pub fn run_script(self, script: &str) -> String {
        let manager = match self {
            Self::Npm => "npm",
            Self::Pnpm => "pnpm",
            Self::Yarn => "yarn",
            Self::Bun => "bun",
        };
        format!("{manager} run {script}")
    }

    /// The command that installs exactly the locked versions.
    pub fn install_command(self) -> &'static str {
        match self {
            Self::Npm => "npm ci --ignore-scripts",
            Self::Pnpm => "pnpm install --frozen-lockfile --ignore-scripts",
            Self::Yarn => "yarn install --frozen-lockfile",
            Self::Bun => "bun install --frozen-lockfile --ignore-scripts",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_the_manager_from_a_root_lockfile() {
        let with = |name: &str| Files::from([(name.to_owned(), b"".as_slice().into())]);
        assert_eq!(
            PackageManager::detect(&with("pnpm-lock.yaml")),
            Some(PackageManager::Pnpm)
        );
        assert_eq!(PackageManager::detect(&with("docs/yarn.lock")), None);
    }
}
