//! Put the remaining code files into one file.

use std::collections::BTreeSet;
use std::io;

use super::Trials;
use super::graph::Graph;
use crate::outline::Language;
use crate::project::Files;
use crate::python::Part;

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
    if Language::of(&target) == Some(Language::Python) {
        return merge_python(trials, best, &target);
    }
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

/// Python modules are often used by name, as in `cart.total()`, so the parser
/// rewrites those uses. If all files together do not work, for example since
/// two have a function with the same name, as many as possible are merged one
/// by one, starting with those that no other file needs.
fn merge_python(trials: &mut Trials, best: Files, target: &str) -> io::Result<Files> {
    let names: BTreeSet<&str> = best
        .keys()
        .map(String::as_str)
        .filter(|name| Language::of(name) == Some(Language::Python))
        .collect();
    if names.len() < 2 || !names.contains(target) || trials.out_of_time() {
        return Ok(best);
    }
    let graph = Graph::read(trials, &best)?;
    let others = names.iter().copied().filter(|name| *name != target);
    let order = graph.dependencies_first(others.chain([target]), |file| names.contains(file));
    // In a cycle, the target can come before files that need it.
    let order: Vec<&str> = order
        .iter()
        .map(String::as_str)
        .filter(|name| *name != target)
        .chain([target])
        .collect();

    let merged = |trials: &mut Trials, chosen: &[&str]| -> io::Result<Option<Files>> {
        let mut parts = Vec::new();
        for name in chosen {
            let Ok(text) = std::str::from_utf8(&best[*name]) else {
                return Ok(None);
            };
            let local = graph.local(name).filter(|(_, file)| chosen.contains(file));
            parts.push(Part {
                name,
                text,
                local: local.map(|(import, _)| import.specifier.as_str()).collect(),
            });
        }
        let Some(text) = trials.merge_python(&parts)? else {
            return Ok(None);
        };
        let mut candidate: Files = best
            .iter()
            .filter(|(name, _)| !chosen.contains(&name.as_str()))
            .map(|(name, text)| (name.clone(), text.clone()))
            .collect();
        candidate.insert(target.to_owned(), text.into_bytes().into());
        Ok(trials.accept(&candidate)?.then_some(candidate))
    };
    if let Some(candidate) = merged(trials, &order)? {
        return Ok(candidate);
    }
    let mut result = None;
    let mut chosen = vec![target];
    for name in order.iter().rev().skip(1) {
        chosen.insert(0, name);
        match merged(trials, &chosen)? {
            Some(candidate) => result = Some(candidate),
            None => {
                chosen.remove(0);
            }
        }
    }
    Ok(result.unwrap_or(best))
}
