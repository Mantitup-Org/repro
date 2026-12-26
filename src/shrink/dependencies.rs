//! Remove dependencies from the manifests while the failure stays.

use std::io;

use super::Trials;
use crate::project::{Dependency, Files, Manifests};
use crate::reduce_batched;

/// Smaller manifests, or `None` if every dependency is needed. `fixed` holds
/// the original ones. Packages named in `keep` stay. Call `Trials::use_packages` first, so that each
/// copy shows only the packages its manifest needs.
pub fn reduce_dependencies(
    trials: &mut Trials,
    sources: &Files,
    (manifests, fixed): (&Manifests, &Files),
    keep: &[&str],
) -> io::Result<Option<Files>> {
    let all = manifests.declared(fixed).map_err(io::Error::other)?;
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
        let mut files = sources.clone();
        files.extend(
            manifests
                .without(fixed, &removed)
                .map_err(io::Error::other)?,
        );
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
    let names = manifests.names();
    Ok(Some(
        best.into_iter()
            .filter(|(name, _)| names.contains(&name.as_str()))
            .collect(),
    ))
}
