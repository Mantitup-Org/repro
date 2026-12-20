//! Turn command-line arguments into a command.

use std::path::PathBuf;

pub const USAGE: &str = "\
Usage:
  repro demo
  repro reduce <project> --diagnostic <code> --out <folder> [options]

Options for reduce:
  --diagnostic <code>     The TypeScript error to keep, such as TS2322
  --out <folder>          A new folder for the reproduction, outside the project
  --pick <number>         Which error to keep when several have the same code
  --project <file>        Configuration file in the project [tsconfig.json]
  --install               Verify with a fresh `npm ci` (uses the network)
  --time-limit <seconds>  Stop searching and keep the best result [600]
  --timeout <seconds>     Longest single compiler run [60]";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Demo,
    Reduce(ReduceOptions),
    Help,
    Version,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReduceOptions {
    pub project: PathBuf,
    pub diagnostic: String,
    pub out: PathBuf,
    /// Counted from one, as printed.
    pub pick: Option<usize>,
    pub config: String,
    pub install: bool,
    pub time_limit: u64,
    pub timeout: u64,
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let command = match args.next().as_deref() {
        Some("demo") => Command::Demo,
        Some("reduce") => return parse_reduce(args),
        Some("help" | "--help" | "-h") => Command::Help,
        Some("--version" | "-V") => Command::Version,
        Some(other) => return Err(format!("Unknown command: {other}")),
        None => return Err("Choose a command.".to_owned()),
    };
    match args.next() {
        Some(extra) => Err(format!("Unexpected argument: {extra}")),
        None => Ok(command),
    }
}

fn parse_reduce(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let (mut project, mut diagnostic, mut out, mut pick) = (None, None, None, None);
    let mut config = "tsconfig.json".to_owned();
    let mut install = false;
    let (mut time_limit, mut timeout) = (600, 60);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--diagnostic" => diagnostic = Some(parse_code(&value()?)?),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--pick" => pick = Some(parse_number(&arg, &value()?)? as usize),
            "--project" => config = value()?.replace('\\', "/"),
            "--install" => install = true,
            "--time-limit" => time_limit = parse_number(&arg, &value()?)?,
            "--timeout" => timeout = parse_number(&arg, &value()?)?,
            option if option.starts_with('-') => return Err(format!("Unknown option: {option}")),
            path if project.is_none() => project = Some(PathBuf::from(path)),
            extra => return Err(format!("Unexpected argument: {extra}")),
        }
    }
    Ok(Command::Reduce(ReduceOptions {
        project: project.ok_or("Choose a project folder.")?,
        diagnostic: diagnostic.ok_or("Choose an error with --diagnostic.")?,
        out: out.ok_or("Choose a new folder with --out.")?,
        pick,
        config,
        install,
        time_limit,
        timeout,
    }))
}

/// Accept `TS2322`, `ts2322` and `2322`.
fn parse_code(text: &str) -> Result<String, String> {
    let upper = text.to_ascii_uppercase();
    let digits = upper.strip_prefix("TS").unwrap_or(&upper);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("{text} is not a TypeScript error code"));
    }
    Ok(format!("TS{digits}"))
}

/// Up to a day, which also keeps deadlines within range.
fn parse_number(option: &str, text: &str) -> Result<u64, String> {
    match text.parse() {
        Ok(number @ 1..=86_400) => Ok(number),
        _ => Err(format!("{option} needs a whole number from 1 to 86400")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_text(text: &str) -> Result<Command, String> {
        parse(text.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn reads_the_documented_command() {
        let parsed = parse_text("reduce ./shop --diagnostic ts2322 --out ./small --pick 2");
        let Ok(Command::Reduce(options)) = parsed else {
            panic!("{parsed:?}");
        };
        assert_eq!(options.project, PathBuf::from("./shop"));
        assert_eq!(options.diagnostic, "TS2322");
        assert_eq!(options.out, PathBuf::from("./small"));
        assert_eq!(options.pick, Some(2));
        assert_eq!(options.config, "tsconfig.json");
        assert!(!options.install);
    }

    #[test]
    fn explains_incorrect_arguments() {
        for (text, expected) in [
            ("", "Choose a command"),
            ("demo now", "Unexpected argument: now"),
            ("reduce --diagnostic 1 --out a", "project folder"),
            ("reduce a --out b", "--diagnostic"),
            ("reduce a --diagnostic 1", "--out"),
            ("reduce a --diagnostic", "needs a value"),
            ("reduce a --diagnostic TSX", "not a TypeScript error code"),
            ("reduce a --pick 0", "whole number"),
            ("reduce a --fast", "Unknown option: --fast"),
        ] {
            let message = parse_text(text).unwrap_err();
            assert!(message.contains(expected), "{text}: {message}");
        }
    }
}
