//! Recognize the package manager from its lockfile.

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
