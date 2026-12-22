//! Remove dependencies from `package.json` while the failure stays.

use std::io;

use super::Trials;
use crate::project::{Dependency, Files, declared, without};
use crate::reduce_batched;

/// A smaller `manifest`, or `None` if every dependency is needed. Packages
/// named in `keep` stay. Call `Trials::use_packages` first, so that each
/// copy shows only the packages its manifest needs.
pub fn reduce_dependencies(
    trials: &mut Trials,
    sources: &Files,
    manifest: &[u8],
    keep: &[&str],
) -> io::Result<Option<Vec<u8>>> {
    let all = declared(manifest).map_err(io::Error::other)?;
    let removable: Vec<Dependency> = all
        .into_iter()
        .filter(|d| !keep.contains(&d.name.as_str()))
        .collect();
    if removable.is_empty() || trials.out_of_time() {
        return Ok(None);
    }
    let candidate = |kept: &[Dependency]| -> io::Result<Files> {
        let removed: Vec<Dependency> = removable
            .iter()
            .filter(|d| !kept.contains(d))
            .cloned()
            .collect();
        let manifest = without(manifest, &removed).map_err(io::Error::other)?;
        let mut files = sources.clone();
        files.insert("package.json".to_owned(), manifest.into());
        Ok(files)
    };
    let kept = reduce_batched(removable.clone(), trials.width(), |batch| {
        let candidates = batch
            .iter()
            .map(|kept| candidate(kept))
            .collect::<io::Result<Vec<_>>>()?;
        trials.first_accepted(&candidates)
    })?;
    if kept.len() == removable.len() {
        return Ok(None);
    }
    let best = candidate(&kept)?;
    if !trials.confirm(&best)? {
        return Ok(None);
    }
    Ok(Some(best["package.json"].to_vec()))
}
