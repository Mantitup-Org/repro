//! Outline Python code that does not parse, from its indentation.
//!
//! Each line is a piece. A line and the deeper lines after it form a larger
//! piece, so a whole function can go at once.

use crate::outline::{Edit, Language, Outline, Pass};

pub fn outline(text: &[u8]) -> Outline {
    // The range and the indentation of each line. Blank lines and comments
    // belong to the line before them.
    let mut lines: Vec<(usize, usize, usize)> = Vec::new();
    let mut start = 0;
    for line in text.split_inclusive(|&byte| byte == b'\n') {
        let end = start + line.len();
        let code = line.trim_ascii_start();
        match lines.last_mut() {
            Some(last) if code.is_empty() || code.starts_with(b"#") => last.1 = end,
            _ => lines.push((start, end, line.len() - code.len())),
        }
        start = end;
    }
    let mut edits = Vec::new();
    // The indentation of the lines this one is inside.
    let mut open: Vec<usize> = Vec::new();
    for (i, &(start, end, indent)) in lines.iter().enumerate() {
        while open.last().is_some_and(|&outer| outer >= indent) {
            open.pop();
        }
        let end = lines[i + 1..]
            .iter()
            .take_while(|(_, _, inner)| *inner > indent)
            .last()
            .map_or(end, |(_, end, _)| *end);
        edits.push(Edit {
            pass: Pass::Statement,
            depth: open.len(),
            start,
            end,
        });
        open.push(indent);
    }
    Outline {
        language: Language::Python,
        edits,
        ..Outline::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_holds_the_deeper_lines_after_it() {
        let text = "import a\n\ndef f(:\n    # why\n    if x:\n        y()\n    z()\nf()\n";
        let pieces: Vec<(usize, &str)> = outline(text.as_bytes())
            .edits
            .iter()
            .map(|e| (e.depth, &text[e.start..e.end]))
            .collect();
        assert_eq!(
            pieces,
            [
                (0, "import a\n\n"),
                (0, "def f(:\n    # why\n    if x:\n        y()\n    z()\n"),
                (1, "    if x:\n        y()\n"),
                (2, "        y()\n"),
                (1, "    z()\n"),
                (0, "f()\n"),
            ]
        );
    }
}
