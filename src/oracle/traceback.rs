//! Recognize the same uncaught Python error after the code has moved.
//!
//! ```text
//! Traceback (most recent call last):
//!   File "/app/main.py", line 9, in <module>
//!     print(total(order))
//!   File "/app/cart.py", line 3, in total
//!     return order["price"] * order["quantity"]
//! KeyError: 'quantity'
//! ```
//!
//! As for JavaScript, the error and the function that raised it must stay
//! the same, and the file and line may change.

use super::command::without_positions;
use super::failure::Failure;

const HEADER: &str = "Traceback (most recent call last):";

/// The last uncaught error in the output, or `None` if Python printed none.
pub fn parse(stderr: &str) -> Option<Failure> {
    // Exception groups draw a margin.
    let lines: Vec<&str> = stderr
        .lines()
        .map(|line| {
            line.strip_prefix("  | ")
                .or_else(|| line.strip_prefix("  + Exception Group "))
                .unwrap_or(line)
        })
        .collect();
    let start = lines
        .iter()
        .enumerate()
        .rev()
        .find(|(i, line)| {
            // Errors during shutdown come after the one that matters.
            **line == HEADER && !(*i > 0 && lines[i - 1].starts_with("Exception ignored"))
        })
        .map(|(i, _)| i + 1)
        // A file that cannot be parsed is reported without the header.
        .or_else(|| lines.iter().position(|line| frame(line).is_some()))?;
    let block = &lines[start..];
    let end = block
        .iter()
        .position(|line| !line.is_empty() && !line.starts_with(' '))?;
    let frames: Vec<Frame> = block[..end].iter().filter_map(|line| frame(line)).collect();
    // Messages can take several lines.
    let message = block[end..]
        .iter()
        .take_while(|line| {
            !line.trim().is_empty()
                && !line.starts_with("  +")
                && !line.starts_with("Exception ignored")
                && **line != HEADER
        })
        .copied()
        .collect::<Vec<_>>()
        .join("\n");
    let last = frames.last();
    let own = frames.iter().rev().find(|frame| frame.is_project());
    let mut text = message.clone();
    // Where the project's code was, and the function that raised the error.
    let library = last.filter(|last| own.is_none_or(|own| own != *last));
    for frame in own.into_iter().chain(library) {
        text.push_str(&format!("\n    {}", short(frame.line)));
    }
    Some(Failure {
        label: label(&message),
        file: own.map(|frame| frame.file.clone()),
        text,
        key: key(&message, last.map_or("", |frame| frame.function)),
    })
}

/// A line that names a file, without the folder Python is installed in. That
/// says nothing about the bug, and often holds a person's name.
pub fn short(line: &str) -> String {
    let start = line.find('"').map_or(0, |quote| quote + 1);
    let path = line[start..].replace('\\', "/").to_lowercase();
    if !path.starts_with('/') && !path.contains(":/") {
        return line.to_owned();
    }
    let after = |folder: &str| path.find(folder).map(|at| at + folder.len());
    let inside = path
        .find("site-packages/")
        .or_else(|| {
            let version = after("/lib/python3.")?;
            Some(version + path[version..].find('/')? + 1)
        })
        .or_else(|| after("/lib/"));
    match inside {
        // Lowercase text can have another length.
        Some(at) if line.is_char_boundary(start + at) && path.len() == line.len() - start => {
            format!("{}{}", &line[..start], &line[start + at..])
        }
        _ => line.to_owned(),
    }
}

/// What must stay the same about a Python error.
pub fn key(message: &str, function: &str) -> String {
    let (name, rest) = split(message);
    // The module changes when a class moves to another file.
    let name = name.rsplit('.').next().unwrap_or(name);
    let message = without_addresses(&without_positions(&format!("{name}{rest}")));
    format!("{}\u{1f}{function}", without_lines(&message))
}

/// The name of the error's class, without its module.
pub fn label(message: &str) -> String {
    split(message)
        .0
        .rsplit('.')
        .next()
        .unwrap_or("Error")
        .to_owned()
}

fn split(message: &str) -> (&str, &str) {
    message.split_at(message.find([':', '\n']).unwrap_or(message.len()))
}

#[derive(PartialEq)]
struct Frame<'a> {
    line: &'a str,
    file: String,
    function: &'a str,
}

impl Frame<'_> {
    /// Paths in the copy are relative by now.
    fn is_project(&self) -> bool {
        !self.file.starts_with(['/', '<'])
            && !self.file.contains(":/")
            && !self.file.contains("site-packages/")
    }
}

/// `File "cart.py", line 3, in total`. Errors in the syntax name no function.
fn frame(line: &str) -> Option<Frame<'_>> {
    let line = line.strip_prefix("  ")?.trim_end();
    let (file, rest) = line.strip_prefix("File \"")?.split_once("\", line ")?;
    Some(Frame {
        line,
        file: file.replace('\\', "/"),
        function: rest
            .split_once(", in ")
            .map_or("", |(_, function)| function),
    })
}

/// `<Cart object at 0x7f1c>` is different on every run.
pub fn without_addresses(text: &str) -> String {
    let mut parts = text.split(" at 0x");
    let mut result = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        result.push_str(part.trim_start_matches(|c: char| c.is_ascii_hexdigit()));
    }
    result
}

/// `(cart.py, line 3)` without the number.
fn without_lines(text: &str) -> String {
    let mut parts = text.split(", line ");
    let mut result = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        result.push_str(part.trim_start_matches(|c: char| c.is_ascii_digit()));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const CRASH: &str = "Traceback (most recent call last):
  File \"main.py\", line 9, in <module>
    main()
    ~~~~^^
  File \"shop\\cart.py\", line 3, in total
    return order[\"quantity\"]
KeyError: 'quantity'
";

    #[test]
    fn keeps_the_error_and_the_raising_function() {
        let failure = parse(CRASH).unwrap();
        assert_eq!(failure.label, "KeyError");
        assert_eq!(failure.file.as_deref(), Some("shop/cart.py"));
        assert_eq!(
            failure.text,
            "KeyError: 'quantity'\n    File \"shop\\cart.py\", line 3, in total"
        );
        let moved = CRASH.replace("shop\\cart.py\", line 3", "main.py\", line 40");
        assert!(parse(&moved).unwrap().same(&failure));
        for other in [
            CRASH.replace("in total", "in price"),
            CRASH.replace("'quantity'\n", "'x'\n"),
        ] {
            assert!(!parse(&other).unwrap().same(&failure));
        }
        assert!(parse("Error: no\n    at f (a.js:1:2)\n").is_none());
    }

    #[test]
    fn reads_the_error_that_ended_the_program() {
        let chained = format!(
            "{CRASH}\nDuring handling of the above exception, another exception occurred:\n\n\
             Traceback (most recent call last):\n  File \"main.py\", line 4, in run\n    x\n\
             shop.errors.EmptyCart: no items\nsecond line\n\n\
             Exception ignored in: <module 'threading'>\n{CRASH}"
        );
        let failure = parse(&chained).unwrap();
        assert_eq!(failure.label, "EmptyCart");
        assert!(
            failure
                .text
                .starts_with("shop.errors.EmptyCart: no items\nsecond line\n    File")
        );
        // In the main file, Python prints the class without a module.
        let merged = chained.replace("shop.errors.", "");
        assert!(parse(&merged).unwrap().same(&failure));
    }

    #[test]
    fn names_the_project_code_behind_an_error_in_a_library() {
        let text = "Traceback (most recent call last):
  File \"main.py\", line 2, in load
    json.loads(text)
  File \"/usr/lib/python3.12/json/decoder.py\", line 355, in raw_decode
    raise JSONDecodeError(\"Expecting value\", s, err.value) from None
json.decoder.JSONDecodeError: Expecting value: line 1 column 1 (char 0)
";
        let failure = parse(text).unwrap();
        assert_eq!(failure.file.as_deref(), Some("main.py"));
        assert_eq!(failure.text.lines().count(), 3);
        assert!(failure.key.ends_with("raw_decode"));
        assert!(
            failure
                .text
                .ends_with("\n    File \"json/decoder.py\", line 355, in raw_decode")
        );
        assert_eq!(
            short(r#"File "C:\Users\Ada\Lib\json\decoder.py", line 3"#),
            r#"File "json\decoder.py", line 3"#
        );
        assert_eq!(
            short("File \"/home/ada/v/lib/python3.12/site-packages/a/b.py\", line 3"),
            "File \"site-packages/a/b.py\", line 3"
        );
        let own = "File \"src/lib/a.py\", line 3";
        assert_eq!(short(own), own);
    }

    #[test]
    fn reads_syntax_errors_and_ignores_addresses() {
        let text =
            "  File \"main.py\", line 3\n    def f(:\n          ^\nSyntaxError: invalid syntax\n";
        assert_eq!(parse(text).unwrap().label, "SyntaxError");
        assert_eq!(
            key("ValueError: <Cart at 0x7f1c> (cart.py, line 3)", "f"),
            "ValueError: <Cart> (cart.py)\u{1f}f"
        );
    }
}
