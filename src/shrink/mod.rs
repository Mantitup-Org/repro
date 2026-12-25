//! Search for the smallest project that still reports the target error.

mod code;
mod dependencies;
mod graph;
mod hollow;
mod merge;
mod trials;
mod worker;

use std::collections::BTreeSet;
use std::io;

pub use dependencies::reduce_dependencies;
pub use trials::{NO_PARSER, Trials};

use crate::project::Files;
use crate::reduce_batched;
use graph::Graph;

/// Repeat rounds until one changes nothing, because less code often makes
/// another file or piece removable. Each round's result is confirmed with
/// `tsc` before the next round starts from it.
pub fn shrink(trials: &mut Trials, original: Files) -> io::Result<Files> {
    // The original was checked with `tsc` before the search.
    let mut confirmed = original.clone();
    let mut best = original;
    loop {
        let before = best.clone();
        best = round(trials, best)?;
        if !trials.confirm(&best)? {
            // A server was wrong. Only `tsc` is asked from now on.
            best = confirmed.clone();
            continue;
        }
        confirmed = best.clone();
        if best == before || trials.out_of_time() {
            break;
        }
    }
    let tidied = tidy(trials, best.clone())?;
    Ok(if tidied != best && trials.confirm(&tidied)? {
        tidied
    } else {
        best
    })
}

/// Start with the file that reports the error and move outwards through its
/// imports. Whenever a file stops importing something, the files the error
/// no longer reaches go at once. Then try removing each remaining file, for
/// files that matter without an import, and putting what is left into one.
fn round(trials: &mut Trials, mut best: Files) -> io::Result<Files> {
    // Without a known entry file, imports cannot say what is unused.
    if trials.roots().is_empty() {
        best = remove_files(trials, best)?;
    }
    best = remove_unreached(trials, best)?;
    let mut done = BTreeSet::new();
    while let Some(name) = next_file(trials, &best, &done)? {
        if trials.out_of_time() {
            break;
        }
        done.insert(name.clone());
        let simplified = code::simplify(trials, best.clone(), &name)?;
        if simplified != best {
            best = remove_unreached(trials, simplified)?;
        }
    }
    best = remove_files(trials, best)?;
    merge::merge_files(trials, best)
}

/// The file nearest to the failure through imports that is not done yet.
/// Files the failure does not reach come last.
fn next_file(
    trials: &mut Trials,
    best: &Files,
    done: &BTreeSet<String>,
) -> io::Result<Option<String>> {
    let roots = present_roots(trials, best.keys());
    let mut order = match roots.is_empty() {
        true => Vec::new(),
        false => Graph::read(trials, best)?.reachable(&roots),
    };
    order.extend(best.keys().cloned());
    Ok(order.into_iter().find(|name| !done.contains(name)))
}

/// Remove every code file the roots do not reach through imports.
/// Declaration files and data stay, since they can apply without an import.
fn remove_unreached(trials: &mut Trials, best: Files) -> io::Result<Files> {
    let roots = present_roots(trials, best.keys());
    if roots.is_empty() {
        return Ok(best);
    }
    let reached: BTreeSet<String> = Graph::read(trials, &best)?
        .reachable(&roots)
        .into_iter()
        .collect();
    let candidate: Files = best
        .iter()
        .filter(|(name, _)| reached.contains(*name) || !code::is_module(name))
        .map(|(name, text)| (name.clone(), text.clone()))
        .collect();
    Ok(
        if candidate.len() < best.len() && trials.accept(&candidate)? {
            candidate
        } else {
            best
        },
    )
}

fn present_roots<'f>(trials: &Trials, files: impl IntoIterator<Item = &'f String>) -> Vec<String> {
    let files: BTreeSet<&String> = files.into_iter().collect();
    trials
        .roots()
        .iter()
        .filter(|root| files.contains(root))
        .cloned()
        .collect()
}

/// Drop the blank lines removals left, if the error stays the same.
fn tidy(trials: &mut Trials, best: Files) -> io::Result<Files> {
    let tidied: Files = best
        .iter()
        .map(|(name, text)| {
            if code::is_code(name) || code::is_text(name) {
                (name.clone(), code::tidy(text).into())
            } else {
                (name.clone(), text.clone())
            }
        })
        .collect();
    Ok(if tidied != best && trials.accept(&tidied)? {
        tidied
    } else {
        best
    })
}

fn remove_files(trials: &mut Trials, sources: Files) -> io::Result<Files> {
    let select = |names: &[String]| -> Files {
        names
            .iter()
            .map(|name| (name.clone(), sources[name].clone()))
            .collect()
    };
    let names = sources.keys().cloned().collect();
    let kept = reduce_batched(names, trials.width(), |batch| {
        let candidates: Vec<Files> = batch.iter().map(|names| select(names)).collect();
        trials.first_accepted(&candidates)
    })?;
    Ok(select(&kept))
}
