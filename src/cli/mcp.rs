//! Serve a single trusted project. Embed the adapter so the CLI stays portable.
use repro::{project::canonical, runner};
use std::{env, io, path::Path};

pub fn run(project: &Path) -> io::Result<()> {
    let root = canonical(project)?;
    if !root.is_dir() || root.parent().is_none() {
        return Err(io::Error::other(
            "Choose a project directory below a filesystem root.",
        ));
    }
    let status = runner::command("node", &["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"])
        .args([
            "--input-type=module",
            "--eval",
            include_str!("mcp.mjs"),
            "--",
        ])
        .arg(env::current_exe()?)
        .arg(root)
        .arg(env!("CARGO_PKG_VERSION"))
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("MCP server stopped: {status}")))
    }
}
