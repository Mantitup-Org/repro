//! Notice candidates that would only show the bug because code is missing.
//!
//! Wrong output such as `Total: NaN` is easy to get: a function that lost
//! its `return`, or an object that lost a field, gives `undefined`, and the
//! same line appears for a new reason. An error message would tell the two
//! apart. Here the code has to, so four things must not happen:
//!
//! - a function that returned a value is still there, but returns nothing;
//! - a field is still read, but no object sets it any more;
//! - a call passes fewer arguments than before, and the function still takes them,
//!   or the call is in a test: what a test passes says what it wants to show;
//! - a variable is still there, but nothing is assigned to it any more.
//!
//! This reads words and brackets, not syntax. Where it is wrong, the result
//! is only larger than it could be. For Python, where a lost `return` gives
//! `None`, the parser finds the same facts. It also notices a function that
//! returned a value only sometimes, such as a lookup, and now never does.

use std::collections::{BTreeMap, BTreeSet};

use crate::outline::{Facts, Language};
use crate::project::Files;

/// What the original code sets and returns.
pub struct Values {
    /// The words before each block that returns a value.
    returning: BTreeSet<String>,
    fields: BTreeSet<String>,
    assigned: BTreeSet<String>,
    calls: BTreeMap<String, usize>,
    /// A field of an answer that is wrong. The code must still set it.
    answered: Option<String>,
}

impl Values {
    pub fn of(facts: Facts) -> Self {
        Self {
            // Two functions can share a name. If only one returns a value,
            // the name says nothing.
            returning: &facts.returning - &facts.silent,
            fields: facts.fields,
            assigned: facts.assigned,
            calls: facts.calls,
            answered: None,
        }
    }

    /// The same for the field at `path`, such as `items.0.total`. It is read
    /// by whoever sent the request, which the code does not show.
    pub fn with_answer(mut self, path: &str, facts: &Facts) -> Self {
        let mut parts = path.rsplit(['.', '[', ']']);
        let name = parts.find(|part| !part.is_empty() && part.parse::<usize>().is_err());
        self.answered = name.filter(|name| sets(facts, name)).map(ToOwned::to_owned);
        self
    }

    pub fn missing_in(&self, facts: &Facts) -> bool {
        let lost = |name: &&String| self.fields.contains(*name) && !facts.fields.contains(*name);
        let unset =
            |name: &&String| self.assigned.contains(*name) && !facts.assigned.contains(*name);
        let short = |call: &str, passed: usize| {
            self.calls.get(call).is_some_and(|&before| {
                // With a place before its name, it is one of a few known calls.
                let takes = facts.parameters.get(call).unwrap_or(&before);
                passed < before && (call.contains(' ') || passed < *takes)
            })
        };
        let unanswered = |name: &String| !sets(facts, name);
        self.answered.as_ref().is_some_and(unanswered)
            || !self.returning.is_disjoint(&facts.silent)
            || facts.read.iter().any(|name| lost(&name))
            || facts.declared.iter().any(|name| unset(&name))
            || facts
                .calls
                .iter()
                .any(|(name, &passed)| short(name, passed))
    }
}

/// Whether an object gets this field. `{ total }` counts as reading it.
fn sets(facts: &Facts, name: &str) -> bool {
    facts.fields.contains(name) || facts.read.contains(name)
}

/// The facts of every TypeScript and JavaScript file together.
pub fn facts(files: &Files) -> Facts {
    let mut facts = Facts::default();
    for (name, text) in files {
        // Declarations have no values to lose.
        if Language::of(name) == Some(Language::Script) && !name.contains(".d.") {
            read(&mut facts, &String::from_utf8_lossy(text));
        }
    }
    facts
}

fn read(facts: &mut Facts, text: &str) {
    let tokens = tokens(text);
    let word = |i: usize| tokens.get(i).map_or("", |token| token.text);
    let openers = openers(&tokens);
    // The tests around a token, each with its end and its name.
    let mut tests: Vec<(usize, &str)> = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        tests.pop_if(|(end, _)| *end <= i);
        let before = if i == 0 { "" } else { word(i - 1) };
        let after = word(i + 1);
        let name = token.text;
        if name == "{" {
            let header = header(&tokens, &openers, i);
            match returns(&tokens, &openers, i) {
                Some(true) => facts.returning.insert(header),
                Some(false) => false,
                None => facts.silent.insert(header),
            };
            if let (Some(test), Some(end)) = (test_name(&tokens, &openers, i), openers[i]) {
                tests.push((end, test));
            }
        }
        if !is_name(name) {
            continue;
        }
        if after == "("
            && let Some(end) = openers[i + 1]
        {
            let count = items(&tokens, &openers, i + 1, end);
            if before == "function" || (before != "." && word(end + 1) == "{") {
                facts.parameters.insert(name.to_owned(), count);
            } else {
                match tests.last() {
                    Some((_, test)) => facts.call(&format!("{test} {name}"), count),
                    None => facts.call(name, count),
                }
            }
        }
        // `const name = (a, b) =>`, also after `async`.
        let list = i + 2 + usize::from(word(i + 2) == "async");
        if after == "="
            && word(list) == "("
            && let Some(end) = openers[list]
            && word(end + 1) == "="
            && word(end + 2) == ">"
        {
            let count = items(&tokens, &openers, list, end);
            facts.parameters.insert(name.to_owned(), count);
        }
        let assigns = after == "="
            || matches!(after, "+" | "-" | "*" | "/" | "?") && word(i + 2) == "="
            || after == "?" && word(i + 2) == "?" && word(i + 3) == "=";
        let listed = matches!(before, "{" | ",");
        if before == "." && assigns {
            facts.fields.insert(name.to_owned());
        } else if before == "." {
            facts.read.insert(name.to_owned());
        } else if listed && after == ":" {
            facts.fields.insert(name.to_owned());
        } else if listed && matches!(after, "," | "}") {
            // `{ name }` can take a field out of an object or set one.
            facts.read.insert(name.to_owned());
        } else if assigns && before != "const" {
            facts.assigned.insert(name.to_owned());
        } else if matches!(before, "let" | "var") {
            facts.declared.insert(name.to_owned());
        }
    }
}

struct Token<'a> {
    text: &'a str,
    starts_line: bool,
}

fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_alphabetic() || c == '_' || c == '$')
}

/// Names, numbers and single characters, without spaces, comments and the
/// text in strings. Code inside template literals is kept.
fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut starts_line = true;
    // For each open `{`, whether it belongs to a template literal.
    let mut templates: Vec<bool> = Vec::new();
    let mut in_template = false;
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        let mut length = c.len_utf8();
        if in_template {
            if c == '\\' {
                length += rest[1..].chars().next().map_or(0, char::len_utf8);
            } else if c == '`' {
                in_template = false;
            } else if rest.starts_with("${") {
                length = 2;
                templates.push(true);
                in_template = false;
            }
            at += length;
            continue;
        }
        let mut keep = true;
        if c == '\n' {
            starts_line = true;
            keep = false;
        } else if c.is_whitespace() {
            keep = false;
        } else if rest.starts_with("//") {
            length = rest.find('\n').unwrap_or(rest.len());
            keep = false;
        } else if rest.starts_with("/*") {
            length = rest.find("*/").map_or(rest.len(), |end| end + 2);
            keep = false;
        } else if matches!(c, '"' | '\'') {
            length = string_length(rest, c);
        } else if c == '`' {
            in_template = true;
        } else if c.is_alphanumeric() || matches!(c, '_' | '$') {
            length = rest
                .find(|c: char| !c.is_alphanumeric() && !matches!(c, '_' | '$'))
                .unwrap_or(rest.len());
        } else if c == '{' {
            templates.push(false);
        } else if c == '}' && templates.pop() == Some(true) {
            in_template = true;
            keep = false;
        }
        if keep {
            tokens.push(Token {
                text: &rest[..length],
                starts_line,
            });
            starts_line = false;
        }
        at += length;
    }
    tokens
}

/// Up to and including the closing quote, or to the end of the line.
fn string_length(text: &str, quote: char) -> usize {
    let mut escaped = false;
    for (i, c) in text.char_indices().skip(1) {
        match c {
            '\n' => return i,
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            _ if c == quote => return i + 1,
            _ => {}
        }
    }
    text.len()
}

/// For each bracket, the position of the one that belongs to it.
fn openers(tokens: &[Token]) -> Vec<Option<usize>> {
    let mut partner = vec![None; tokens.len()];
    let mut open = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        match token.text {
            "{" | "(" | "[" => open.push(i),
            "}" | ")" | "]" => {
                if let Some(start) = open.pop() {
                    partner[start] = Some(i);
                    partner[i] = Some(start);
                }
            }
            _ => {}
        }
    }
    partner
}

/// The name of the test whose body opens here, as in `test("adds", () => {`.
fn test_name<'a>(tokens: &[Token<'a>], partner: &[Option<usize>], open: usize) -> Option<&'a str> {
    let mut name = header_start(tokens, partner, open);
    // The function can start on the line after the name.
    if name > 1 && tokens[name - 1].text == "," {
        name -= 2;
    }
    if name < 2 || tokens[name - 1].text != "(" || !tokens[name].text.starts_with(['"', '\'']) {
        return None;
    }
    let called = (0..name - 1).rfind(|&i| tokens[i].starts_line)?;
    matches!(tokens[called].text, "test" | "it").then_some(tokens[name].text)
}

/// How many items a list from `open` to `close` has.
fn items(tokens: &[Token], partner: &[Option<usize>], open: usize, close: usize) -> usize {
    let mut count = 0;
    let mut i = open + 1;
    let mut filled = false;
    while i < close {
        match tokens[i].text {
            "," => filled = false,
            text => {
                count += usize::from(!filled);
                filled = true;
                if matches!(text, "{" | "(" | "[") {
                    i = partner[i].unwrap_or(i);
                }
            }
        }
        i += 1;
    }
    count
}

/// The words on the line before a `{`, such as `function total(items)`. If
/// the parameters take several lines, from the first of those.
fn header(tokens: &[Token], partner: &[Option<usize>], open: usize) -> String {
    tokens[header_start(tokens, partner, open)..open]
        .iter()
        .map(|token| token.text)
        .filter(|text| !matches!(*text, "export" | "default"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn header_start(tokens: &[Token], partner: &[Option<usize>], open: usize) -> usize {
    let mut start = open;
    while start > 0 && !tokens[start].starts_line {
        let before = start - 1;
        start = match tokens[before].text {
            "}" | ";" | "{" | "(" | "[" => break,
            ")" | "]" => partner[before].unwrap_or(before),
            _ => before,
        };
    }
    start
}

/// Whether the block always returns a value (`true`) or throws (`false`), as
/// far as its own statements say.
fn returns(tokens: &[Token], partner: &[Option<usize>], open: usize) -> Option<bool> {
    let close = partner[open]?;
    let mut i = open + 1;
    while i < close {
        let conditional = matches!(tokens[i - 1].text, ")" | "else");
        match tokens[i].text {
            "return" if !conditional && !matches!(tokens[i + 1].text, ";" | "}") => {
                return Some(true);
            }
            "throw" if !conditional => return Some(false),
            "{" | "(" | "[" => i = partner[i].unwrap_or(i),
            _ => {}
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(text: &str) -> Files {
        Files::from([("a.js".to_owned(), text.as_bytes().into())])
    }

    fn missing(original: &str, candidate: &str) -> bool {
        let values = Values::of(facts(&files(original)));
        assert!(!values.missing_in(&facts(&files(original))), "{original}");
        values.missing_in(&facts(&files(candidate)))
    }

    #[test]
    fn the_wrong_field_of_an_answer_is_still_set() {
        let missing = |original: &str, candidate: &str| {
            let original = facts(&files(original));
            let values = Values::of(original.clone()).with_answer("items.0.total", &original);
            assert!(!values.missing_in(&original));
            values.missing_in(&facts(&files(candidate)))
        };
        let code = "send({ name, total: price });";
        assert!(missing(code, "send({ name });"));
        assert!(!missing(code, "send({ total: price });"));
        assert!(missing("send({ name, total });", "send({ name });"));
        // Nothing ever set it here.
        assert!(!missing("send(rows[0]);", "send(rows);"));
    }

    #[test]
    fn a_function_keeps_its_result_or_goes() {
        let code = "export function rate(country, { year }) {
  if (!country) return 0;
  const all = load();
  return all[country] ?? 0;
}
const text = `a ${lines.map((line) => {
  return line;
})} b`;
print(rate('NL'));
";
        assert!(missing(
            code,
            &code.replace("  return all[country] ?? 0;\n", "")
        ));
        assert!(missing(code, &code.replace("  return line;\n", "")));
        assert!(missing(code, "function rate(country, { year }) {}"));
        assert!(!missing(
            code,
            "function rate(country, { year }) {\n return 1;\n}"
        ));
        assert!(!missing(
            code,
            "function rate(country, { year }) { throw 0; }"
        ));
        assert!(!missing(code, "print('NL');"));
        // Of two functions with one name, the other never returned a value.
        assert!(!missing(
            "a = { run() { return 1; } }; b = { run() { log(); } };",
            "a = { run() {} };"
        ));
        // A function that never returned a value can be emptied.
        assert!(!missing(
            "function log(x) {\n print(x);\n return;\n}",
            "function log(x) {}"
        ));
    }

    #[test]
    fn a_field_that_is_read_is_still_set() {
        let code = "const items = [\n  { price: 2, count: 'x' },\n  { price: 1, count: 3 },\n];
print(items[0].price * items[0].count);";
        assert!(missing(
            code,
            &code.replace(", count: 'x'", "").replace(", count: 3", "")
        ));
        assert!(!missing(
            code,
            &code.replace("  { price: 1, count: 3 },\n", "")
        ));
        assert!(!missing(code, "print(items.length);"));
        let taken = "f({ price: 2 }); function f({ price }) { print(price); }";
        assert!(missing(taken, &taken.replace("price: 2", "")));
    }

    #[test]
    fn a_call_passes_what_the_function_takes() {
        let code = "function cost(price, [a, b]) {\n return price * a;\n}
const half = async (x) => x / 2;
print(cost(2, [3, 4]), half(1), parseInt('2'));";
        assert!(missing(code, &code.replace("cost(2, [3, 4])", "cost(2)")));
        assert!(missing(code, &code.replace("half(1)", "half()")));
        assert!(missing(code, &code.replace("parseInt('2')", "parseInt()")));
        let both = code
            .replace("cost(2, [3, 4])", "cost(2)")
            .replace("price, [a, b]", "price");
        assert!(!missing(code, &both));
    }

    #[test]
    fn a_test_keeps_what_it_passes() {
        let code = "function turns(session) {
  return all;
}
test('one session', () => {
  const seen = [1].map((x) => { return turns('s1'); });
  expect(turns('s2')).toBe(1);
});
it(
  'everything',
  () => {
    turns('s3', 1);
  },
);
turns();";
        // JavaScript ignores what a function does not take, so this still runs.
        let taken = code.replace("turns(session)", "turns()");
        assert!(!missing(code, &taken));
        assert!(missing(code, &taken.replace("turns('s2')", "turns()")));
        assert!(missing(code, &taken.replace("turns('s1')", "turns()")));
        assert!(missing(code, &taken.replace("'s3', 1", "'s3'")));
        assert!(!missing(
            code,
            &taken.replace("  expect(turns('s2')).toBe(1);\n", "")
        ));
    }

    #[test]
    fn a_variable_is_still_assigned() {
        let code = "let total;\ntotal = sum(); // total = 3\nprint(total);";
        assert!(missing(code, "let total;\nprint(total);"));
        assert!(!missing(code, "let total;\ntotal = sum();"));
        assert!(!missing("let a;\nprint(a);", "let a;\nprint(a);"));
    }
}
