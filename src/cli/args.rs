//! Turn command-line arguments into a command.

use std::path::PathBuf;

use repro::oracle::Runner;
use repro::oracle::api::{Expected, Request};

pub const USAGE: &str = "\
Usage:
  repro demo
  repro scan <project> [--all | --pick <numbers>] [--out <folder>] [options]
  repro reduce <project> <failure> --out <folder> [options]
  repro bisect <project> --good <commit> [--bad <commit>] <failure>
  repro dependencies <project> --from <commit|lockfile> <failure>
  repro crash <project> [<id>] --out <folder> [options]
  repro api add <request> | list | run [<numbers>] | remove <number>
  repro api reduce <number> --out <folder> [options]
  repro issue <reproduction>     Print a GitHub issue draft as Markdown
  repro mcp <project>            Serve local scans and reductions over stdio
  repro login | logout | whoami  Connect this computer to your Repro account
  repro share <reproduction> [--expires 1d|7d|30d|never] [--only <users>] [--yes]
  repro unshare <link>           Make a shared link stop working

bisect checks committed first-parent history up to --bad (default HEAD).
dependencies tests direct npm rollbacks offline. --install allows npm downloads.
Both accept --pick, --project, --timeout and --env. Use only trusted code.

scan finds the project's checks (TypeScript, Vitest or Jest, the build
script; for Python pytest or unittest, and mypy), runs them, lists every
failure and reduces the ones you choose.

crash shows an error of a running app again and reduces it. Start a Node.js app
with: node --require @mantitup/repro/catch server.js
For Python, save https://repro.mantitup.tech/pro-static/repro_catch.py in the
project and add `import repro_catch` where the app starts.
Without an id, it lists what was caught.

api saves requests to your app, such as \"GET /orders/5\", with what their answer
should be. `repro api run` starts the app, sends them and lists what is wrong.
`repro api reduce 2` shrinks the code behind the wrong answer to request 2.

The failure to keep, one of:
  --diagnostic <code>     A TypeScript error, such as TS2322
  --run <command>         An uncaught error from a command, such as \"node src/index.js\"
                          or \"python main.py\"
  --run <command> --wrong <text>
                          Wrong output, such as --wrong \"Total: NaN\"
  --run <command> --request <request> --status <code> | --empty <field>
                          A wrong API answer, such as --request \"GET /orders/5\"
                          with --status 500 or --empty customer.email
  --test <name>           A failing Vitest, Jest, pytest or unittest test, by its name,
                          part of it, or the whole line `scan` lists
  --build <command>       A failing build, such as \"npm run build\" or \"mypy .\"

Options for scan:
  --all                   Reduce every failure found
  --pick <numbers>        Reduce these failures, such as 1,3
  --out <folder>          A new folder for the reproductions [<project>-repro]
  --project <file>        Check only this TypeScript configuration
  --run <command>         Also run this command (repeatable)

Options for reduce:
  --out <folder>          A new folder for the reproduction, outside the project
  --pick <number>         Which failure to keep when several match
  --project <file>        TypeScript configuration file [tsconfig.json]
  --record                With --run, call the real API once, then use the same
                          answers offline. Passwords and tokens are not saved

Options for crash:
  --out <folder>          A new folder for the reproduction, outside the project
  --run <command>         Start the app this way, such as \"node src/server.js\"
  --header <name: value>  Replace a header of the request, such as a test sign-in
                          (repeatable)

Options for api, which works in the current folder:
  --dir <folder>          The project, if it is another folder
  add --status <code>     The status it should have [200 to 299]
  add --expect <field>    This field of the JSON answer is not empty (repeatable)
  add --expect <field>=<value>
                          It has this value, or this type: number, text, boolean,
                          list or object, such as --expect total=number
  add --within <seconds>  The longest it may take, such as 0.5
  add --header <name: value>, --body <text | @file>
                          Write a password or token as {{NAME}}. It is read from
                          the environment variable NAME and never saved
  run --run <command>     Start the app this way, now and next time. {port} stands
                          for a free port, which PORT holds too
  run --url <address>     Use an app that already runs, such as http://localhost:3000
  run --env <name>, --timeout <seconds>
  reduce --out <folder>   A new folder for the reproduction, outside the project
  reduce --run <command>  Start the app this way. It needs a command that starts the
                          server directly, such as \"node src/server.js\"

Options for the other commands:
  --install               Verify with a fresh `npm ci`, or `pip install` into a new
                          virtual environment (uses the network)
  --keep-dependencies     Do not remove dependencies from package.json or from
                          requirements files and pyproject.toml
  --env <name>            Pass this environment variable to commands (repeatable)
  --time-limit <seconds>  Stop searching and keep the best result [600]
  --timeout <seconds>     Longest single check [60]
  --jobs <number>         Candidates to try at once [half the CPU cores, up to 4]

Repro is free software under the GNU AGPL v3.0, and comes with no warranty.
Copyright (c) 2026 Mantitup and the Repro contributors.
Source code: https://github.com/Mantitup-Org/repro";

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Demo,
    Cloud,
    Share(super::cloud::ShareOptions),
    Unshare(String),
    Login,
    Logout,
    Whoami,
    Investigate(Investigation),
    Issue(PathBuf),
    Mcp(PathBuf),
    Scan(ScanOptions),
    Reduce(ReduceOptions),
    Crash(super::crash::CrashOptions),
    Api(super::api::ApiOptions),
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
    /// A command that prints this wrong text.
    Output { line: String, wrong: String },
    /// A command that gets this wrong answer from an API.
    Request { line: String, request: Request },
    /// Part of a failing test's name.
    Test(String),
    /// A build command that fails.
    Build(String),
}

/// Settings shared by `scan` and `reduce`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub install: bool,
    pub time_limit: u64,
    pub timeout: u64,
    pub jobs: usize,
    pub keep_dependencies: bool,
    /// Environment variables commands may see.
    pub env: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            install: false,
            time_limit: 600,
            timeout: 60,
            jobs: default_jobs(),
            keep_dependencies: false,
            env: Vec::new(),
        }
    }
}

impl Settings {
    /// Read `arg` if it is a shared setting. Returns whether it was one.
    pub fn read(
        &mut self,
        arg: &str,
        value: &mut dyn FnMut() -> Result<String, String>,
    ) -> Result<bool, String> {
        match arg {
            "--install" => self.install = true,
            "--keep-dependencies" => self.keep_dependencies = true,
            "--env" => self.env.push(value()?),
            "--time-limit" => self.time_limit = parse_number(arg, &value()?)?,
            "--timeout" => self.timeout = parse_number(arg, &value()?)?,
            "--jobs" => self.jobs = parse_jobs(&value()?)?,
            _ => return Ok(false),
        }
        Ok(true)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReduceOptions {
    pub project: PathBuf,
    pub target: Target,
    pub out: PathBuf,
    /// Counted from one, as printed.
    pub pick: Option<usize>,
    pub config: String,
    /// The exact failure to keep, from a scan. Not a command-line option.
    pub exact: Option<String>,
    /// The test runner that reported the failure, from a scan. Not an option
    /// either.
    pub runner: Option<Runner>,
    /// Record the command's API answers and use them in every check.
    pub record: bool,
    /// Use what was saved when a running app failed. Not an option either.
    pub crash: Option<super::crash::Crash>,
    pub settings: Settings,
}

/// Which failures a scan reduces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Ask in a terminal; otherwise only list them.
    Ask,
    All,
    /// Counted from one, as printed.
    Numbers(Vec<usize>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanOptions {
    pub project: PathBuf,
    pub out: Option<PathBuf>,
    pub choice: Choice,
    /// Check only this TypeScript configuration.
    pub config: Option<String>,
    /// More commands to run.
    pub run: Vec<String>,
    pub settings: Settings,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Investigation {
    pub check: ReduceOptions,
    pub source: Source,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Source {
    History { good: String, bad: String },
    Dependencies(PathBuf),
}

pub fn parse(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let command = match args.next().as_deref() {
        Some("demo") => Command::Demo,
        Some("cloud") => Command::Cloud,
        Some("share") => return parse_share(args),
        Some("unshare") => {
            let link = args.next().ok_or("Choose the link to remove.")?;
            if link.starts_with('-') {
                return Err(format!("Unknown option: {link}"));
            }
            Command::Unshare(link)
        }
        Some("login") => Command::Login,
        Some("logout") => Command::Logout,
        Some("whoami") => Command::Whoami,
        Some(name @ ("reduce" | "bisect" | "dependencies")) => return parse_check(name, args),
        Some(name @ ("issue" | "mcp")) => {
            let path = args.next().ok_or("Choose a folder.")?;
            if matches!(path.as_str(), "-h" | "--help") {
                return Ok(Command::Help);
            }
            if path.starts_with('-') {
                return Err(format!("Unknown option: {path}"));
            }
            if name == "issue" {
                Command::Issue(path.into())
            } else {
                Command::Mcp(path.into())
            }
        }
        Some("scan") => return parse_scan(args),
        Some("crash") => return parse_crash(args),
        Some("api") => return super::api::parse(args),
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

fn parse_check(name: &str, mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let (mut good, mut from) = (None, None);
    let mut bad = "HEAD".to_owned();
    let (mut project, mut target, mut out, mut pick) = (None, None, None, None);
    let mut config = "tsconfig.json".to_owned();
    let mut settings = Settings::default();
    let mut record = false;
    let mut wrong = Wrong::default();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--wrong" => wrong.text = Some(non_empty(&arg, value()?)?),
            "--request" | "--status" | "--empty" | "--record" if name != "reduce" => {
                return Err(format!("{arg} is only for reduce"));
            }
            "--request" => wrong.request = Some(non_empty(&arg, value()?)?),
            "--status" => wrong.status = Some(parse_status(&value()?)?),
            "--empty" => wrong.empty = Some(non_empty(&arg, value()?)?),
            "--record" => record = true,
            "--diagnostic" => set(&mut target, Target::Diagnostic(parse_code(&value()?)?))?,
            "--run" => set(&mut target, Target::Run(non_empty(&arg, value()?)?))?,
            "--test" => set(&mut target, Target::Test(non_empty(&arg, value()?)?))?,
            "--build" => set(&mut target, Target::Build(non_empty(&arg, value()?)?))?,
            "--good" if name == "bisect" => good = Some(non_empty(&arg, value()?)?),
            "--bad" if name == "bisect" => bad = non_empty(&arg, value()?)?,
            "--from" if name == "dependencies" => from = Some(PathBuf::from(value()?)),
            "--out" if name == "reduce" => out = Some(PathBuf::from(value()?)),
            "--time-limit" | "--jobs" | "--keep-dependencies" if name != "reduce" => {
                return Err(format!("{arg} is only for reduction"));
            }
            "--pick" => pick = Some(parse_number(&arg, &value()?)? as usize),
            "--project" => config = value()?.replace('\\', "/"),
            _ if settings.read(&arg, &mut value)? => {}
            option if option.starts_with('-') => return Err(format!("Unknown option: {option}")),
            path if project.is_none() => project = Some(PathBuf::from(path)),
            extra => return Err(format!("Unexpected argument: {extra}")),
        }
    }
    let project = project.ok_or("Choose a project folder.")?;
    let target = target.ok_or("Choose the failure with --diagnostic, --run, --test or --build.")?;
    if record && !matches!(target, Target::Run(_)) {
        return Err("--record needs a command with --run.".to_owned());
    }
    let target = wrong.apply(target)?;
    let check = ReduceOptions {
        project,
        record: record || matches!(target, Target::Request { .. }),
        target,
        out: if name == "reduce" {
            out.ok_or("Choose a new folder with --out.")?
        } else {
            PathBuf::new()
        },
        pick,
        config,
        exact: None,
        runner: None,
        crash: None,
        settings,
    };
    let source = match name {
        "bisect" => Source::History {
            good: good.ok_or("Choose a known passing commit with --good.")?,
            bad,
        },
        "dependencies" => Source::Dependencies(
            from.ok_or("Choose an older npm lockfile or Git commit with --from.")?,
        ),
        _ => return Ok(Command::Reduce(check)),
    };
    Ok(Command::Investigate(Investigation { check, source }))
}

/// What is wrong about a command that does not crash.
#[derive(Default)]
struct Wrong {
    text: Option<String>,
    request: Option<String>,
    status: Option<u16>,
    empty: Option<String>,
}

impl Wrong {
    fn apply(self, target: Target) -> Result<Target, String> {
        let expected = match (self.status, self.empty) {
            (Some(_), Some(_)) => return Err("Choose --status or --empty, not both.".to_owned()),
            (Some(status), None) => Some(Expected::Status(status)),
            (None, Some(field)) => Some(Expected::Empty(field)),
            (None, None) => None,
        };
        let option = match (&self.text, &self.request, &expected) {
            (None, None, None) => return Ok(target),
            (Some(_), None, None) => "--wrong",
            (Some(_), ..) => return Err("Choose --wrong or --request, not both.".to_owned()),
            (None, Some(_), _) => "--request",
            (None, None, Some(_)) => {
                return Err("--status and --empty need a --request.".to_owned());
            }
        };
        let Target::Run(line) = target else {
            return Err(format!("{option} needs a command with --run."));
        };
        Ok(match (self.text, self.request, expected) {
            (Some(wrong), ..) => Target::Output { line, wrong },
            (_, Some(request), Some(expected)) => Target::Request {
                line,
                request: Request::parse(&request, expected)?,
            },
            _ => {
                return Err(
                    "Say what is wrong with the answer: --status 500 or --empty <field>."
                        .to_owned(),
                );
            }
        })
    }
}

pub fn parse_header(text: &str) -> Result<(String, String), String> {
    let (name, value) = text
        .split_once(':')
        .filter(|(name, _)| !name.trim().is_empty())
        .ok_or("--header needs a name and a value, such as \"cookie: a=1\"")?;
    Ok((name.trim().to_owned(), value.trim().to_owned()))
}

pub fn parse_status(text: &str) -> Result<u16, String> {
    match text.parse() {
        Ok(status @ 100..=599) => Ok(status),
        _ => Err(format!("{text} is not an HTTP status, such as 500")),
    }
}

fn parse_share(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let (mut folder, mut yes) = (None, false);
    let mut expires = "7d".to_owned();
    let mut only = Vec::new();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--yes" | "-y" => yes = true,
            "--expires" => {
                expires = value()?;
                if !matches!(expires.as_str(), "1d" | "7d" | "30d" | "never") {
                    return Err("--expires takes 1d, 7d, 30d or never".to_owned());
                }
            }
            "--only" => {
                only = value()?
                    .split(',')
                    .map(|name| name.trim().trim_start_matches('@').to_owned())
                    .filter(|name| !name.is_empty())
                    .collect();
                if only.is_empty() {
                    return Err("--only needs at least one GitHub username".to_owned());
                }
            }
            option if option.starts_with('-') => return Err(format!("Unknown option: {option}")),
            path if folder.is_none() => folder = Some(PathBuf::from(path)),
            extra => return Err(format!("Unexpected argument: {extra}")),
        }
    }
    Ok(Command::Share(super::cloud::ShareOptions {
        folder: folder.ok_or("Choose a folder Repro made.")?,
        expires,
        only,
        yes,
    }))
}

fn parse_crash(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let (mut project, mut crash, mut out, mut run) = (None, None, None, None);
    let mut headers = Vec::new();
    let mut settings = Settings::default();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--run" => run = Some(non_empty(&arg, value()?)?),
            "--header" => headers.push(parse_header(&value()?)?),
            _ if settings.read(&arg, &mut value)? => {}
            option if option.starts_with('-') => return Err(format!("Unknown option: {option}")),
            path if project.is_none() => project = Some(PathBuf::from(path)),
            id if crash.is_none() => crash = Some(id.to_owned()),
            extra => return Err(format!("Unexpected argument: {extra}")),
        }
    }
    if crash.is_some() && out.is_none() {
        return Err("Choose a new folder with --out.".to_owned());
    }
    Ok(Command::Crash(super::crash::CrashOptions {
        project: project.ok_or("Choose a project folder.")?,
        crash,
        out,
        run,
        headers,
        settings,
    }))
}

fn parse_scan(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let (mut project, mut out, mut config) = (None, None, None);
    let mut choice = Choice::Ask;
    let mut run = Vec::new();
    let mut settings = Settings::default();
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--all" => choice = Choice::All,
            "--pick" => choice = Choice::Numbers(parse_numbers(&value()?)?),
            "--out" => out = Some(PathBuf::from(value()?)),
            "--project" => config = Some(value()?.replace('\\', "/")),
            "--run" => run.push(non_empty(&arg, value()?)?),
            _ if settings.read(&arg, &mut value)? => {}
            option if option.starts_with('-') => return Err(format!("Unknown option: {option}")),
            path if project.is_none() => project = Some(PathBuf::from(path)),
            extra => return Err(format!("Unexpected argument: {extra}")),
        }
    }
    Ok(Command::Scan(ScanOptions {
        project: project.ok_or("Choose a project folder.")?,
        out,
        choice,
        config,
        run,
        settings,
    }))
}

/// Numbers such as `1,3` or `1 3`, counted from one.
pub fn parse_numbers(text: &str) -> Result<Vec<usize>, String> {
    let mut numbers = Vec::new();
    for part in text.split([',', ' ']).filter(|part| !part.is_empty()) {
        match part.parse() {
            Ok(number @ 1..) if !numbers.contains(&number) => numbers.push(number),
            Ok(1..) => {}
            _ => return Err(format!("{part} is not a failure number")),
        }
    }
    match numbers.is_empty() {
        true => Err("Choose at least one failure number".to_owned()),
        false => Ok(numbers),
    }
}

fn set(target: &mut Option<Target>, value: Target) -> Result<(), String> {
    match target.replace(value) {
        Some(_) => Err("Choose only one of --diagnostic, --run, --test and --build.".to_owned()),
        None => Ok(()),
    }
}

pub fn non_empty(option: &str, value: String) -> Result<String, String> {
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
        return Err(format!(
            "{text} is not a TypeScript error code. For a Python type checker, use --build, such as \
             --build \"mypy .\""
        ));
    }
    Ok(format!("TS{digits}"))
}

/// Up to a day, which also keeps deadlines within range.
pub fn parse_number(option: &str, text: &str) -> Result<u64, String> {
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
        assert!(!options.settings.install);
        assert!((1..=4).contains(&options.settings.jobs));
        let parsed = parse_text("reduce a --diagnostic 1 --out b --jobs 7");
        let Ok(Command::Reduce(options)) = parsed else {
            panic!("{parsed:?}");
        };
        assert_eq!(options.settings.jobs, 7);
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
        assert_eq!(options.settings.env, ["API_URL"]);
        assert!(options.settings.keep_dependencies);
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
    fn reads_what_is_wrong_about_a_command() {
        let read = |text: &str| match parse_text(text) {
            Ok(Command::Reduce(options)) => (options.target, options.record),
            other => panic!("{other:?}"),
        };
        let line = || "app.js".to_owned();
        let wrong = "NaN".to_owned();
        let output = Target::Output {
            line: line(),
            wrong,
        };
        assert_eq!(
            read("reduce a --run app.js --wrong NaN --out o"),
            (output.clone(), false)
        );
        assert_eq!(
            read("reduce a --record --wrong NaN --run app.js --out o"),
            (output, true)
        );
        for (option, expected) in [
            ("--status 500", Expected::Status(500)),
            ("--empty a.b", Expected::Empty("a.b".to_owned())),
        ] {
            let request = Request::parse("/orders", expected).unwrap();
            assert_eq!(
                read(&format!(
                    "reduce a --run app.js --request /orders {option} --out o"
                )),
                (
                    Target::Request {
                        line: line(),
                        request
                    },
                    true
                )
            );
        }
        assert!(matches!(
            parse_text("bisect a --good b --run x --wrong NaN"),
            Ok(Command::Investigate(_))
        ));
    }

    #[test]
    fn reads_a_scan() {
        let parsed = parse_text("scan app --pick 3,1 --run x --run y --jobs 2");
        let Ok(Command::Scan(options)) = parsed else {
            panic!("{parsed:?}");
        };
        assert_eq!(options.project, PathBuf::from("app"));
        assert_eq!(options.choice, Choice::Numbers(vec![3, 1]));
        assert_eq!(options.run, ["x", "y"]);
        assert_eq!(options.settings.jobs, 2);
        assert_eq!(options.out, None);
        let parsed = parse_text("scan app --all --out o --project tsconfig.app.json");
        let Ok(Command::Scan(options)) = parsed else {
            panic!("{parsed:?}");
        };
        assert_eq!(options.choice, Choice::All);
        assert_eq!(options.config.as_deref(), Some("tsconfig.app.json"));
        assert_eq!(parse_numbers("2, 2 5"), Ok(vec![2, 5]));
        assert!(parse_numbers("0").is_err() && parse_numbers(",").is_err());
    }

    #[test]
    fn reads_a_crash() {
        let line = "crash app 0123456789 --out o --header cookie:a=1 --env KEY";
        let Ok(Command::Crash(options)) = parse_text(line) else {
            panic!("not read");
        };
        assert_eq!(options.crash.as_deref(), Some("0123456789"));
        assert_eq!(options.headers, [("cookie".to_owned(), "a=1".to_owned())]);
        assert_eq!(options.settings.env, ["KEY"]);
        assert!(matches!(parse_text("crash app"), Ok(Command::Crash(_))));
        assert!(parse_text("crash app 0123456789").is_err());
        assert!(parse_text("crash app 0123456789 --out o --header x").is_err());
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
            ("reduce a --test x --wrong NaN --out b", "--wrong needs"),
            ("reduce a --build x --record --out b", "--record needs"),
            ("reduce a --run x --request /a --out b", "--status 500"),
            ("reduce a --run x --status 500 --out b", "need a --request"),
            (
                "reduce a --run x --status 700 --out b",
                "not an HTTP status",
            ),
            (
                "reduce a --run x --wrong a --request /a --out b",
                "not both",
            ),
            ("bisect a --good b --run x --record", "only for reduce"),
            ("scan", "project folder"),
            ("scan a --pick x", "not a failure number"),
        ] {
            let message = parse_text(text).unwrap_err();
            assert!(message.contains(expected), "{text}: {message}");
        }
    }
}
