//! The pieces of one file that a search may remove or replace.
//!
//! The parser that finds them depends on the language: the project's own
//! TypeScript for TypeScript and JavaScript, and its own Python for Python.

use std::collections::{BTreeMap, BTreeSet};

/// Kinds of simplification, tried in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pass {
    /// Replace a function body with one that only throws.
    Body,
    /// Remove a statement, class member or type member.
    Statement,
    /// Remove a JSX child or attribute.
    Jsx,
    /// Remove an item from a comma-separated list: a parameter, argument,
    /// array element, object property, named import, enum member and so on.
    List,
}

impl Pass {
    pub const ALL: [Pass; 4] = [Pass::Body, Pass::Statement, Pass::Jsx, Pass::List];

    pub fn parse(name: &str) -> Option<Self> {
        match name {
            "body" => Some(Pass::Body),
            "statement" => Some(Pass::Statement),
            "jsx" => Some(Pass::Jsx),
            "list" => Some(Pass::List),
            _ => None,
        }
    }
}

/// A piece of source code, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Edit {
    pub pass: Pass,
    /// How many pieces of the same pass contain this one.
    pub depth: usize,
    pub start: usize,
    pub end: usize,
}

/// An import or export declaration with a relative module name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Import {
    pub start: usize,
    pub end: usize,
    pub specifier: String,
}

/// What code sets, reads, returns and passes. `shrink::hollow` compares it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// The names of blocks that return a value.
    pub returning: BTreeSet<String>,
    /// Blocks that neither return a value nor throw.
    pub silent: BTreeSet<String>,
    pub fields: BTreeSet<String>,
    pub read: BTreeSet<String>,
    /// Declared without a value, as in `let total;`.
    pub declared: BTreeSet<String>,
    pub assigned: BTreeSet<String>,
    /// The fewest arguments any call of this name passes. In Python, the
    /// function it is called from and a space come before the name.
    pub calls: BTreeMap<String, usize>,
    /// How many a function of this name takes.
    pub parameters: BTreeMap<String, usize>,
}

impl Facts {
    /// Add what another file does.
    pub fn add(&mut self, other: Facts) {
        self.returning.extend(other.returning);
        self.silent.extend(other.silent);
        self.fields.extend(other.fields);
        self.read.extend(other.read);
        self.declared.extend(other.declared);
        self.assigned.extend(other.assigned);
        self.parameters.extend(other.parameters);
        for (name, count) in other.calls {
            self.call(&name, count);
        }
    }

    /// Count a call of `name` with `count` arguments.
    pub fn call(&mut self, name: &str, count: usize) {
        let fewest = self.calls.entry(name.to_owned()).or_insert(count);
        *fewest = count.min(*fewest);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// TypeScript, JavaScript, and text such as pages and styles.
    #[default]
    Script,
    Python,
}

impl Language {
    /// The language of a code file, by its name.
    pub fn of(name: &str) -> Option<Self> {
        match name.rsplit('.').next().unwrap_or_default() {
            "ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => Some(Self::Script),
            "py" => Some(Self::Python),
            _ => None,
        }
    }

    /// What a function body is replaced with.
    pub fn stub(self) -> &'static [u8] {
        match self {
            // `never` fits every return type, and the parameters stay.
            Self::Script => b" { throw 0; }",
            Self::Python => b" raise NotImplementedError",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outline {
    pub language: Language,
    pub edits: Vec<Edit>,
    pub imports: Vec<Import>,
    /// The start and end of the statements in each block that needs at least
    /// one. Python has no empty blocks.
    pub blocks: Vec<Vec<(usize, usize)>>,
    /// Found only by the Python parser.
    pub facts: Facts,
}

impl Outline {
    /// Without a parser: lines, and blocks of lines between brackets.
    /// Relative imports are found by their usual spelling.
    pub fn lines(text: &[u8]) -> Self {
        crate::typescript::outline_lines(text)
    }

    /// Read the helper's lines: `pass depth start end` or
    /// `import start end specifier`.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut outline = Self::default();
        for line in text.lines() {
            let unexpected = || format!("Unexpected outline: {line}");
            let mut fields = line.splitn(4, ' ');
            let kind = fields.next().unwrap_or_default();
            let mut number = || -> Result<usize, String> {
                fields
                    .next()
                    .and_then(|n| n.parse().ok())
                    .ok_or_else(unexpected)
            };
            if kind == "import" {
                let (start, end) = (number()?, number()?);
                let specifier = fields.next().ok_or_else(unexpected)?.to_owned();
                outline.imports.push(Import {
                    start,
                    end,
                    specifier,
                });
            } else {
                let pass = Pass::parse(kind).ok_or_else(unexpected)?;
                let (depth, start, end) = (number()?, number()?, number()?);
                if fields.next().is_some() || start > end {
                    return Err(unexpected());
                }
                outline.edits.push(Edit {
                    pass,
                    depth,
                    start,
                    end,
                });
            }
        }
        Ok(outline)
    }
}

/// `./cart` from `import { x } from "./cart"`, `export * from './cart'`,
/// `import "./cart"` or `require("./cart")`.
pub fn relative_import(line: &str) -> Option<String> {
    let trimmed = line.trim_start();
    let after = if trimmed.starts_with("import ") || trimmed.starts_with("export ") {
        match trimmed.rfind(" from ") {
            Some(at) => &trimmed[at + 6..],
            None => trimmed.strip_prefix("import ")?,
        }
    } else {
        &trimmed[trimmed.find("require(")? + 8..]
    };
    let after = after.trim_start();
    let quote = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
    let specifier = &after[1..1 + after[1..].find(quote)?];
    (specifier.starts_with("./") || specifier.starts_with("../")).then(|| specifier.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn without_a_parser_works_line_by_line() {
        let text =
            b"import { a } from './a.js';\nconst b = require(\"../b\");\nimport 'pkg';\nx();";
        let outline = Outline::lines(text);
        assert_eq!(outline.edits.len(), 4);
        assert_eq!(
            (outline.edits[3].start, outline.edits[3].end),
            (text.len() - 4, text.len())
        );
        let names: Vec<&str> = outline
            .imports
            .iter()
            .map(|i| i.specifier.as_str())
            .collect();
        assert_eq!(names, ["./a.js", "../b"]);
    }

    #[test]
    fn reads_pieces_and_imports() {
        let outline = Outline::parse("body 1 4 9\nimport 0 29 ./dep.js\n").unwrap();
        assert_eq!(
            outline.edits,
            [Edit {
                pass: Pass::Body,
                depth: 1,
                start: 4,
                end: 9
            }]
        );
        assert_eq!(outline.imports[0].specifier, "./dep.js");
        assert!(Outline::parse("body 1 9 4").is_err());
        assert!(Outline::parse("shape 0 1 2").is_err());
        assert!(Outline::parse("list 0 1").is_err());
    }
}
