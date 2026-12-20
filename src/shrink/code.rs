//! Remove statements and type members from one file.

use std::io;

use super::Trials;
use crate::project::Files;
use crate::reduce;
use crate::typescript::Span;

const EXTENSIONS: &[&str] = &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// Work from the outside in: top-level declarations first, then the contents
/// of those that were kept. Pieces at one depth never overlap.
pub fn remove_code(trials: &mut Trials, mut best: Files, name: &str) -> io::Result<Files> {
    let extension = name.rsplit('.').next().unwrap_or_default();
    if !EXTENSIONS.contains(&extension) || trials.out_of_time() {
        return Ok(best);
    }
    let mut outline = trials.outline(&best, name)?;
    for depth in 0.. {
        let level: Vec<Span> = outline
            .iter()
            .copied()
            .filter(|span| span.depth == depth)
            .collect();
        if level.is_empty() || trials.out_of_time() {
            break;
        }
        let text = best[name].clone();
        let candidate = |kept: &[Span]| {
            let mut files = best.clone();
            files.insert(name.to_owned(), without(&text, &level, kept).into());
            files
        };
        let kept = reduce(level.clone(), |kept| trials.accept(&candidate(kept)))?;
        if kept.len() < level.len() {
            best = candidate(&kept);
            outline = trials.outline(&best, name)?;
        }
    }
    Ok(best)
}

/// `text` without the pieces of `level` that are missing from `kept`.
fn without(text: &[u8], level: &[Span], kept: &[Span]) -> Vec<u8> {
    let mut result = Vec::with_capacity(text.len());
    let mut position = 0;
    for piece in level.iter().filter(|piece| !kept.contains(piece)) {
        result.extend_from_slice(&text[position..piece.start]);
        position = piece.end;
    }
    result.extend_from_slice(&text[position..]);
    // A piece owns the line break before it, so the first one left can have
    // blank lines above it.
    let blank = result
        .iter()
        .take_while(|byte| matches!(byte, b'\r' | b'\n'))
        .count();
    result.split_off(blank)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_pieces_with_their_line_breaks() {
        let text = b"one;\ntwo;\nthree;\n";
        let level = [(0, 4), (4, 9), (9, 16)].map(|(start, end)| Span {
            depth: 0,
            start,
            end,
        });
        let keep = |kept: &[Span]| String::from_utf8(without(text, &level, kept)).unwrap();
        assert_eq!(keep(&level), "one;\ntwo;\nthree;\n");
        assert_eq!(keep(&[level[0], level[2]]), "one;\nthree;\n");
        assert_eq!(keep(&[level[1]]), "two;\n");
        assert_eq!(keep(&[]), "");
    }
}
