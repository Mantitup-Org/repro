//! The command line. Each command has its own file.

mod args;
mod demo;
mod reduce;

use std::process::ExitCode;

use args::Command;

/// Exit codes: 0 for success, 1 for a failure, 2 for incorrect arguments.
pub fn run(args: impl Iterator<Item = String>) -> ExitCode {
    let result = match args::parse(args) {
        Ok(Command::Help) => {
            repro::say!("{}", args::USAGE);
            return ExitCode::SUCCESS;
        }
        Ok(Command::Version) => {
            repro::say!("repro {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Ok(Command::Demo) => demo::run(),
        Ok(Command::Reduce(options)) => reduce::run(&options),
        Err(message) => {
            repro::note!("{message}\n\n{}", args::USAGE);
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            repro::note!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}
