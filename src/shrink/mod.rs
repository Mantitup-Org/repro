//! Search for the smallest project that still reports the target error.

mod code;
mod trials;

use std::io;

pub use trials::Trials;

use crate::project::Files;
use crate::reduce;

/// Remove whole files, then code inside the files that are left. Repeat until
/// nothing changes, because less code often makes another file removable.
pub fn shrink(trials: &mut Trials, mut best: Files) -> io::Result<Files> {
    loop {
        let before = best.clone();
        best = remove_files(trials, best)?;
        for name in best.keys().cloned().collect::<Vec<_>>() {
            best = code::remove_code(trials, best, &name)?;
        }
        if best == before || trials.out_of_time() {
            return Ok(best);
        }
    }
}

fn remove_files(trials: &mut Trials, sources: Files) -> io::Result<Files> {
    let select = |names: &[String]| -> Files {
        names
            .iter()
            .map(|name| (name.clone(), sources[name].clone()))
            .collect()
    };
    let names = sources.keys().cloned().collect();
    let kept = reduce(names, |names| trials.accept(&select(names)))?;
    Ok(select(&kept))
}
