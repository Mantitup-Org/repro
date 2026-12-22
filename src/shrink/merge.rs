//! Put the remaining code files into one file.

use std::collections::BTreeSet;
use std::io;

use super::Trials;
use super::graph::Graph;
use crate::project::Files;

/// Files are only merged with files of the same language.
const TYPESCRIPT: &[&str] = &[".ts", ".tsx", ".mts", ".cts"];
const JAVASCRIPT: &[&str] = &[".js", ".jsx", ".mjs", ".cjs"];
const DECLARATIONS: &[&str] = &[".d.ts", ".d.mts", ".d.cts"];

/// One file is easier to read and paste than several. The rest go into the
/// file with the failure, or the program's entry file. Files come after the
/// files they import, and imports between them are dropped. The result is
/// kept only if it still shows the target error and nothing else.
pub fn merge_files(trials: &mut Trials, best: Files) -> io::Result<Files> {
    let Some(target) = trials.merge_into().map(str::to_owned) else {
        return Ok(best);
    };
    let mergeable = [TYPESCRIPT, JAVASCRIPT]
        .into_iter()
        .find(|exts| exts.iter().any(|ext| target.ends_with(ext)))
        .unwrap_or_default();
    let names: BTreeSet<&str> = best
        .keys()
        .map(String::as_str)
        .filter(|name| mergeable.iter().any(|ext| name.ends_with(ext)))
        .filter(|name| !DECLARATIONS.iter().any(|ext| name.ends_with(ext)))
        .collect();
    if names.len() < 2 || !names.contains(target.as_str()) || trials.out_of_time() {
        return Ok(best);
    }
    let graph = Graph::read(trials, &best)?;
    let others = names.iter().copied().filter(|name| *name != target);
    let order =
        graph.dependencies_first(others.chain([target.as_str()]), |file| names.contains(file));

    let mut merged = Vec::new();
    for name in &order {
        let text = &best[name];
        let mut position = 0;
        for (import, _) in graph.local(name).filter(|(_, file)| names.contains(file)) {
            if import.start < position || import.end > text.len() {
                continue;
            }
            merged.extend_from_slice(&text[position..import.start]);
            position = import.end;
        }
        merged.extend_from_slice(&text[position..]);
        if !merged.ends_with(b"\n") {
            merged.push(b'\n');
        }
    }
    let skip = merged
        .iter()
        .take_while(|b| b.is_ascii_whitespace())
        .count();
    let mut candidate: Files = best
        .iter()
        .filter(|(name, _)| !names.contains(name.as_str()))
        .map(|(name, text)| (name.clone(), text.clone()))
        .collect();
    candidate.insert(target, merged.split_off(skip).into());
    Ok(if trials.accept(&candidate)? {
        candidate
    } else {
        best
    })
}
