//! Write a reproduction to a new folder and prove that it fails the same way there.

mod readme;
mod replay;

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub use readme::{Readme, Versions};
pub use replay::{Packages, Replay, replay};

use crate::project::{Files, canonical, write_files};

/// Check the destination before spending time on a search. It must be new or
/// empty, and outside the project so that the original stays untouched.
pub fn check_destination(out: &Path, project: &Path) -> io::Result<PathBuf> {
    let out = std::path::absolute(out)?;
    if out.exists() && (!out.is_dir() || fs::read_dir(&out)?.next().is_some()) {
        return Err(io::Error::other(format!(
            "{} already exists and is not an empty folder",
            out.display()
        )));
    }
    if let Some(existing) = out.ancestors().find(|dir| dir.exists())
        && canonical(existing)?.starts_with(project)
    {
        return Err(io::Error::other(
            "The output folder must be outside the project",
        ));
    }
    Ok(out)
}

pub fn write(out: &Path, files: &Files) -> io::Result<()> {
    fs::create_dir_all(out)?;
    write_files(out, files)
}
