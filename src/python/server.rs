//! The project's Python, kept running to read and merge source files.

use std::io;

use crate::json::Value;
use crate::outline::{Edit, Facts, Import, Language, Outline, Pass};
use crate::runner::Session;

pub struct Server {
    session: Session,
}

/// A file to merge: its name, its text and the imports that name one of the
/// other files.
pub struct Part<'a> {
    pub name: &'a str,
    pub text: &'a str,
    pub local: Vec<&'a str>,
}

impl Server {
    pub(super) fn new(session: Session) -> Self {
        Self { session }
    }

    /// The pieces of a file, or why it cannot be read.
    pub fn outline(&mut self, text: &[u8]) -> io::Result<Result<Outline, String>> {
        let Ok(text) = std::str::from_utf8(text) else {
            return Ok(Err("it is not UTF-8".to_owned()));
        };
        let request = object([("task", string("outline")), ("text", string(text))]);
        Ok(self.ask(&request)?.and_then(|answer| {
            read_outline(&answer).ok_or_else(|| "its outline was unexpected".to_owned())
        }))
    }

    /// One file from several, each after the files it imports. `None` if the
    /// code uses them in a way that needs separate files.
    pub fn merge(&mut self, parts: &[Part]) -> io::Result<Option<String>> {
        let files = parts
            .iter()
            .map(|part| {
                let local = part.local.iter().map(|name| string(name)).collect();
                Value::Array(vec![
                    string(part.name),
                    string(part.text),
                    Value::Array(local),
                ])
            })
            .collect();
        let request = object([("task", string("merge")), ("files", Value::Array(files))]);
        let answer = self.ask(&request)?.ok();
        Ok(answer.and_then(|text| text.as_str().map(str::to_owned)))
    }

    /// The file with only one of its tests, and what that test uses. `None` if
    /// the test cannot be found in it.
    pub fn isolate(&mut self, text: &[u8], test: &str) -> io::Result<Option<String>> {
        let Ok(text) = std::str::from_utf8(text) else {
            return Ok(None);
        };
        let request = object([
            ("task", string("isolate")),
            ("text", string(text)),
            ("test", string(test)),
        ]);
        let answer = self.ask(&request)?.ok();
        Ok(answer.and_then(|text| text.as_str().map(str::to_owned)))
    }

    fn ask(&mut self, request: &Value) -> io::Result<Result<Value, String>> {
        // One line: `write` only breaks lines between members.
        let line = request.write("").replace('\n', "");
        Ok(match self.session.request(&line)? {
            Ok((0, answer)) => Value::parse(answer.trim_end()),
            Ok((_, reason)) | Err(reason) => Err(reason.trim_end().to_owned()),
        })
    }
}

fn string(text: &str) -> Value {
    Value::String(text.to_owned())
}

fn object<const N: usize>(members: [(&str, Value); N]) -> Value {
    Value::Object(
        members
            .into_iter()
            .map(|(name, value)| (name.to_owned(), value))
            .collect(),
    )
}

fn number(value: &Value) -> Option<usize> {
    match value {
        Value::Number(text) => text.parse().ok(),
        _ => None,
    }
}

fn read_outline(answer: &Value) -> Option<Outline> {
    let mut outline = Outline {
        language: Language::Python,
        ..Outline::default()
    };
    for edit in answer.get("edits")?.items() {
        let [pass, depth, start, end] = edit.items() else {
            return None;
        };
        outline.edits.push(Edit {
            pass: Pass::parse(pass.as_str()?)?,
            depth: number(depth)?,
            start: number(start)?,
            end: number(end)?,
        });
    }
    for block in answer.get("blocks")?.items() {
        let statements = block.items().iter().map(|range| match range.items() {
            [start, end] => Some((number(start)?, number(end)?)),
            _ => None,
        });
        outline.blocks.push(statements.collect::<Option<_>>()?);
    }
    for import in answer.get("imports")?.items() {
        let [start, end, specifier] = import.items() else {
            return None;
        };
        outline.imports.push(Import {
            start: number(start)?,
            end: number(end)?,
            specifier: specifier.as_str()?.to_owned(),
        });
    }
    let facts = answer.get("facts")?;
    let names = |key: &str| -> Option<_> {
        let names = facts.get(key)?.items().iter();
        names.map(|name| name.as_str().map(str::to_owned)).collect()
    };
    let counts = |key: &str| -> Option<_> {
        let members = facts.get(key)?.members().iter();
        members
            .map(|(name, count)| Some((name.clone(), number(count)?)))
            .collect()
    };
    outline.facts = Facts {
        returning: names("returning")?,
        silent: names("silent")?,
        fields: names("fields")?,
        read: names("read")?,
        calls: counts("calls")?,
        parameters: counts("parameters")?,
        ..Facts::default()
    };
    Some(outline)
}
