//! A compiler that stays loaded in one workspace between requests.
//!
//! Starting `tsc` costs about a second with TypeScript 5. The server keeps
//! the compiler and parsed libraries in memory and answers a check in a few
//! milliseconds. With TypeScript 7 it only outlines files, because `tsc` is
//! already fast there.

use std::io;
use std::path::{Path, PathBuf};

use super::Compiler;
use super::check;
use super::outline::Outline;
use crate::oracle::Check;
use crate::runner::Session;

/// The helper's status for "this TypeScript cannot check here".
const UNSUPPORTED: i32 = 64;
/// Failures in a row before the server is no longer asked.
const MAX_FAILURES: usize = 3;

pub struct Server<'a> {
    compiler: &'a Compiler,
    dir: PathBuf,
    session: Session,
    can_check: bool,
    failures: usize,
}

impl<'a> Server<'a> {
    pub(super) fn new(compiler: &'a Compiler, dir: &Path, session: Session) -> Self {
        Self {
            compiler,
            dir: dir.to_owned(),
            session,
            can_check: true,
            failures: 0,
        }
    }

    pub fn can_check(&self) -> bool {
        self.can_check && self.failures < MAX_FAILURES
    }

    /// Stop using the server for checks. Outlines are still asked for.
    pub fn stop_checking(&mut self) {
        self.can_check = false;
    }

    /// The same report `tsc` would give, or `None` if there is no answer.
    pub fn check(&mut self) -> io::Result<Option<Check>> {
        if !self.can_check() {
            return Ok(None);
        }
        match self.session.request(r#"{"task":"check"}"#)? {
            Ok((UNSUPPORTED, _)) => {
                self.can_check = false;
                Ok(None)
            }
            Ok((code, stdout)) if code <= 2 => {
                self.failures = 0;
                let stdout = self.compiler.hide_paths(&self.dir, &stdout);
                Ok(Some(check::read(Some(code), &stdout, "")))
            }
            _ => {
                self.failures += 1;
                Ok(None)
            }
        }
    }

    /// The pieces of `file`, or why the server could not outline it.
    pub fn outline(&mut self, file: &str) -> io::Result<Result<Outline, String>> {
        if self.failures >= MAX_FAILURES {
            return Ok(Err("the compiler server failed".to_owned()));
        }
        let request = format!(
            r#"{{"task":"outline","file":{},"config":{}}}"#,
            json_string(&self.dir.join(file).to_string_lossy()),
            json_string(&self.dir.join(&self.compiler.config).to_string_lossy()),
        );
        Ok(match self.session.request(&request)? {
            Ok((0, stdout)) => Outline::parse(&stdout),
            Ok((_, message)) => Err(message.trim_end().to_owned()),
            Err(reason) => {
                self.failures += 1;
                Err(reason)
            }
        })
    }
}

fn json_string(text: &str) -> String {
    let mut json = String::from('"');
    for c in text.chars() {
        match c {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            c if u32::from(c) < 0x20 => json.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => json.push(c),
        }
    }
    json.push('"');
    json
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_paths_for_json() {
        assert_eq!(json_string(r#"C:\a "b"	"#), r#""C:\\a \"b\"\u0009""#);
    }
}
