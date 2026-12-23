//! Print a local Markdown draft. Never send code or create a remote issue.
use std::{fs, io, path::Path};

pub fn run(dir: &Path) -> io::Result<()> {
    let path = dir.join("README.md");
    let meta = fs::symlink_metadata(&path)?;
    if !meta.is_file() || meta.len() > 1024 * 1024 {
        return Err(io::Error::other(
            "Expected a regular Repro README under 1 MiB.",
        ));
    }
    let text = fs::read_to_string(path)?.replace("\r\n", "\n");
    let Some((title, details)) = text
        .strip_prefix("# Reproduction of ")
        .and_then(|s| s.split_once('\n'))
        .filter(|(_, s)| s.contains("Expected failure:") && s.contains("**Status**"))
    else {
        return Err(io::Error::other(
            "Choose an exported Repro folder with its generated README.",
        ));
    };
    repro::say!(
        "# {title}\n\n## Expected behavior\n\n<!-- Describe what should happen. -->\n\n## Steps to reproduce\n\n<!-- Attach the reviewed project or link to it here. -->\n\n{}\n\nGenerated with Repro {}.",
        details
            .trim()
            .replacen("Expected failure:", "## Actual behavior", 1),
        env!("CARGO_PKG_VERSION")
    );
    repro::note!("Local draft only. Review paths, commands and failure details before sharing.");
    Ok(())
}
