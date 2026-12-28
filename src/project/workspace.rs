//! A disposable copy of a project that can be changed freely.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Once};
use std::time::Duration;

use super::dependencies::{Manifests, PackageGraph};
use super::files::{Files, canonical, write_file, write_files};
use crate::python;
use crate::typescript::Compiler;

/// A new lock file is unlocked for a moment, so younger ones are left alone.
const LOCK_GRACE: Duration = Duration::from_secs(60);

/// Where links to hidden packages wait, inside `node_modules`. Node never
/// looks for a package with this name.
const HIDDEN: &str = ".repro-hidden";

/// A temporary project directory, deleted when dropped.
///
/// A run that is killed cannot clean up, so each directory has a lock file
/// beside it. The operating system releases the lock when the process ends,
/// and the next run deletes directories whose lock is free.
pub struct Workspace {
    dir: PathBuf,
    lock: (PathBuf, File),
    fixed: Files,
    sources: Files,
    /// Set while dependencies are reduced.
    packages: Option<Arc<PackageGraph>>,
    hidden: BTreeSet<String>,
}

impl Workspace {
    pub fn new(fixed: &Files) -> io::Result<Self> {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        static SWEEP: Once = Once::new();
        let base = canonical(&std::env::temp_dir())?;
        SWEEP.call_once(|| remove_abandoned(&base));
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
        let lock_path = PathBuf::from(format!("{}.lock", dir.to_string_lossy()));
        let lock = File::create(&lock_path)?;
        lock.try_lock()
            .map_err(|err| io::Error::other(err.to_string()))?;
        let workspace = Self {
            dir,
            lock: (lock_path, lock),
            fixed: fixed.clone(),
            sources: Files::new(),
            packages: None,
            hidden: BTreeSet::new(),
        };
        write_files(&workspace.dir, fixed)?;
        Ok(workspace)
    }

    /// Make the original project's installed packages available here. The
    /// packages of a workspace lead to their folders in this copy.
    pub fn link_packages(&self, compiler: &Compiler, package_dirs: &[String]) -> io::Result<()> {
        for dir in package_dirs {
            compiler.link_packages(
                &compiler.root.join(dir).join("node_modules"),
                &self.dir.join(dir).join("node_modules"),
                &self.dir,
            )?;
        }
        Ok(())
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// From now on, show only the installed packages that the current
    /// manifests need. Links to the others are moved aside, and Python is told
    /// which to hide.
    pub fn use_packages(&mut self, packages: Arc<PackageGraph>) -> io::Result<()> {
        self.packages = Some(packages);
        self.show_needed_packages()
    }

    /// Hold exactly `sources`, and drop anything the last run wrote, including
    /// folders left empty.
    /// A manifest among the sources replaces the original.
    pub fn set_sources(&mut self, sources: &Files) -> io::Result<()> {
        self.remove_extra_files(&self.dir, "", sources)?;
        for (name, content) in sources {
            if self.sources.get(name) != Some(content) {
                write_file(&self.dir, name, content)?;
            }
        }
        // Restore configuration that an earlier source replaced, or that a
        // tool rewrote, as Next.js does with `tsconfig.json`.
        for (name, content) in &self.fixed {
            if !sources.contains_key(name)
                && fs::read(self.dir.join(name)).ok().as_deref() != Some(&content[..])
            {
                write_file(&self.dir, name, content)?;
            }
        }
        self.sources.clone_from(sources);
        self.show_needed_packages()
    }

    fn show_needed_packages(&mut self) -> io::Result<()> {
        let Some(packages) = &self.packages else {
            return Ok(());
        };
        let mut manifests = Files::new();
        for name in packages.manifests.names() {
            if let Some(text) = self.sources.get(name).or_else(|| self.fixed.get(name)) {
                manifests.insert(name.to_owned(), text.clone());
            }
        }
        let needed = match manifests.is_empty() {
            true => None,
            false => packages.needed(&manifests),
        };
        let hide: BTreeSet<String> = match needed {
            Some(needed) => packages
                .names()
                .filter(|name| !needed.contains(*name))
                .cloned()
                .collect(),
            None => BTreeSet::new(),
        };
        if let Manifests::Python(_) = packages.manifests {
            let names: Vec<&str> = hide.iter().map(String::as_str).collect();
            return write_file(&self.dir, python::HIDDEN, names.join("\n").as_bytes());
        }
        let modules = self.dir.join("node_modules");
        let shown = modules.clone();
        let hidden = modules.join(HIDDEN);
        for name in self.hidden.difference(&hide) {
            move_link(&hidden.join(name), &shown.join(name))?;
        }
        for name in hide.difference(&self.hidden) {
            move_link(&shown.join(name), &hidden.join(name))?;
        }
        self.hidden = hide;
        Ok(())
    }

    fn remove_extra_files(&self, dir: &Path, prefix: &str, sources: &Files) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
            // The only links are the packages. Never follow one. Launchers
            // in `.bin` were copied there on purpose.
            if kind.is_symlink() || name.ends_with("node_modules/.bin") {
                continue;
            }
            if kind.is_dir() {
                self.remove_extra_files(&entry.path(), &format!("{name}/"), sources)?;
                // An empty folder can matter too: Next.js looks for `app`.
                // Folders of packages stay.
                if !name.split('/').any(|part| part == "node_modules")
                    && fs::read_dir(entry.path())?.next().is_none()
                {
                    fs::remove_dir(entry.path())?;
                }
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
            crate::note!("Could not delete {}: {err}", self.dir.display());
            return;
        }
        let _ = fs::remove_file(&self.lock.0);
    }
}

/// Move a package's link, if it is there.
fn move_link(from: &Path, to: &Path) -> io::Result<()> {
    if fs::symlink_metadata(from).is_err() {
        return Ok(());
    }
    fs::create_dir_all(to.parent().expect("inside node_modules"))?;
    fs::rename(from, to)
}

/// Delete the directories of runs that ended without cleaning up.
fn remove_abandoned(base: &Path) {
    let Ok(entries) = fs::read_dir(base) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(dir) = name
            .strip_suffix(".lock")
            .filter(|n| n.starts_with("repro-"))
        else {
            continue;
        };
        let age = entry.metadata().and_then(|m| m.modified()).ok();
        if age
            .and_then(|time| time.elapsed().ok())
            .is_none_or(|age| age < LOCK_GRACE)
        {
            continue;
        }
        let Ok(lock) = File::options().write(true).open(entry.path()) else {
            continue;
        };
        // A run that is still going holds the lock.
        if lock.try_lock().is_err() {
            continue;
        }
        let _ = fs::remove_dir_all(base.join(dir));
        if !base.join(dir).exists() {
            drop(lock);
            let _ = fs::remove_file(entry.path());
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
    fn shows_only_the_packages_the_current_manifest_needs() {
        let all = r#"{"dependencies": {"a": "1", "@s/b": "1"}}"#;
        let mut workspace = Workspace::new(&files(&[("package.json", all)])).unwrap();
        let modules = workspace.path().join("node_modules");
        for name in ["a", "@s/b", "c"] {
            fs::create_dir_all(modules.join(name)).unwrap();
        }
        // `a` uses `c`.
        let graph = PackageGraph::from_listing("a\tc\n@s/b\nc\n");
        workspace.use_packages(Arc::new(graph)).unwrap();
        let shown = |name: &str| modules.join(name).exists();
        assert!(shown("a") && shown("@s/b") && shown("c"));

        let only_b = r#"{"dependencies": {"@s/b": "1"}}"#;
        workspace
            .set_sources(&files(&[("package.json", only_b)]))
            .unwrap();
        assert!(!shown("a") && shown("@s/b") && !shown("c"));
        // Without the smaller manifest, the original's packages come back.
        workspace.set_sources(&Files::new()).unwrap();
        assert!(shown("a") && shown("@s/b") && shown("c"));
        assert_eq!(
            fs::read_to_string(workspace.path().join("package.json")).unwrap(),
            all
        );
    }

    #[test]
    fn holds_only_the_fixed_files_and_the_current_sources() {
        let mut workspace = Workspace::new(&files(&[("tsconfig.json", "{}")])).unwrap();
        let dir = workspace.path().to_owned();
        workspace
            .set_sources(&files(&[("src/a.ts", "1"), ("src/b.ts", "2")]))
            .unwrap();
        fs::write(dir.join("cache.tsbuildinfo"), "stale").unwrap();
        fs::create_dir_all(dir.join("app/empty")).unwrap();
        fs::write(dir.join("tsconfig.json"), "{\"rewritten\": true}").unwrap();
        workspace.set_sources(&files(&[("src/b.ts", "3")])).unwrap();
        assert_eq!(fs::read_to_string(dir.join("tsconfig.json")).unwrap(), "{}");
        assert!(!dir.join("app").exists());
        assert!(!dir.join("src/a.ts").exists());
        assert!(!dir.join("cache.tsbuildinfo").exists());
        assert_eq!(fs::read_to_string(dir.join("src/b.ts")).unwrap(), "3");
        let lock = PathBuf::from(format!("{}.lock", dir.to_string_lossy()));
        assert!(lock.exists());
        drop(workspace);
        assert!(!dir.exists());
        assert!(!lock.exists());
    }

    #[test]
    fn removes_only_the_directories_of_runs_that_ended() {
        let base = Workspace::new(&Files::new()).unwrap();
        let old = std::time::SystemTime::now() - LOCK_GRACE * 2;
        let make = |name: &str, age| {
            fs::create_dir(base.path().join(name)).unwrap();
            let lock = File::create(base.path().join(format!("{name}.lock"))).unwrap();
            lock.set_modified(age).unwrap();
            lock
        };
        drop(make("repro-1-0", old));
        let running = make("repro-2-0", old);
        running.lock().unwrap();
        drop(make("repro-3-0", std::time::SystemTime::now()));
        fs::create_dir(base.path().join("unrelated")).unwrap();

        remove_abandoned(base.path());
        let left: Vec<String> = fs::read_dir(base.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(!left.contains(&"repro-1-0".to_owned()), "{left:?}");
        assert!(!left.contains(&"repro-1-0.lock".to_owned()), "{left:?}");
        for kept in ["repro-2-0", "repro-2-0.lock", "repro-3-0", "unrelated"] {
            assert!(left.contains(&kept.to_owned()), "{kept} in {left:?}");
        }
        drop(running);
    }

    #[test]
    fn cleaning_up_never_reaches_linked_packages() {
        let project = Workspace::new(&files(&[
            ("node_modules/left/index.d.ts", "left"),
            ("node_modules/@types/right/index.d.ts", "right"),
            ("node_modules/.cache/old", "cache"),
        ]))
        .unwrap();
        let compiler = Compiler::new(
            project.path().to_owned(),
            "tsconfig.json",
            "TS2322",
            Limits::seconds(30),
        );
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
