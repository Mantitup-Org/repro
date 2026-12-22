//! File contents keyed by project-relative path.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// File contents by project-relative path with forward slashes.
pub type Files = BTreeMap<String, Arc<[u8]>>;

pub fn count_lines(files: &Files) -> usize {
    files
        .values()
        .map(|content| String::from_utf8_lossy(content).lines().count())
        .sum()
}

pub fn write_files(dir: &Path, files: &Files) -> io::Result<()> {
    files
        .iter()
        .try_for_each(|(name, content)| write_file(dir, name, content))
}

pub fn write_file(dir: &Path, name: &str, content: &[u8]) -> io::Result<()> {
    let path = dir.join(name);
    fs::create_dir_all(path.parent().unwrap_or(dir))?;
    fs::write(path, content)
}

/// An absolute path without links, in the form Node and TypeScript print.
pub fn canonical(path: &Path) -> io::Result<PathBuf> {
    let path = fs::canonicalize(path)?;
    let text = path.to_string_lossy();
    Ok(match text.strip_prefix(r"\\?\") {
        Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => path,
    })
}

pub fn read_into(files: &mut Files, root: &Path, path: &Path) -> io::Result<()> {
    let name = relative(root, path)?;
    // The path itself is inside the project. Make sure no link leads out.
    relative(root, &canonical(path)?)?;
    files.insert(name, fs::read(path)?.into());
    Ok(())
}

pub fn relative(root: &Path, path: &Path) -> io::Result<String> {
    path.strip_prefix(root)
        .map(|path| path.to_string_lossy().replace('\\', "/"))
        .map_err(|_| {
            io::Error::other(format!(
                "{} is outside the project folder {}. Run Repro on a folder that contains both.",
                path.display(),
                root.display()
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_outside_the_project_are_rejected() {
        let root = Path::new("/work/shop");
        assert_eq!(
            relative(root, Path::new("/work/shop/src/a.ts")).unwrap(),
            "src/a.ts"
        );
        assert!(relative(root, Path::new("/work/shared/a.ts")).is_err());
        assert!(relative(root, Path::new("/work/shop-two/a.ts")).is_err());
    }
}
