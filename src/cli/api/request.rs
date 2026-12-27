//! A saved request and what its answer should be.

use repro::http::{Answer, Local};
use repro::json::Value;
use repro::oracle::api;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    /// The path with its query.
    pub path: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<Body>,
    pub expect: Expect,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Body {
    /// An object or a list.
    Json(Value),
    Text(String),
}

/// What makes an answer correct.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Expect {
    /// Without one, everything from 200 to 299 is.
    pub status: Option<u16>,
    /// A field and what it should be, as in `total=number`.
    pub fields: Vec<(String, String)>,
    pub milliseconds: Option<u64>,
}

impl Request {
    /// Read `GET /orders/5`, `/orders/5` or an address on this computer.
    pub fn parse(text: &str, body: Option<Body>) -> Result<Self, String> {
        let wrong = || format!("\"{text}\" is not a request like \"GET /orders/5\"");
        // Git Bash turns `/orders/5` into a path of its own folder.
        if matches!(text.as_bytes(), [drive, b':', b'/', ..] if drive.is_ascii_alphabetic()) {
            return Err(format!(
                "Your shell changed the address to \"{text}\". Write the method too, such as \"GET \
                 /orders/5\"."
            ));
        }
        let words: Vec<&str> = text.split_whitespace().collect();
        let (method, address) = match words.as_slice() {
            [address] if body.is_some() => ("POST", *address),
            [address] => ("GET", *address),
            [method, address] => (*method, *address),
            _ => return Err(wrong()),
        };
        if !method.bytes().all(|b| b.is_ascii_alphabetic()) {
            return Err(wrong());
        }
        let address = address.split('#').next().unwrap_or_default();
        let path = match address.find("://") {
            // The app can have another address each time.
            Some(at) => {
                Local::parse(address)?;
                match address[at + 3..].find(['/', '?']) {
                    Some(end) => &address[at + 3 + end..],
                    None => "",
                }
            }
            None => address,
        };
        Ok(Self {
            method: method.to_ascii_uppercase(),
            path: match path.starts_with('/') {
                true => path.to_owned(),
                false => format!("/{path}"),
            },
            headers: Vec::new(),
            body,
            expect: Expect::default(),
        })
    }

    /// `GET   /orders/5`
    pub fn name(&self) -> String {
        format!("{:<6} {}", self.method, self.path)
    }

    /// Whether the two send the same thing.
    pub fn is_same(&self, other: &Self) -> bool {
        (&self.method, &self.path, &self.headers, &self.body)
            == (&other.method, &other.path, &other.headers, &other.body)
    }

    pub fn read(saved: &Value) -> Result<Self, String> {
        let text = |value: &Value| value.as_str().map(str::to_owned).ok_or("expected a text");
        let pairs = |value: Option<&Value>| -> Result<Vec<(String, String)>, String> {
            let members = value.map(Value::members).unwrap_or_default().iter();
            members
                .map(|(name, value)| Ok((name.clone(), text(value)?)))
                .collect()
        };
        let line = saved.get("request").and_then(Value::as_str);
        let body = saved.get("body").map(|body| match body {
            Value::String(text) => Body::Text(text.clone()),
            json => Body::Json(json.clone()),
        });
        let mut request = Self::parse(line.ok_or("a request has no \"request\"")?, body)?;
        request.headers = pairs(saved.get("headers"))?;
        let expect = saved.get("expect");
        let number = |name: &str| match expect.and_then(|expect| expect.get(name)) {
            Some(Value::Number(number)) => number
                .parse::<u64>()
                .map(Some)
                .map_err(|_| format!("\"{name}\" is not a whole number")),
            Some(_) => Err(format!("\"{name}\" is not a number")),
            None => Ok(None),
        };
        request.expect = Expect {
            status: number("status")?.and_then(|status| status.try_into().ok()),
            fields: pairs(expect.and_then(|expect| expect.get("fields")))?,
            milliseconds: number("milliseconds")?,
        };
        Ok(request)
    }

    pub fn write(&self) -> Value {
        let texts = |pairs: &[(String, String)]| {
            let texts = pairs.iter();
            Value::Object(
                texts
                    .map(|(name, text)| (name.clone(), Value::String(text.clone())))
                    .collect(),
            )
        };
        let line = format!("{} {}", self.method, self.path);
        let mut members = vec![("request".to_owned(), Value::String(line))];
        if !self.headers.is_empty() {
            members.push(("headers".to_owned(), texts(&self.headers)));
        }
        match &self.body {
            Some(Body::Json(json)) => members.push(("body".to_owned(), json.clone())),
            Some(Body::Text(text)) => {
                members.push(("body".to_owned(), Value::String(text.clone())))
            }
            None => {}
        }
        let mut expect = Vec::new();
        if let Some(status) = self.expect.status {
            expect.push(("status".to_owned(), Value::Number(status.to_string())));
        }
        if !self.expect.fields.is_empty() {
            expect.push(("fields".to_owned(), texts(&self.expect.fields)));
        }
        if let Some(time) = self.expect.milliseconds {
            expect.push(("milliseconds".to_owned(), Value::Number(time.to_string())));
        }
        if !expect.is_empty() {
            members.push(("expect".to_owned(), Value::Object(expect)));
        }
        Value::Object(members)
    }

    /// Every text that is sent.
    fn texts(&mut self) -> Vec<&mut String> {
        let mut texts = vec![&mut self.path];
        texts.extend(self.headers.iter_mut().map(|(_, value)| value));
        match &mut self.body {
            Some(Body::Json(json)) => texts_in(json, &mut texts),
            Some(Body::Text(text)) => texts.push(text),
            None => {}
        }
        texts
    }

    /// The names in `{{NAME}}`.
    pub fn variables(&self) -> Vec<String> {
        let mut found = Vec::new();
        for text in self.clone().texts() {
            let _ = fill(text, |name| {
                found.push(name.to_owned());
                Some(String::new())
            });
        }
        found
    }

    /// The request to send, with the values of its `{{NAME}}`s.
    pub fn filled(&self, value: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let mut request = self.clone();
        for text in request.texts() {
            *text = fill(text, &value)?;
        }
        let breaks = |text: &str| text.contains(['\r', '\n', '\0']);
        if breaks(&request.path) || request.headers.iter().any(|(n, v)| breaks(n) || breaks(v)) {
            return Err("an address or a header holds a line break".to_owned());
        }
        request.path = encode(&request.path);
        let given = |name: &str| {
            let mut names = request.headers.iter().map(|(n, _)| n);
            names.any(|n| n.eq_ignore_ascii_case(name))
        };
        if matches!(request.body, Some(Body::Json(_))) && !given("content-type") {
            let json = ("Content-Type".to_owned(), "application/json".to_owned());
            request.headers.push(json);
        }
        Ok(request)
    }

    /// Where a password or token is written out, if one is.
    pub fn secret(&self) -> Option<String> {
        for (name, value) in &self.headers {
            if is_secret(name, value) {
                return Some(format!("the header {name}"));
            }
        }
        let query = self.path.split_once('?').map_or("", |(_, query)| query);
        if let Some(name) = secret_in_form(query) {
            return Some(format!("{name} in the address"));
        }
        let name = match self.body.as_ref()? {
            Body::Json(json) => secret_in_json(json, ""),
            Body::Text(text) => secret_in_form(text),
        };
        name.map(|name| format!("{name} in the body"))
    }
}

impl Body {
    pub fn parse(text: String) -> Self {
        match Value::parse(&text) {
            Ok(json @ (Value::Object(_) | Value::Array(_))) => Self::Json(json),
            _ => Self::Text(text),
        }
    }

    pub fn text(&self) -> String {
        match self {
            Self::Json(json) => json.write(""),
            Self::Text(text) => text.clone(),
        }
    }
}

fn texts_in<'a>(json: &'a mut Value, texts: &mut Vec<&'a mut String>) {
    match json {
        Value::String(text) => texts.push(text),
        Value::Array(items) => items.iter_mut().for_each(|item| texts_in(item, texts)),
        Value::Object(members) => members.iter_mut().for_each(|(_, v)| texts_in(v, texts)),
        _ => {}
    }
}

/// Replace each `{{NAME}}`.
fn fill(text: &str, mut value: impl FnMut(&str) -> Option<String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("{{") {
        let Some(end) = rest[at..].find("}}") else {
            break;
        };
        let name = rest[at + 2..at + end].trim();
        let is_name = |c: char| c.is_ascii_alphanumeric() || c == '_';
        out += &rest[..at];
        if !name.is_empty() && name.chars().all(is_name) {
            out += &value(name).ok_or_else(|| format!("{name} is not set"))?;
        } else {
            out += &rest[at..at + end + 2];
        }
        rest = &rest[at + end + 2..];
    }
    Ok(out + rest)
}

/// Encode what may not stand in an address, and keep what is encoded already.
fn encode(path: &str) -> String {
    path.bytes()
        .map(|byte| match byte {
            b'!'..=b'~' if !b"\"<>\\^`{|}".contains(&byte) => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

// ---- Secrets ---------------------------------------------------------------

/// Names whose values are secret, as in `src/oracle/api.cjs`.
fn is_secret_name(name: &str) -> bool {
    const WHOLE: &[&str] = &[
        "auth",
        "authorization",
        "proxyauthorization",
        "cookie",
        "setcookie",
        "pwd",
        "passwd",
        "passcode",
        "pin",
        "otp",
        "cvv",
        "cvc",
        "cardnumber",
        "ssn",
        "jwt",
        "sid",
        "session",
        "sessionid",
        "signature",
        "credential",
        "credentials",
    ];
    const ENDS: &[&str] = &[
        "password",
        "passphrase",
        "secret",
        "secretkey",
        "token",
        "apikey",
        "accesskey",
        "privatekey",
    ];
    let plain: String = name.chars().filter(char::is_ascii_alphanumeric).collect();
    let plain = plain.to_ascii_lowercase();
    WHOLE.contains(&plain.as_str()) || ENDS.iter().any(|end| plain.ends_with(end))
}

/// Whether `value` is a secret that is written out instead of as `{{NAME}}`.
fn is_secret(name: &str, value: &str) -> bool {
    const STARTS: &[&str] = &[
        "sk_live_",
        "sk_test_",
        "rk_live_",
        "rk_test_",
        "sk-",
        "ghp_",
        "gho_",
        "ghs_",
        "ghu_",
        "github_pat_",
        "AKIA",
        "ASIA",
        "AIza",
        "xoxb-",
        "xoxp-",
        "eyJ",
    ];
    let looks = |word: &str| word.len() >= 20 && STARTS.iter().any(|s| word.starts_with(s));
    let named = is_secret_name(name) && !value.trim().is_empty() && !value.contains("{{");
    named || value.split([' ', ';', ',', '=', '"']).any(looks)
}

fn secret_in_form(text: &str) -> Option<String> {
    let mut pairs = text.split('&').filter_map(|pair| pair.split_once('='));
    let (name, _) = pairs.find(|(name, value)| is_secret(name, value))?;
    Some(name.to_owned())
}

fn secret_in_json(json: &Value, name: &str) -> Option<String> {
    match json {
        Value::Object(members) => members.iter().find_map(|(n, v)| secret_in_json(v, n)),
        Value::Array(items) => items.iter().find_map(|item| secret_in_json(item, name)),
        Value::String(text) | Value::Number(text) => is_secret(name, text).then(|| name.to_owned()),
        Value::Null | Value::Bool(_) => None,
    }
}

// ---- Checking an answer ----------------------------------------------------

/// The value for a field that only has to be there and not empty.
pub const ANY: &str = "any";

impl Expect {
    /// Read `total=number`, or `total` for any value.
    pub fn field(text: &str) -> Result<(String, String), String> {
        let (path, value) = text.split_once('=').unwrap_or((text, ANY));
        match path.trim() {
            "" => Err("--expect needs a field, such as total=number".to_owned()),
            path => Ok((path.to_owned(), value.trim().to_owned())),
        }
    }

    /// Everything that is wrong with an answer.
    pub fn problems(&self, answer: &Answer) -> Vec<String> {
        let mut problems = Vec::new();
        match self.status {
            Some(status) if status != answer.status => problems.push(format!("expected {status}")),
            None if !(200..300).contains(&answer.status) => {
                problems.push("expected 200".to_owned());
            }
            _ => {}
        }
        // An error has other fields, so they would only repeat the problem.
        if problems.is_empty() && !self.fields.is_empty() {
            match json(answer) {
                Some(json) => problems.extend(
                    self.fields
                        .iter()
                        .filter_map(|(path, wanted)| problem(&json, path, wanted)),
                ),
                None => problems.push(match answer.header("content-type") {
                    Some(kind) => format!("the answer is not JSON but {kind}"),
                    None => "the answer is not JSON".to_owned(),
                }),
            }
        }
        problems.extend(self.slow(answer));
        problems
    }

    /// Set if the answer took too long.
    pub fn slow(&self, answer: &Answer) -> Option<String> {
        let most = self.milliseconds?;
        let took = answer.time.as_millis();
        (took > most.into()).then(|| format!("took {took} ms, expected at most {most} ms"))
    }

    /// `200 · total=number · 500 ms`
    pub fn describe(&self) -> String {
        let status = self.status.unwrap_or(200).to_string();
        let fields = self
            .fields
            .iter()
            .map(|(path, value)| match value.as_str() {
                ANY => path.clone(),
                value => format!("{path}={value}"),
            });
        let time = self.milliseconds.map(|time| format!("at most {time} ms"));
        let all: Vec<String> = [status].into_iter().chain(fields).chain(time).collect();
        all.join(" · ")
    }
}

pub fn json(answer: &Answer) -> Option<Value> {
    Value::parse(&String::from_utf8_lossy(&answer.body)).ok()
}

/// Why the field at `path` is not what `wanted` says.
fn problem(json: &Value, path: &str, wanted: &str) -> Option<String> {
    if wanted == ANY {
        return api::empty(json, path).map(|problem| format!("{problem}, expected a value"));
    }
    let (expected, is_right): (String, fn(&Value) -> bool) = match wanted {
        "number" => ("a number".into(), |v| matches!(v, Value::Number(_))),
        "text" => ("a text".into(), |v| matches!(v, Value::String(_))),
        "boolean" => ("true or false".into(), |v| matches!(v, Value::Bool(_))),
        "list" => ("a list".into(), |v| matches!(v, Value::Array(_))),
        "object" => ("an object".into(), |v| matches!(v, Value::Object(_))),
        exact => {
            let exact = Value::parse(exact).unwrap_or_else(|_| Value::String(exact.to_owned()));
            return match api::field(json, path) {
                Ok((_, value)) if equal(value, &exact) => None,
                Ok((name, value)) => Some(format!(
                    "{} is {}, expected {}",
                    or_answer(&name),
                    short(value),
                    short(&exact)
                )),
                Err(problem) => Some(format!("{problem}, expected {}", short(&exact))),
            };
        }
    };
    match api::field(json, path) {
        Ok((_, value)) if is_right(value) => None,
        Ok((name, value)) => Some(format!(
            "{} is {}, expected {expected}",
            or_answer(&name),
            short(value)
        )),
        Err(problem) => Some(format!("{problem}, expected {expected}")),
    }
}

/// The field `.` is the whole answer.
fn or_answer(name: &str) -> &str {
    match name {
        "" => "the answer",
        name => name,
    }
}

/// `2` and `2.0` are the same number.
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => {
            a == b || a.parse::<f64>().is_ok_and(|a| b.parse() == Ok(a))
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b))
        }
        (Value::Object(a), Value::Object(m)) => {
            a.len() == m.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| equal(v, w)))
        }
        _ => a == b,
    }
}

fn short(value: &Value) -> String {
    match value {
        Value::Array(items) if !items.is_empty() => "a list".to_owned(),
        Value::Object(members) if !members.is_empty() => "an object".to_owned(),
        value => {
            let text = value.write("");
            match text.chars().count() > 60 {
                true => text.chars().take(60).chain("…\"".chars()).collect(),
                false => text,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    fn answer(status: u16, body: &str) -> Answer {
        Answer {
            status,
            headers: vec![("Content-Type".into(), "text/html".into())],
            body: body.into(),
            time: Duration::from_millis(700),
        }
    }

    #[test]
    fn reads_and_writes_a_request() {
        let body = Body::parse(r#"{"id": 5, "note": "{{NOTE}}"}"#.to_owned());
        let mut request = Request::parse("orders?full=1", Some(body)).unwrap();
        assert_eq!(
            (request.method.as_str(), request.path.as_str()),
            ("POST", "/orders?full=1")
        );
        request.headers = vec![("Authorization".into(), "Bearer {{TOKEN}}".into())];
        request.expect = Expect {
            status: Some(201),
            fields: vec![
                Expect::field("total=number").unwrap(),
                Expect::field("id").unwrap(),
            ],
            milliseconds: Some(500),
        };
        assert_eq!(Request::read(&request.write()), Ok(request.clone()));
        assert_eq!(
            request.expect.describe(),
            "201 · total=number · id · at most 500 ms"
        );
        assert_eq!(request.variables(), ["TOKEN", "NOTE"]);
        let path = |text: &str| Request::parse(text, None).map(|r| r.path);
        assert_eq!(
            path("get http://localhost:3000/a?b=1#c"),
            Ok("/a?b=1".into())
        );
        assert_eq!(path("http://127.0.0.1:3000"), Ok("/".into()));
        for text in [
            "",
            "C:/Program Files/Git/a",
            "C:/Git/a",
            "GET /a b",
            "G3T /a",
            "GET https://example.com/a",
        ] {
            assert!(path(text).is_err(), "{text}");
        }
    }

    #[test]
    fn fills_in_variables() {
        let body = Body::parse(r#"{"name": "{{NAME}}"}"#.to_owned());
        let mut request = Request::parse("/a/{{ID}}/ü%20{{x-y}}", Some(body)).unwrap();
        let value = |name: &str| (name != "NO").then(|| format!("\"{name}\""));
        let filled = request.filled(value).unwrap();
        assert_eq!(filled.path, "/a/%22ID%22/%C3%BC%20%7B%7Bx-y%7D%7D");
        let Some(Body::Json(json)) = &filled.body else {
            panic!("not JSON");
        };
        assert_eq!(json.get("name").and_then(Value::as_str), Some("\"NAME\""));
        assert_eq!(
            filled.headers,
            [("Content-Type".into(), "application/json".into())]
        );
        request.path = "/{{NO}}".to_owned();
        assert_eq!(request.filled(value), Err("NO is not set".to_owned()));
        request.path = "/{{LINE}}".to_owned();
        assert!(request.filled(|_| Some("a\r\nb: c".to_owned())).is_err());
    }

    #[test]
    fn finds_secrets_that_are_written_out() {
        let secret = |path: &str, header: &str, body: &str| {
            let body = (!body.is_empty()).then(|| Body::parse(body.to_owned()));
            let mut request = Request::parse(path, body).unwrap();
            let header = header
                .split_once(':')
                .map(|(n, v)| (n.to_owned(), v.trim().to_owned()));
            request.headers.extend(header);
            request.secret()
        };
        assert!(secret("/a", "Authorization: Bearer abc", "").is_some());
        assert!(secret("/a", "X-Api-Key: abc", "").is_some());
        assert!(secret("/a", "X-Shop: ghp_0123456789012345678901", "").is_some());
        assert!(secret("/a?access_token=abc", "", "").is_some());
        assert!(secret("/a", "", r#"{"user": {"password": "tea"}}"#).is_some());
        assert!(secret("/a", "", "name=mina&pin=1234").is_some());
        assert_eq!(
            secret("/a?page=2", "Authorization: Bearer {{TOKEN}}", ""),
            None
        );
        assert_eq!(
            secret("/a", "", r#"{"password": "{{PASSWORD}}", "pin": null}"#),
            None
        );
        assert_eq!(secret("/a", "Accept: text/html", "name=mina"), None);
    }

    #[test]
    fn checks_an_answer() {
        let body =
            r#"{"total": null, "count": 2.0, "paid": true, "items": [{"id": "a"}], "note": ""}"#;
        let problems = |status, fields: &[&str], got| {
            let expect = Expect {
                status,
                fields: fields.iter().map(|f| Expect::field(f).unwrap()).collect(),
                milliseconds: None,
            };
            expect.problems(&got)
        };
        let good = [
            "count=2",
            "count=number",
            "paid=true",
            "items=list",
            "items.0.id=a",
            "paid",
            "total=null",
        ];
        assert_eq!(problems(None, &good, answer(200, body)), [""; 0]);
        assert_eq!(
            problems(
                None,
                &[
                    "total=number",
                    "items[1].id",
                    "note",
                    "paid=text",
                    "count=3"
                ],
                answer(204, body)
            ),
            [
                "total is null, expected a number",
                "items.1 is missing, expected a value",
                "note is an empty text, expected a value",
                "paid is true, expected a text",
                "count is 2.0, expected 3",
            ]
        );
        assert_eq!(
            problems(None, &["total=number"], answer(500, "")),
            ["expected 200"]
        );
        assert_eq!(problems(Some(404), &[], answer(200, "")), ["expected 404"]);
        assert_eq!(
            problems(None, &["a"], answer(200, "<p>")),
            ["the answer is not JSON but text/html"]
        );
        assert_eq!(
            problems(None, &[".=object"], answer(200, "[]")),
            ["the answer is [], expected an object"]
        );
        let expect = Expect {
            milliseconds: Some(500),
            ..Expect::default()
        };
        assert_eq!(
            expect.problems(&answer(200, "")),
            ["took 700 ms, expected at most 500 ms"]
        );
    }
}
