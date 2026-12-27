//! Outline code without a parser, from its lines and brackets.
//!
//! Each line is a piece. Lines from an opening bracket to its closing one
//! form a larger piece, with the lines inside one level deeper, so a whole
//! `if` block or function can go at once. Blocks that follow `)` or `=>`
//! can also have their body replaced, like the parser's bodies.
//!
//! Strings, template literals and comments are skipped. Regular expressions
//! are not recognized, so a bracket inside one can confuse the pairing; the
//! search only keeps results that still fail, so that costs time, not
//! correctness.

use super::outline::{Edit, Import, Outline, Pass, relative_import};

/// A bracket and the one that closes it.
#[derive(Clone, Copy)]
struct Pair {
    open: usize,
    close: usize,
    open_line: usize,
    close_line: usize,
    /// A `{` that follows `)` or `=>`, such as a function body.
    body: bool,
}

pub(super) fn outline(text: &[u8]) -> Outline {
    let lines = line_spans(text);
    let pairs = pairs(text, &lines);
    let mut outline = Outline::default();
    let mut ranges: Vec<(usize, usize)> = pairs
        .iter()
        .filter(|p| p.open_line < p.close_line)
        .map(|p| (p.open_line, p.close_line))
        .collect();
    ranges = join_overlapping(ranges);
    statements(&lines, &ranges, (0, lines.len()), 0, &mut outline.edits);
    bodies(text, &pairs, &mut outline.edits);
    for &(start, end) in &lines {
        if let Some(specifier) = relative_import(&String::from_utf8_lossy(&text[start..end])) {
            outline.imports.push(Import {
                start,
                end,
                specifier,
            });
        }
    }
    outline
}

/// The byte range of each line, with its line break.
fn line_spans(text: &[u8]) -> Vec<(usize, usize)> {
    let mut start = 0;
    text.split_inclusive(|&byte| byte == b'\n')
        .map(|line| {
            let span = (start, start + line.len());
            start = span.1;
            span
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Opener {
    Bracket(u8),
    /// `${` inside a template literal.
    Substitution,
}

fn pairs(text: &[u8], lines: &[(usize, usize)]) -> Vec<Pair> {
    let line_of = |at: usize| lines.partition_point(|&(_, end)| end <= at);
    let mut found = Vec::new();
    let mut open: Vec<(Opener, usize)> = Vec::new();
    let mut i = 0;
    let mut in_template = false;
    while i < text.len() {
        let byte = text[i];
        let next = text.get(i + 1).copied();
        if in_template {
            match (byte, next) {
                (b'\\', _) => i += 1,
                (b'`', _) => in_template = false,
                (b'$', Some(b'{')) => {
                    open.push((Opener::Substitution, i));
                    in_template = false;
                    i += 1;
                }
                _ => {}
            }
            i += 1;
            continue;
        }
        match (byte, next) {
            (b'/', Some(b'/')) => i = find(text, i, b"\n").unwrap_or(text.len()),
            (b'/', Some(b'*')) => i = find(text, i + 2, b"*/").map_or(text.len(), |at| at + 1),
            (b'"' | b'\'', _) => i = string_end(text, i),
            (b'`', _) => in_template = true,
            (b'{' | b'(' | b'[', _) => open.push((Opener::Bracket(byte), i)),
            (b'}', _) if open.last().is_some_and(|(o, _)| *o == Opener::Substitution) => {
                open.pop();
                in_template = true;
            }
            (b'}' | b')' | b']', _) => {
                let wanted = match byte {
                    b'}' => b'{',
                    b')' => b'(',
                    _ => b'[',
                };
                if open
                    .last()
                    .is_some_and(|(o, _)| *o == Opener::Bracket(wanted))
                {
                    let (_, at) = open.pop().expect("just checked");
                    found.push(Pair {
                        open: at,
                        close: i,
                        open_line: line_of(at),
                        close_line: line_of(i),
                        body: wanted == b'{' && follows_signature(text, at),
                    });
                }
            }
            _ => {}
        }
        i += 1;
    }
    found
}

fn find(text: &[u8], from: usize, needle: &[u8]) -> Option<usize> {
    text.get(from..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|at| from + at)
}

/// The position of the quote that closes the string starting at `start`.
/// Strings end at a line break if the quote is missing.
fn string_end(text: &[u8], start: usize) -> usize {
    let quote = text[start];
    let mut i = start + 1;
    while i < text.len() && text[i] != quote && text[i] != b'\n' {
        i += if text[i] == b'\\' { 2 } else { 1 };
    }
    i.min(text.len())
}

/// Whether the `{` at `at` starts a function or statement body: it follows
/// `)` or `=>`, and is not the body of a `switch`.
fn follows_signature(text: &[u8], at: usize) -> bool {
    let line_start = text[..at]
        .iter()
        .rposition(|&b| b == b'\n')
        .map_or(0, |i| i + 1);
    let before = text[line_start..at].trim_ascii_end();
    (before.ends_with(b")") || before.ends_with(b"=>"))
        && !String::from_utf8_lossy(before).contains("switch")
}

/// Line ranges that share a line become one, such as an `if` block and the
/// `else` block that starts on its last line.
fn join_overlapping(mut ranges: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    loop {
        ranges.sort_unstable();
        ranges.dedup();
        let mut joined = false;
        let mut result: Vec<(usize, usize)> = Vec::new();
        // Positions in `result` of the ranges that reach the current line,
        // innermost last. A range nested in an `if` block ends before its
        // `else` starts, so it must not hide the `if` block.
        let mut open: Vec<usize> = Vec::new();
        for (start, end) in ranges.iter().copied() {
            while open.last().is_some_and(|&i| result[i].1 < start) {
                open.pop();
            }
            match open.last().map(|&i| &mut result[i]) {
                // Overlapping without one containing the other.
                Some(last) if start > last.0 && end > last.1 => {
                    last.1 = end;
                    joined = true;
                }
                _ => {
                    open.push(result.len());
                    result.push((start, end));
                }
            }
        }
        if !joined {
            return result;
        }
        ranges = result;
    }
}

/// Pieces for the lines in `within` (start inclusive, end exclusive): the
/// largest bracket ranges and the lines outside them. Then the lines inside
/// each range, one level deeper.
fn statements(
    lines: &[(usize, usize)],
    ranges: &[(usize, usize)],
    within: (usize, usize),
    depth: usize,
    edits: &mut Vec<Edit>,
) {
    let inside: Vec<(usize, usize)> = ranges
        .iter()
        .copied()
        .filter(|&(start, end)| start >= within.0 && end < within.1)
        .collect();
    let mut line = within.0;
    while line < within.1 {
        let range = inside.iter().copied().find(|&(start, _)| start == line);
        let last = range.map_or(line, |(_, end)| end);
        edits.push(Edit {
            pass: Pass::Statement,
            depth,
            start: lines[line].0,
            end: lines[last].1,
        });
        if range.is_some() {
            statements(lines, &inside, (line + 1, last), depth + 1, edits);
        }
        line = last + 1;
    }
}

/// Replace multi-line bodies, from the space before `{` to the `}`.
fn bodies(text: &[u8], pairs: &[Pair], edits: &mut Vec<Edit>) {
    let bodies: Vec<&Pair> = pairs
        .iter()
        .filter(|p| p.body && p.open_line < p.close_line)
        .collect();
    for body in &bodies {
        let depth = bodies
            .iter()
            .filter(|outer| outer.open < body.open && body.close < outer.close)
            .count();
        let spaces = text[..body.open]
            .iter()
            .rev()
            .take_while(|&&b| b == b' ' || b == b'\t')
            .count();
        edits.push(Edit {
            pass: Pass::Body,
            depth,
            start: body.open - spaces,
            end: body.close + 1,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pieces(text: &str, pass: Pass) -> Vec<(usize, String)> {
        outline(text.as_bytes())
            .edits
            .iter()
            .filter(|e| e.pass == pass)
            .map(|e| (e.depth, text[e.start..e.end].trim_end().to_owned()))
            .collect()
    }

    #[test]
    fn blocks_are_pieces_with_their_lines_inside() {
        let text = "import { a } from './a.js';\n\
                    function f(x) {\n  if (x) {\n    a();\n  } else {\n    b(\"}\");\n  }\n}\n\
                    const s = `${x}{`;\n";
        let statements = pieces(text, Pass::Statement);
        assert_eq!(statements[0], (0, "import { a } from './a.js';".to_owned()));
        assert!(statements[1].1.starts_with("function f(x) {") && statements[1].1.ends_with('}'));
        // The `if` and `else` blocks are one piece, since they share a line.
        assert!(statements[2].0 == 1 && statements[2].1.ends_with("  }"));
        assert!(statements.contains(&(2, "    a();".to_owned())));
        assert!(statements.contains(&(2, "  } else {".to_owned())));
        assert_eq!(
            statements.last().unwrap(),
            &(0, "const s = `${x}{`;".to_owned())
        );
        assert_eq!(outline(text.as_bytes()).imports[0].specifier, "./a.js");
    }

    #[test]
    fn an_if_block_with_a_block_inside_joins_its_else() {
        let text = "if (a) {\n  if (b) {\n    x();\n  }\n} else {\n  y();\n}\nz();\n";
        let statements = pieces(text, Pass::Statement);
        assert_eq!(
            statements[0],
            (0, text[..text.find("\nz();").unwrap()].to_owned())
        );
        assert_eq!(statements.last().unwrap(), &(0, "z();".to_owned()));
        assert!(statements.contains(&(1, "  if (b) {\n    x();\n  }".to_owned())));
        assert!(statements.contains(&(1, "} else {".to_owned())));
        assert_eq!(
            join_overlapping(vec![(0, 4), (1, 3), (4, 6)]),
            [(0, 6), (1, 3)]
        );
    }

    #[test]
    fn bodies_follow_a_parameter_list_or_an_arrow() {
        let text = "const g = () => {\n  return 1;\n};\nswitch (k) {\n  case 1:\n}\nconst o = {\n  a: 1,\n};\n";
        let bodies = pieces(text, Pass::Body);
        assert_eq!(bodies, [(0, " {\n  return 1;\n}".to_owned())]);
        let edit = outline(text.as_bytes())
            .edits
            .into_iter()
            .find(|e| e.pass == Pass::Body);
        assert_eq!(&text[edit.unwrap().start..][..2], " {");
    }
}
