//! Recognize the same TypeScript error after the code around it has moved.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Project-relative path with forward slashes. Configuration errors have none.
    pub file: Option<String>,
    pub line: u32,
    pub column: u32,
    /// For example `TS2322`.
    pub code: String,
    /// The headline plus any indented explanation lines below it.
    pub message: String,
}

impl Diagnostic {
    /// Parse one line of `tsc --pretty false` output.
    pub fn parse(line: &str) -> Option<Self> {
        let line = line.trim_end();
        let (location, rest) = match line.strip_prefix("error ") {
            Some(rest) => (None, rest),
            None => {
                let (head, rest) = line.split_once(": error ")?;
                let (file, position) = head.strip_suffix(')')?.rsplit_once('(')?;
                let (line, column) = position.split_once(',')?;
                let position = (line.parse().ok()?, column.parse().ok()?);
                (Some((normalize_path(file), position)), rest)
            }
        };
        let (code, message) = rest.split_once(": ")?;
        let digits = code.strip_prefix("TS")?;
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let (file, (line, column)) = match location {
            Some((file, position)) => (Some(file), position),
            None => (None, (0, 0)),
        };
        Some(Self {
            file,
            line,
            column,
            code: code.to_owned(),
            message: message.to_owned(),
        })
    }

    /// The same code and message in the same file. Positions may differ.
    pub fn same_error(&self, other: &Self) -> bool {
        self.code == other.code && self.file == other.file && self.message == other.message
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(file) = &self.file {
            write!(f, "{file}({},{}): ", self.line, self.column)?;
        }
        write!(f, "error {}: {}", self.code, self.message)
    }
}

/// Parse complete compiler output. An unrecognized line is returned as the
/// error because it may mean the compiler crashed partway through its report.
pub fn parse_output(output: &str) -> Result<Vec<Diagnostic>, String> {
    let mut found: Vec<Diagnostic> = Vec::new();
    for line in output.lines().filter(|line| !line.trim().is_empty()) {
        if line.starts_with(char::is_whitespace) {
            let last = found.last_mut().ok_or_else(|| line.to_owned())?;
            last.message.push('\n');
            last.message.push_str(line.trim_end());
        } else {
            found.push(Diagnostic::parse(line).ok_or_else(|| line.to_owned())?);
        }
    }
    Ok(found)
}

/// A package is the same file wherever it is installed, so drop what precedes it.
fn normalize_path(path: &str) -> String {
    let path = path.replace('\\', "/");
    match path.rfind("node_modules/") {
        Some(start) => path[start..].to_owned(),
        None => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGINAL: &str =
        "src/cart.ts(18,7): error TS2322: Type 'string' is not assignable to type 'number'.";

    fn matches_original(line: &str) -> bool {
        let original = Diagnostic::parse(ORIGINAL).unwrap();
        original.same_error(&Diagnostic::parse(line).unwrap())
    }

    #[test]
    fn accepts_a_shifted_position() {
        assert!(matches_original(
            "src/cart.ts(3,7): error TS2322: Type 'string' is not assignable to type 'number'."
        ));
    }

    #[test]
    fn rejects_a_different_code_message_or_file() {
        for line in [
            "src/cart.ts(3,7): error TS2304: Cannot find name 'cart'.",
            "src/cart.ts(18,7): error TS2304: Type 'string' is not assignable to type 'number'.",
            "src/cart.ts(18,7): error TS2322: Type 'string' is not assignable to type 'boolean'.",
            "src/other.ts(18,7): error TS2322: Type 'string' is not assignable to type 'number'.",
        ] {
            assert!(!matches_original(line), "{line}");
        }
    }

    #[test]
    fn parses_every_field_and_prints_it_back() {
        let found = Diagnostic::parse(ORIGINAL).unwrap();
        assert_eq!(found.file.as_deref(), Some("src/cart.ts"));
        assert_eq!((found.line, found.column), (18, 7));
        assert_eq!(found.code, "TS2322");
        assert_eq!(found.to_string(), ORIGINAL);
    }

    #[test]
    fn parses_unusual_paths_and_errors_without_a_file() {
        let route = Diagnostic::parse(r"app\(shop)\a.ts(1,2): error TS1: x").unwrap();
        assert_eq!(route.file.as_deref(), Some("app/(shop)/a.ts"));
        let package = Diagnostic::parse("../../p/node_modules/a/i.d.ts(1,2): error TS1: x");
        assert_eq!(
            package.unwrap().file.as_deref(),
            Some("node_modules/a/i.d.ts")
        );
        let global = Diagnostic::parse("error TS18003: No inputs were found.").unwrap();
        assert_eq!((global.file, global.line), (None, 0));
    }

    #[test]
    fn explanations_are_part_of_the_error() {
        let report = |reason: &str| {
            parse_output(&format!(
                "a.ts(1,1): error TS2322: No.\r\n  {reason}\r\nb.ts(1,1): error TS1: x\r\n"
            ))
            .unwrap()
        };
        let first = report("Property 'a' is missing.");
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].message, "No.\n  Property 'a' is missing.");
        assert!(!first[0].same_error(&report("Property 'b' is missing.")[0]));
    }

    #[test]
    fn unexpected_output_is_not_ignored() {
        assert_eq!(parse_output(""), Ok(vec![]));
        let crash = format!("{ORIGINAL}\nTypeError: compiler bug\n    at check (tsc.js:1:1)");
        assert_eq!(
            parse_output(&crash),
            Err("TypeError: compiler bug".to_owned())
        );
    }
}
