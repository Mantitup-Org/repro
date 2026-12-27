//! Run a command the user gave, and make its output independent of folders.

use std::path::Path;
use std::process::Command;

use crate::runner;

/// Variables npm and most tools need to find their settings and caches.
pub const TOOL_ENVIRONMENT: &[&str] = &["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"];

/// A command line run by the system shell in `dir`. Tools are asked for
/// plain, non-interactive output.
pub fn shell(line: &str, dir: &Path, env: &[String]) -> Command {
    let mut command = tool(if cfg!(windows) { "cmd" } else { "sh" }, env);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // `cmd /s /c "..."` runs the text between the outer quotes as typed.
        command.raw_arg(format!("/d /s /c \"{line}\""));
    }
    #[cfg(not(windows))]
    command.args(["-c", line]);
    command.current_dir(dir);
    command
}

/// Let a command that starts an app use the tools of its packages by name, as
/// a script of `package.json` can.
pub fn use_packages(command: &mut Command, dir: &Path) {
    let programs = dir.join("node_modules").join(".bin");
    if programs.is_dir() {
        runner::put_on_path(command, &programs);
    }
}

/// `program` with the tool environment, the names in `env`, and settings
/// that keep tools from waiting for input or printing colors.
pub fn tool(program: &str, env: &[String]) -> Command {
    let names: Vec<&str> = TOOL_ENVIRONMENT
        .iter()
        .copied()
        .chain(env.iter().map(String::as_str))
        .collect();
    let mut command = runner::command(program, &names);
    command
        .env("CI", "1")
        .env("NO_COLOR", "1")
        .env("FORCE_COLOR", "0")
        .env("NEXT_TELEMETRY_DISABLED", "1");
    command
}

/// Output without color codes, and with the folders it ran in removed, so
/// that the same failure reads the same in every copy of the project.
pub fn clean(output: &str, dirs: &[&Path]) -> String {
    let mut text = strip_colors(output);
    for dir in dirs {
        let native = dir.to_string_lossy().into_owned();
        let forward = native.replace('\\', "/");
        let url = format!("file:///{}", forward.trim_start_matches('/'));
        // Node.js encodes spaces and other characters in file URLs.
        let encoded = format!("file:///{}", url_encode(forward.trim_start_matches('/')));
        for prefix in [encoded, url, forward, native] {
            for separator in ["/", "\\"] {
                text = text.replace(&format!("{prefix}{separator}"), "");
            }
            text = text.replace(&prefix, ".");
        }
    }
    text
}

/// Percent-encode a path the way file URLs spell it.
fn url_encode(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn strip_colors(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            // Parameters, then one final letter.
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// `text` without line and column numbers such as `:12:5` or `(12,5)`.
pub fn without_positions(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < bytes.len() {
        let digits = |from: usize| {
            bytes[from..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count()
        };
        if bytes[i] == b':' && digits(i + 1) > 0 {
            let mut end = i + 1 + digits(i + 1);
            if bytes.get(end) == Some(&b':') && digits(end + 1) > 0 {
                end += 1 + digits(end + 1);
            }
            i = end;
            continue;
        }
        if bytes[i] == b'(' && digits(i + 1) > 0 {
            let first = i + 1 + digits(i + 1);
            if matches!(bytes.get(first), Some(b',' | b':')) && digits(first + 1) > 0 {
                let second = first + 1 + digits(first + 1);
                if bytes.get(second) == Some(&b')') {
                    i = second + 1;
                    continue;
                }
            }
        }
        let c = text[i..].chars().next().expect("inside the text");
        out.push(c);
        i += c.len_utf8();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_colors_folders_and_positions() {
        let dir = Path::new(r"C:\Temp\repro-1-0");
        let output = "\u{1b}[31mError\u{1b}[39m in C:/Temp/repro-1-0/src/a.ts:3:7 \
                      and file:///C:/Temp/repro-1-0/src/b.js";
        let cleaned = clean(output, &[dir]);
        assert_eq!(cleaned, "Error in src/a.ts:3:7 and src/b.js");
        assert_eq!(
            without_positions(&cleaned),
            "Error in src/a.ts and src/b.js"
        );
        assert_eq!(without_positions("a.ts(12,5): x at 10:30"), "a.ts: x at 10");
        let spaced = Path::new(r"C:\My Files\repro-1-0");
        let output = "at f (file:///C:/My%20Files/repro-1-0/src/c.js:1:2)";
        assert_eq!(clean(output, &[spaced]), "at f (src/c.js:1:2)");
        assert_eq!(
            without_positions("Unexpected token (3:4)"),
            "Unexpected token "
        );
    }
}
