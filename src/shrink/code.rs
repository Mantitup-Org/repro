//! Simplify the code inside one file, one kind of change at a time.

use std::io;
use std::sync::Arc;

use super::Trials;
use crate::outline::{Edit, Language, Outline, Pass};
use crate::project::Files;
use crate::reduce_batched;

/// Code that a parser can outline.
pub fn is_code(name: &str) -> bool {
    Language::of(name).is_some()
}

/// Other text files whose lines can be removed, such as pages and styles.
const TEXT: &[&str] = &[
    "html", "htm", "css", "scss", "sass", "less", "vue", "svelte", "astro", "mdx",
];

pub fn is_text(name: &str) -> bool {
    TEXT.contains(&name.rsplit('.').next().unwrap_or_default())
}

/// Code that only takes part through imports. Declaration files can also
/// declare global names.
pub fn is_module(name: &str) -> bool {
    is_code(name)
        && ![".d.ts", ".d.mts", ".d.cts"]
            .iter()
            .any(|ext| name.ends_with(ext))
}

/// Bodies first, because replacing one removes many statements at once.
/// Then statements, JSX, and the items of lists.
pub fn simplify(trials: &mut Trials, mut best: Files, name: &str) -> io::Result<Files> {
    if !is_code(name) && !is_text(name) {
        return Ok(best);
    }
    let mut outlined: Option<(Arc<[u8]>, Outline)> = None;
    for pass in Pass::ALL {
        best = run_pass(trials, best, name, pass, &mut outlined)?;
    }
    Ok(best)
}

/// Work from the outside in: the outermost pieces first, then the pieces
/// inside those that were kept. Pieces at one depth never overlap.
fn run_pass(
    trials: &mut Trials,
    mut best: Files,
    name: &str,
    pass: Pass,
    outlined: &mut Option<(Arc<[u8]>, Outline)>,
) -> io::Result<Files> {
    for depth in 0.. {
        if trials.out_of_time() {
            break;
        }
        let text = best[name].clone();
        // A pass that changed nothing leaves the last outline valid.
        if outlined.as_ref().is_none_or(|(seen, _)| *seen != text) {
            *outlined = Some((text.clone(), trials.outline(&best, name)?));
        }
        let (_, outline) = outlined.as_ref().expect("just outlined");
        let mut level: Vec<Edit> = outline
            .edits
            .iter()
            .copied()
            .filter(|edit| edit.pass == pass && edit.depth == depth)
            .collect();
        if level.is_empty() {
            break;
        }
        level.sort_by_key(|edit| edit.start);
        let candidate = |kept: &[Edit]| {
            let mut files = best.clone();
            files.insert(name.to_owned(), apply(&text, outline, &level, kept).into());
            files
        };
        let kept = reduce_batched(level.clone(), trials.width(), |batch| {
            let candidates: Vec<Files> = batch.iter().map(|kept| candidate(kept)).collect();
            trials.first_accepted(&candidates)
        })?;
        if kept.len() < level.len() {
            best = candidate(&kept);
        }
    }
    Ok(best)
}

/// Removing code leaves lines that hold only spaces, and runs of blank
/// lines. Drop those, keeping single empty lines between declarations.
pub fn tidy(text: &[u8]) -> Vec<u8> {
    let mut result: Vec<u8> = Vec::with_capacity(text.len());
    let mut previous_blank = true;
    let mut last_line = 0;
    for line in text.split_inclusive(|&byte| byte == b'\n') {
        let blank = line.trim_ascii().is_empty();
        let indented = line.iter().any(|byte| matches!(byte, b' ' | b'\t'));
        if blank && (previous_blank || indented) {
            continue;
        }
        last_line = result.len();
        result.extend_from_slice(line);
        previous_blank = blank;
    }
    if previous_blank {
        result.truncate(last_line);
    }
    result
}

/// `text` with every piece of `level` that is missing from `kept` replaced.
fn apply(text: &[u8], outline: &Outline, level: &[Edit], kept: &[Edit]) -> Vec<u8> {
    let removed = |statement: &(usize, usize)| {
        level
            .iter()
            .any(|piece| (piece.start, piece.end) == *statement && !kept.contains(piece))
    };
    // Blocks that would be empty get a `pass`.
    let emptied: Vec<usize> = outline
        .blocks
        .iter()
        .filter(|statements| statements.iter().all(removed))
        .map(|statements| statements[0].0)
        .collect();
    let mut result = Vec::with_capacity(text.len());
    let mut position = 0;
    for piece in level.iter().filter(|piece| !kept.contains(piece)) {
        if piece.start < position || piece.end > text.len() {
            continue;
        }
        result.extend_from_slice(&text[position..piece.start]);
        result.extend_from_slice(match piece.pass {
            Pass::Body => outline.language.stub(),
            Pass::Statement if emptied.contains(&piece.start) => b"pass",
            _ => b"",
        });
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

    fn edits(pass: Pass, ranges: &[(usize, usize)]) -> Vec<Edit> {
        ranges
            .iter()
            .map(|&(start, end)| Edit {
                pass,
                depth: 0,
                start,
                end,
            })
            .collect()
    }

    #[test]
    fn removes_pieces_with_their_line_breaks() {
        let text = b"one;\ntwo;\nthree;\n";
        let level = edits(Pass::Statement, &[(0, 4), (4, 9), (9, 16)]);
        let keep = |kept: &[Edit]| {
            String::from_utf8(apply(text, &Outline::default(), &level, kept)).unwrap()
        };
        assert_eq!(keep(&level), "one;\ntwo;\nthree;\n");
        assert_eq!(keep(&[level[0], level[2]]), "one;\nthree;\n");
        assert_eq!(keep(&[level[1]]), "two;\n");
        assert_eq!(keep(&[]), "");
    }

    #[test]
    fn a_python_block_is_never_empty() {
        let text = b"def f():\n    a()\n    b()\n";
        let level = edits(Pass::Statement, &[(13, 21), (21, 24)]);
        let outline = Outline {
            language: Language::Python,
            blocks: vec![vec![(13, 21), (21, 24)]],
            ..Default::default()
        };
        let keep = |kept: &[Edit]| String::from_utf8(apply(text, &outline, &level, kept)).unwrap();
        assert_eq!(keep(&level[1..]), "def f():\n    b()\n");
        assert_eq!(keep(&[]), "def f():\n    pass\n");
        let body = edits(Pass::Body, &[(8, 24)]);
        assert_eq!(
            String::from_utf8(apply(text, &outline, &body, &[])).unwrap(),
            "def f(): raise NotImplementedError\n"
        );
    }

    #[test]
    fn tidies_blank_lines() {
        let tidied = |text: &str| String::from_utf8(tidy(text.as_bytes())).unwrap();
        assert_eq!(tidied("\n\na;\n\n\n\nb;\n\n"), "a;\n\nb;\n");
        assert_eq!(tidied("<p>\n    \n  </p>\n"), "<p>\n  </p>\n");
        assert_eq!(tidied("a;\r\n\r\n\r\nb;\r\n\r\n"), "a;\r\n\r\nb;\r\n");
    }

    #[test]
    fn replaces_bodies_and_removes_list_items() {
        let text = b"function f(a, b) { return a; }";
        let body = edits(Pass::Body, &[(16, 30)]);
        let stubbed = String::from_utf8(apply(text, &Outline::default(), &body, &[])).unwrap();
        assert_eq!(stubbed, "function f(a, b) { throw 0; }");
        let list = edits(Pass::List, &[(11, 13), (13, 15)]);
        let one = String::from_utf8(apply(text, &Outline::default(), &list, &list[..1])).unwrap();
        assert_eq!(one, "function f(a,) { return a; }");
        let none = String::from_utf8(apply(text, &Outline::default(), &list, &[])).unwrap();
        assert_eq!(none, "function f() { return a; }");
    }
}
