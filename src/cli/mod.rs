//! The command line. Each command has its own file.

mod api;
mod args;
mod cloud;
mod crash;
mod demo;
mod investigate;
mod issue;
mod mcp;
mod reduce;
mod scan;
mod ui;

use std::io::{self, IsTerminal};
use std::process::ExitCode;

use args::Command;
use ui::{Style, Ui};

/// Exit codes: 0 for success, 1 for a failure, 2 for incorrect arguments.
pub fn run(args: impl Iterator<Item = String>) -> ExitCode {
    let ui = Ui::new();
    let result = match args::parse(args) {
        Ok(Command::Help) => {
            if std::io::stdout().is_terminal() {
                repro::say!("{}\n", ui::heading(Style::for_stdout(), "help", ""));
            }
            repro::say!("{}", args::USAGE);
            return ExitCode::SUCCESS;
        }
        Ok(Command::Version) => {
            repro::say!("repro {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        Ok(Command::Demo) => demo::run(&ui),
        Ok(Command::Cloud) => cloud::cloud(&ui).map_err(io::Error::other),
        Ok(Command::Share(options)) => cloud::share(&options, &ui).map_err(io::Error::other),
        Ok(Command::Unshare(link)) => cloud::unshare(&link, &ui).map_err(io::Error::other),
        Ok(Command::Login) => cloud::login(&ui).map_err(io::Error::other),
        Ok(Command::Logout) => cloud::logout(&ui).map_err(io::Error::other),
        Ok(Command::Whoami) => cloud::whoami(&ui).map_err(io::Error::other),
        Ok(Command::Investigate(options)) => investigate::run(&options, &ui),
        Ok(Command::Crash(options)) => crash::run(&options, &ui),
        Ok(Command::Api(options)) => api::run(&options, &ui),
        Ok(Command::Issue(dir)) => issue::run(&dir),
        Ok(Command::Mcp(dir)) => mcp::run(&dir),
        Ok(Command::Scan(options)) => scan::run(&options, &ui),
        Ok(Command::Reduce(options)) => reduce::run(&options, &ui),
        Err(message) => {
            ui.error(&message);
            repro::note!("\n{}", args::USAGE);
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            ui.error(err);
            ExitCode::FAILURE
        }
    }
}
