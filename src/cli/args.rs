//! Turn command-line arguments into a command.

use std::path::PathBuf;

pub const USAGE: &str = "\
Usage:
  repro demo
  repro reduce <project> <failure> --out <folder> [options]

The failure to keep, one of:
  --diagnostic <code>     A TypeScript error, such as TS2322
  --run <command>         An uncaught error from a command, such as \"node src/index.js\"
  --test <name>           A failing Vitest or Jest test, by its name or part of it
  --build <command>       A failing build, such as \"npm run build\"

Options for reduce:
  --out <folder>          A new folder for the reproduction, outside the project
  --pick <number>         Which failure to keep when several match
  --project <file>        TypeScript configuration file [tsconfig.json]
  --install               Verify with a fresh `npm ci` (uses the network)
  --keep-dependencies     Do not remove dependencies from package.json
  --env <name>            Pass this environment variable to commands (repeatable)
  --time-limit <seconds>  Stop searching and keep the best result [600]
  --timeout <seconds>     Longest single check [60]
  --jobs <number>         Candidates to try at once [half the CPU cores, up to 4]";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Demo,
    Reduce(ReduceOptions),
    Help,
    Version,
}

/// What kind of failure to keep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A TypeScript error code, such as `TS2322`.
    Diagnostic(String),
    /// A command that crashes.
    Run(String),
    /// Part of a failing test's name.
    Test(String),
    /// A build command that fails.
    Build(String),
}

#[derive(Debug, PartialEq, Eq)]
pub struct ReduceOptions {
    pub project: PathBuf,
    pub target: Target,
    pub out: PathBuf,
    /// Counted from one, as printed.
    pub pick: Option<usize>,
    pub config: String,
    pub install: bool,
    pub time_limit: u64,
    pub timeout: u64,
    pub jobs: usize,
    pub keep_dependencies: bool,
    /// Environment variables commands may see.
    pub env: Vec<String>,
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
    let (mut project, mut target, mut out, mut pick) = (None, None, None, None);
    let mut keep_dependencies = false;
    let mut env = Vec::new();
    let mut config = "tsconfig.json".to_owned();
    let mut install = false;
    let (mut time_limit, mut timeout) = (600, 60);
    let mut jobs = default_jobs();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--diagnostic" => set(&mut target, Target::Diagnostic(parse_code(&value()?)?))?,
            "--run" => set(&mut target, Target::Run(non_empty(&arg, value()?)?))?,
            "--test" => set(&mut target, Target::Test(non_empty(&arg, value()?)?))?,
            "--build" => set(&mut target, Target::Build(non_empty(&arg, value()?)?))?,
            "--keep-dependencies" => keep_dependencies = true,
            "--env" => env.push(value()?),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--pick" => pick = Some(parse_number(&arg, &value()?)? as usize),
            "--project" => config = value()?.replace('\\', "/"),
            "--install" => install = true,
            "--time-limit" => time_limit = parse_number(&arg, &value()?)?,
            "--timeout" => timeout = parse_number(&arg, &value()?)?,
            "--jobs" => jobs = parse_jobs(&value()?)?,
            option if option.starts_with('-') => return Err(format!("Unknown option: {option}")),
            path if project.is_none() => project = Some(PathBuf::from(path)),
            extra => return Err(format!("Unexpected argument: {extra}")),
        }
    }
    Ok(Command::Reduce(ReduceOptions {
        project: project.ok_or("Choose a project folder.")?,
        target: target.ok_or("Choose the failure with --diagnostic, --run, --test or --build.")?,
        out: out.ok_or("Choose a new folder with --out.")?,
        pick,
        config,
        install,
        time_limit,
        timeout,
        jobs,
        keep_dependencies,
        env,
    }))
}

fn set(target: &mut Option<Target>, value: Target) -> Result<(), String> {
    match target.replace(value) {
        Some(_) => Err("Choose only one of --diagnostic, --run, --test and --build.".to_owned()),
        None => Ok(()),
    }
}

fn non_empty(option: &str, value: String) -> Result<String, String> {
    match value.trim().is_empty() {
        true => Err(format!("{option} needs a value")),
        false => Ok(value),
    }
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

/// Each job runs its own compiler. Half the cores leaves room for the rest
/// of the machine, and more than four rarely helps.
fn default_jobs() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    (cores / 2).clamp(1, 4)
}

fn parse_jobs(text: &str) -> Result<usize, String> {
    match text.parse() {
        Ok(jobs @ 1..=64) => Ok(jobs),
        _ => Err("--jobs needs a whole number from 1 to 64".to_owned()),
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
        assert_eq!(options.target, Target::Diagnostic("TS2322".into()));
        assert_eq!(options.out, PathBuf::from("./small"));
        assert_eq!(options.pick, Some(2));
        assert_eq!(options.config, "tsconfig.json");
        assert!(!options.install);
        assert!((1..=4).contains(&options.jobs));
        let parsed = parse_text("reduce a --diagnostic 1 --out b --jobs 7");
        assert!(matches!(
            parsed,
            Ok(Command::Reduce(ReduceOptions { jobs: 7, .. }))
        ));
    }

    #[test]
    fn reads_each_kind_of_failure() {
        let parse_args = |args: &[&str]| parse(args.iter().map(|a| (*a).to_owned()));
        let Ok(Command::Reduce(options)) = parse_args(&[
            "reduce",
            "app",
            "--run",
            "node src/index.js",
            "--out",
            "o",
            "--env",
            "API_URL",
            "--keep-dependencies",
        ]) else {
            panic!("not parsed");
        };
        assert_eq!(options.target, Target::Run("node src/index.js".into()));
        assert_eq!(options.env, ["API_URL"]);
        assert!(options.keep_dependencies);
        for (option, expected) in [
            ("--test", Target::Test("cart totals".into())),
            ("--build", Target::Build("cart totals".into())),
        ] {
            let parsed = parse_args(&["reduce", "app", option, "cart totals", "--out", "o"]);
            let Ok(Command::Reduce(options)) = parsed else {
                panic!("{option} not parsed");
            };
            assert_eq!(options.target, expected);
        }
    }

    #[test]
    fn explains_incorrect_arguments() {
        for (text, expected) in [
            ("", "Choose a command"),
            ("demo now", "Unexpected argument: now"),
            ("reduce --diagnostic 1 --out a", "project folder"),
            ("reduce a --out b", "--diagnostic, --run, --test or --build"),
            ("reduce a --diagnostic 1 --build x --out b", "only one"),
            ("reduce a --diagnostic 1", "--out"),
            ("reduce a --diagnostic", "needs a value"),
            ("reduce a --diagnostic TSX", "not a TypeScript error code"),
            ("reduce a --pick 0", "whole number"),
            ("reduce a --fast", "Unknown option: --fast"),
            ("reduce a --jobs 0", "--jobs needs a whole number"),
        ] {
            let message = parse_text(text).unwrap_err();
            assert!(message.contains(expected), "{text}: {message}");
        }
    }
}
