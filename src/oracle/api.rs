//! Record the answers a command gets from APIs and databases, and give it the same ones in every
//! check, so that a bug shows without a network and the same way every time.
//!
//! `api.cjs` does the work inside Node.js, and `python/api.py` inside Python. They write what
//! happened to a log.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use super::command::without_positions;
use super::failure::Failure;
use super::output::without_numbers;
use crate::json::Value;

/// A script and the recording travel with the reproduction.
pub struct Script {
    pub name: &'static str,
    pub text: &'static str,
    /// Runs the command with the saved answers.
    pub command: &'static str,
}

pub const NODE: Script = Script {
    name: "repro-api.cjs",
    text: include_str!("api.cjs"),
    command: "node repro-api.cjs",
};
pub const PYTHON: Script = Script {
    // A dash can't be part of a module's name.
    name: "repro_api.py",
    text: include_str!("../python/api.py"),
    command: "python repro_api.py",
};
pub const RECORDING_NAME: &str = "repro-api.json";

const LOG: &str = ".repro-api.log";

/// A larger recording could not be shared or reviewed.
const MAX_RECORDING: usize = 4 * 1024 * 1024;

/// The label of a request that has no recorded answer.
pub const MISSED: &str = "Request without a recorded answer";

/// A request and its answer, as JSON objects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exchange {
    request: Value,
    answer: Value,
}

impl Exchange {
    fn read(entry: &Value) -> Option<Self> {
        Some(Self {
            request: entry.get("request")?.clone(),
            answer: entry.get("answer")?.clone(),
        })
    }

    fn method(&self) -> &str {
        text(&self.request, "method")
    }

    fn url(&self) -> &str {
        text(&self.request, "url")
    }

    fn status(&self) -> Option<&str> {
        match self.answer.get("status") {
            Some(Value::Number(status)) => Some(status),
            _ => None,
        }
    }

    /// The error message in the answer, which tells one failing answer from
    /// another.
    fn message(&self) -> Option<&str> {
        // The error itself, if the server printed it, says more than its answer.
        if let Some(caught) = self.answer.get("caught") {
            return caught.as_str();
        }
        match self.answer.get("json") {
            Some(json) => message_in(json),
            // Express puts the error in `<pre>` and writes lines as `<br>`.
            None => {
                let body = self.answer.get("text")?.as_str()?;
                let start = body.find("<pre>").map_or(body, |at| &body[at + 5..]);
                let line = start.split(['\n', '<']).next()?.trim();
                (!line.is_empty()).then_some(line)
            }
        }
    }
}

/// The error message in a JSON answer.
pub fn message_in(json: &Value) -> Option<&str> {
    ["message", "error", "detail", "title"]
        .iter()
        .filter_map(|name| json.get(name))
        .find_map(|value| {
            value
                .as_str()
                .or_else(|| value.get("message").and_then(Value::as_str))
        })
}

/// `GET https://api.example.com/orders/5 returned 500`
impl fmt::Display for Exchange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(sql) = self.request.get("sql").and_then(Value::as_str) {
            let short: String = sql.chars().take(80).collect();
            let error = self.answer.get("error").map(|e| text(e, "message"));
            return match error {
                Some(error) => write!(f, "{short} failed: {error}"),
                None => write!(f, "{short}"),
            };
        }
        write!(f, "{} {} ", self.method(), self.url())?;
        match self.status() {
            Some(status) => write!(f, "returned {status}"),
            None => write!(
                f,
                "failed: {}",
                self.answer
                    .get("error")
                    .map_or("", |error| text(error, "message"))
            ),
        }
    }
}

fn text<'a>(value: &'a Value, name: &str) -> &'a str {
    value.get(name).and_then(Value::as_str).unwrap_or_default()
}

/// What is wrong with the answer to one request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expected {
    /// It has this status, such as 500.
    Status(u16),
    /// This field is empty or missing, such as `customer.email`.
    Empty(String),
}

/// A request whose answer shows the bug.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    /// A whole address, or only its path.
    pub address: String,
    pub expected: Expected,
}

impl Request {
    /// Read `GET /orders/5` or `/orders/5`.
    pub fn parse(text: &str, expected: Expected) -> Result<Self, String> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let (method, address) = match words.as_slice() {
            [address] => ("GET", *address),
            [method, address] if method.bytes().all(|b| b.is_ascii_alphabetic()) => {
                (*method, *address)
            }
            _ => {
                return Err(format!(
                    "\"{text}\" is not a request like \"GET /orders/5\""
                ));
            }
        };
        let whole = address.starts_with("http://") || address.starts_with("https://");
        Ok(Self {
            method: method.to_ascii_uppercase(),
            address: match whole || address.starts_with('/') {
                true => address.to_owned(),
                false => format!("/{address}"),
            },
            expected,
        })
    }

    /// The failure this exchange shows, if it is the one people mean.
    fn failure(&self, exchange: &Exchange) -> Option<Failure> {
        if exchange.method() != self.method || !self.is_for(exchange.url()) {
            return None;
        }
        let status = exchange.status()?;
        let (text, key) = match &self.expected {
            Expected::Status(wanted) => {
                if status != wanted.to_string() {
                    return None;
                }
                let message = exchange.message().unwrap_or_default();
                let text = match message {
                    "" => exchange.to_string(),
                    message => format!("{exchange}\n{message}"),
                };
                (text, without_numbers(&without_positions(message)))
            }
            Expected::Empty(path) => {
                let problem = empty(exchange.answer.get("json")?, path)?;
                (format!("{exchange}, but {problem}"), problem)
            }
        };
        Some(Failure {
            label: self.to_string(),
            file: None,
            text,
            key: format!("{self}\u{1f}{status}\u{1f}{key}"),
        })
    }

    fn is_for(&self, url: &str) -> bool {
        let start = match self.address.starts_with('/') {
            // The path starts after `https://host`.
            true => url
                .find("://")
                .and_then(|at| url[at + 3..].find('/').map(|slash| at + 3 + slash))
                .unwrap_or(url.len()),
            false => 0,
        };
        let sent = &url[start..];
        let without_query = sent.split('?').next().unwrap_or_default();
        sent == self.address || without_query == self.address
    }
}

impl fmt::Display for Request {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.method, self.address)
    }
}

/// The field at `path`, such as `items.0.email`, with its full name. `Err`
/// says where it stops.
pub fn field<'a>(json: &'a Value, path: &str) -> Result<(String, &'a Value), String> {
    let mut value = json;
    let mut name = String::new();
    for part in path.split(['.', '[', ']']).filter(|part| !part.is_empty()) {
        if *value == Value::Null {
            return Err(format!("{name} is null"));
        }
        if !name.is_empty() {
            name.push('.');
        }
        name.push_str(part);
        let next = match (value, part.parse::<usize>()) {
            (Value::Array(items), Ok(index)) => items.get(index),
            _ => value.get(part),
        };
        match next {
            Some(next) => value = next,
            None => return Err(format!("{name} is missing")),
        }
    }
    Ok((name, value))
}

/// Why the field at `path` counts as empty.
pub fn empty(json: &Value, path: &str) -> Option<String> {
    let (name, value) = match field(json, path) {
        Ok(found) => found,
        Err(problem) => return Some(problem),
    };
    let what = match value {
        Value::Null => "null",
        Value::String(text) if text.trim().is_empty() => "an empty text",
        Value::Array(items) if items.is_empty() => "an empty list",
        Value::Object(members) if members.is_empty() => "an empty object",
        _ => return None,
    };
    Some(format!("{name} is {what}"))
}

/// The answers of one run, given to every check after it.
#[derive(Debug, PartialEq, Eq)]
pub struct Recording {
    pub exchanges: Vec<Exchange>,
    /// `repro-api.json`.
    pub file: String,
}

impl Recording {
    /// Collect what a recording run of `command` left in `dir`.
    pub fn read(dir: &Path, command: &str) -> io::Result<Self> {
        let mut entries: Vec<(u128, Value)> = read_log(dir)?
            .into_iter()
            .filter_map(|entry| Some((text(&entry, "started").parse().ok()?, entry)))
            .collect();
        // Answers can arrive in another order than the requests were sent.
        entries.sort_by_key(|(started, _)| *started);
        let exchanges: Vec<Exchange> = entries
            .iter()
            .filter_map(|(_, entry)| Exchange::read(entry))
            .collect();
        Self::new(exchanges, command, Vec::new())
    }

    /// The answers and the request that `npm/repro/catch.cjs` saved when an
    /// app failed.
    pub fn caught(requests: &[Value], command: &str, send: Option<Value>) -> io::Result<Self> {
        let exchanges = requests.iter().filter_map(Exchange::read).collect();
        let mut more = vec![("caught".to_owned(), Value::Bool(true))];
        more.extend(send.map(|send| ("send".to_owned(), send)));
        Self::new(exchanges, command, more)
    }

    fn new(
        exchanges: Vec<Exchange>,
        command: &str,
        more: Vec<(String, Value)>,
    ) -> io::Result<Self> {
        let requests = exchanges
            .iter()
            .map(|exchange| {
                Value::Object(vec![
                    ("request".to_owned(), exchange.request.clone()),
                    ("answer".to_owned(), exchange.answer.clone()),
                ])
            })
            .collect();
        let mut members = vec![("command".to_owned(), Value::String(command.to_owned()))];
        members.extend(more);
        members.push(("requests".to_owned(), Value::Array(requests)));
        let file = Value::Object(members).write("  ");
        if file.len() > MAX_RECORDING {
            return Err(io::Error::other(
                "The recorded answers are larger than 4 MiB together. Ask for less data.",
            ));
        }
        Ok(Self {
            exchanges,
            file: file + "\n",
        })
    }
}

/// What a finished command asked for.
pub struct Traffic {
    pub exchanges: Vec<Exchange>,
    missed: Vec<String>,
}

impl Traffic {
    pub fn read(dir: &Path, recording: &Recording) -> io::Result<Self> {
        let mut traffic = Self {
            exchanges: Vec::new(),
            missed: Vec::new(),
        };
        for entry in read_log(dir)? {
            if let Some(name) = entry.get("missed").and_then(Value::as_str) {
                traffic.missed.push(name.to_owned());
            } else if let Some(Value::Number(index)) = entry.get("index") {
                let known = index
                    .parse()
                    .ok()
                    .and_then(|i: usize| recording.exchanges.get(i));
                traffic.exchanges.extend(known.cloned());
            } else {
                // The program asked its own server.
                traffic
                    .exchanges
                    .extend(entry.get("own").and_then(Exchange::read));
            }
        }
        Ok(traffic)
    }

    /// Requests that were never recorded. A candidate that sends one has
    /// changed what it asks for.
    pub fn missed(&self) -> impl Iterator<Item = Failure> {
        self.missed.iter().map(|name| Failure {
            label: MISSED.to_owned(),
            file: None,
            text: name.clone(),
            key: format!("missed\u{1f}{name}"),
        })
    }

    pub fn failures(&self, wanted: &Request) -> Vec<Failure> {
        let mut found: Vec<Failure> = Vec::new();
        for failure in self.exchanges.iter().filter_map(|e| wanted.failure(e)) {
            if !found.iter().any(|f| f.same(&failure)) {
                found.push(failure);
            }
        }
        found
    }
}

/// Load `script` into every process of its language that `command` starts. It
/// is already in `dir`.
pub fn attach(command: &mut Command, dir: &Path, script: &Script, recording: bool) {
    let _ = fs::remove_file(dir.join(LOG));
    command.env("REPRO_API_LOG", dir.join(LOG));
    let path = dir.join(script.name);
    if script.name == PYTHON.name {
        // `python/hook.py` loads it.
        command.env("REPRO_API_SCRIPT", path);
    } else {
        // Backslashes would escape the next character here.
        let path = path.to_string_lossy().replace('\\', "/");
        command.env("NODE_OPTIONS", format!("--require \"{path}\""));
    }
    if recording {
        command.env("REPRO_API_RECORD", "1");
    }
}

fn read_log(dir: &Path) -> io::Result<Vec<Value>> {
    let text = match fs::read_to_string(dir.join(LOG)) {
        // Nothing was sent.
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        read => read?,
    };
    text.lines()
        .map(|line| Value::parse(line).map_err(io::Error::other))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exchange(url: &str, answer: &str) -> Exchange {
        let request = format!(r#"{{"method": "GET", "url": "{url}"}}"#);
        Exchange {
            request: Value::parse(&request).unwrap(),
            answer: Value::parse(answer).unwrap(),
        }
    }

    const URL: &str = "https://api.example.com/orders/5?full=1";

    #[test]
    fn reads_a_request() {
        let status = Expected::Status(500);
        let read = |text: &str| Request::parse(text, status.clone()).map(|r| r.to_string());
        assert_eq!(read("post orders/5").unwrap(), "POST /orders/5");
        assert_eq!(read("/orders").unwrap(), "GET /orders");
        assert_eq!(read("https://a.b/c").unwrap(), "GET https://a.b/c");
        assert!(read("GET /a now").is_err() && read(" ").is_err());
    }

    #[test]
    fn finds_an_answer_with_the_status() {
        let failure = |address: &str, answer: &str| {
            let request = Request::parse(address, Expected::Status(500)).unwrap();
            request.failure(&exchange(URL, answer))
        };
        let broken = r#"{"status": 500, "json": {"error": {"message": "No row 17"}}}"#;
        for address in [
            "/orders/5",
            "/orders/5?full=1",
            "https://api.example.com/orders/5",
        ] {
            let found = failure(address, broken).unwrap();
            assert_eq!(found.text, format!("GET {URL} returned 500\nNo row 17"));
        }
        assert!(failure("/orders/55", broken).is_none());
        assert!(failure("/orders", broken).is_none());
        assert!(failure("POST /orders/5", broken).is_none());
        assert!(failure("/orders/5", r#"{"status": 200}"#).is_none());

        // Another error behind the same status is another bug.
        let first = failure("/orders/5", broken).unwrap();
        let again = broken.replace("17", "18");
        assert!(first.same(&failure("/orders/5", &again).unwrap()));
        let express = r#"{"status": 500, "text": "<html><pre>TypeError: x<br>at y</pre>"}"#;
        let other = failure("/orders/5", express).unwrap();
        assert!(other.text.ends_with("\nTypeError: x"));
        assert!(!first.same(&other));
    }

    #[test]
    fn finds_an_empty_field() {
        let json = r#"{"a": {"b": "", "c": "x"}, "list": [{"d": null}], "none": [], "zero": 0}"#;
        let json = Value::parse(json).unwrap();
        for (path, expected) in [
            ("a.b", Some("a.b is an empty text")),
            ("a.c", None),
            ("a.x.y", Some("a.x is missing")),
            ("list[0].d", Some("list.0.d is null")),
            ("list.0.d.e", Some("list.0.d is null")),
            ("list.1", Some("list.1 is missing")),
            ("none", Some("none is an empty list")),
            ("zero", None),
        ] {
            assert_eq!(empty(&json, path).as_deref(), expected, "{path}");
        }
        let request = Request::parse("/orders/5", Expected::Empty("email".into())).unwrap();
        let found = request.failure(&exchange(URL, r#"{"status": 200, "json": {}}"#));
        assert_eq!(
            found.unwrap().text,
            format!("GET {URL} returned 200, but email is missing")
        );
    }
}
