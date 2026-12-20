//! A disposable copy of a project that can be changed freely.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use super::files::{Files, canonical, write_file, write_files};
use crate::typescript::Compiler;

/// A temporary project directory, deleted when dropped.
pub struct Workspace {
    dir: PathBuf,
    fixed: Files,
    sources: Files,
}

impl Workspace {
    pub fn new(fixed: &Files) -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let base = canonical(&std::env::temp_dir())?;
        let id = std::process::id();
        let dir = loop {
            let count = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = base.join(format!("repro-{id}-{count}"));
            match fs::create_dir(&dir) {
                Ok(()) => break dir,
                // Left behind by an interrupted run that had the same id.
                Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {}
                Err(err) => return Err(err),
            }
        };
        let workspace = Self {
            dir,
            fixed: fixed.clone(),
            sources: Files::new(),
        };
        write_files(&workspace.dir, fixed)?;
        Ok(workspace)
    }

    /// Make the original project's installed packages available here.
    pub fn link_packages(&self, compiler: &Compiler, package_dirs: &[String]) -> io::Result<()> {
        for dir in package_dirs {
            compiler.link_packages(
                &compiler.root.join(dir).join("node_modules"),
                &self.dir.join(dir).join("node_modules"),
            )?;
        }
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// Hold exactly `sources`, and drop anything the last compiler run wrote.
    pub fn set_sources(&mut self, sources: &Files) -> io::Result<()> {
        self.remove_extra_files(&self.dir, "", sources)?;
        for (name, content) in sources {
            if self.sources.get(name) != Some(content) {
                write_file(&self.dir, name, content)?;
            }
        }
        self.sources.clone_from(sources);
        Ok(())
    }

    fn remove_extra_files(&self, dir: &Path, prefix: &str, sources: &Files) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            // The only links are the packages. Never follow one.
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                self.remove_extra_files(&entry.path(), &format!("{name}/"), sources)?;
            } else if !self.fixed.contains_key(&name) && !sources.contains_key(&name) {
                fs::remove_file(entry.path())?;
            }
        }
        Ok(())
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        // This removes links themselves and leaves their targets alone.
        if let Err(err) = fs::remove_dir_all(&self.dir) {
            eprintln!("Could not delete {}: {err}", self.dir.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runner::Limits;

    fn files(list: &[(&str, &str)]) -> Files {
        list.iter()
            .map(|(name, text)| ((*name).to_owned(), text.as_bytes().into()))
            .collect()
    }

    #[test]
    fn holds_only_the_fixed_files_and_the_current_sources() {
        let mut workspace = Workspace::new(&files(&[("tsconfig.json", "{}")])).unwrap();
        let dir = workspace.path().to_owned();
        workspace
            .set_sources(&files(&[("src/a.ts", "1"), ("src/b.ts", "2")]))
            .unwrap();
        fs::write(dir.join("cache.tsbuildinfo"), "stale").unwrap();
        workspace.set_sources(&files(&[("src/b.ts", "3")])).unwrap();
        assert!(dir.join("tsconfig.json").exists());
        assert!(!dir.join("src/a.ts").exists());
        assert!(!dir.join("cache.tsbuildinfo").exists());
        assert_eq!(fs::read_to_string(dir.join("src/b.ts")).unwrap(), "3");
        drop(workspace);
        assert!(!dir.exists());
    }

    #[test]
    fn cleaning_up_never_reaches_linked_packages() {
        let project = Workspace::new(&files(&[
            ("node_modules/left/index.d.ts", "left"),
            ("node_modules/@types/right/index.d.ts", "right"),
            ("node_modules/.cache/old", "cache"),
        ]))
        .unwrap();
        let compiler = Compiler {
            config: "tsconfig.json".into(),
            limits: Limits::seconds(30),
            root: project.path().to_owned(),
        };
        let mut workspace = Workspace::new(&Files::new()).unwrap();
        workspace
            .link_packages(&compiler, &[String::new()])
            .unwrap();
        let modules = workspace.path().join("node_modules");
        let linked = modules.join("@types/right/index.d.ts");
        assert_eq!(fs::read_to_string(&linked).unwrap(), "right");
        assert!(!modules.join(".cache").exists());

        // A cache written by the compiler stays out of the original.
        fs::create_dir(modules.join(".tmp")).unwrap();
        fs::write(modules.join(".tmp/info"), "new").unwrap();
        workspace.set_sources(&Files::new()).unwrap();
        assert!(!modules.join(".tmp/info").exists());
        assert!(linked.exists());
        drop(workspace);
        let original = project.path().join("node_modules");
        assert!(!original.join(".tmp").exists());
        for name in ["left/index.d.ts", "@types/right/index.d.ts", ".cache/old"] {
            assert!(original.join(name).exists(), "{name}");
        }
    }
}
