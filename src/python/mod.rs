//! Everything that depends on Python: finding the interpreter a project
//! uses, keeping its runs inside the copy, and reading its files.
//!
//! Packages stay where they are, because a virtual environment works from
//! any folder. `hook.py` hides the ones a smaller manifest leaves out.

mod imports;
mod lines;
pub mod manifest;
mod server;

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

pub use imports::resolve;
pub use lines::outline as outline_lines;
pub use server::{Part, Server};

use crate::json::Value;
use crate::project::{Files, Workspace};
use crate::runner::{self, Limits, Session};

/// Names of packages the copy must not see, one per line.
pub const HIDDEN: &str = ".repro-hidden";
/// Written when a run imported code from the original project.
const OUTSIDE: &str = ".repro-outside";

const HOOK: &str = "hook/sitecustomize.py";
const HELPER: &str = "repro_helper.py";
const TESTS: &str = "repro_tests.py";

/// What Python needs to find packages installed for one user.
const HOME: &[&str] = &["HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA"];

/// Every installation has these, whether or not a project declares them.
pub const INSTALLERS: &[&str] = &["pip", "setuptools", "wheel"];

/// Words that start a Python program.
const PROGRAMS: &[&str] = &[
    "py",
    "pytest",
    "uv",
    "poetry",
    "pdm",
    "pipenv",
    "hatch",
    "tox",
    "nox",
    "flask",
    "uvicorn",
    "gunicorn",
    "celery",
    "django-admin",
    "streamlit",
    "mypy",
    "pyright",
    "ruff",
];

/// An installed package.
pub struct Package {
    pub version: String,
    /// The installed packages it uses.
    pub uses: Vec<String>,
}

pub struct Python {
    /// For example `3.12.4`.
    pub version: String,
    program: PathBuf,
    /// The virtual environment, if the project has one.
    environment: Option<PathBuf>,
    /// Whether the project itself is installed, as with `pip install -e .`.
    pub installed: bool,
    /// By normalized name, without the project itself.
    pub packages: BTreeMap<String, Package>,
    /// Holds the scripts Repro runs, outside of every copy.
    support: Workspace,
}

impl Python {
    /// The Python that runs the project in `root`: its virtual environment,
    /// the active one, or the first Python on the path.
    pub fn find(root: &Path) -> io::Result<Self> {
        if let Some(environment) = environment(root) {
            return Self::open(program_in(&environment), Some(environment), root);
        }
        let names: &[&str] = match cfg!(windows) {
            true => &["python", "python3", "py"],
            false => &["python3", "python"],
        };
        let mut reason = None;
        for name in names {
            match Self::open(PathBuf::from(name), None, root) {
                Ok(python) => return Ok(python),
                Err(err) => reason = reason.or(Some(err)),
            }
        }
        Err(io::Error::other(format!(
            "Cannot find Python 3.8 or later. Install it, or create a virtual environment in \
             the project. {}",
            reason.map(|err| err.to_string()).unwrap_or_default()
        )))
    }

    fn open(program: PathBuf, environment: Option<PathBuf>, root: &Path) -> io::Result<Self> {
        let support = Workspace::new(&Files::from([
            (HOOK.to_owned(), include_bytes!("hook.py")[..].into()),
            (HELPER.to_owned(), include_bytes!("helper.py")[..].into()),
            (TESTS.to_owned(), include_bytes!("tests.py")[..].into()),
        ]))?;
        let mut command = runner::command(&program.to_string_lossy(), HOME);
        command
            .arg(support.path().join(HELPER))
            .arg("inspect")
            .arg(root)
            .env("PYTHONDONTWRITEBYTECODE", "1")
            .current_dir(support.path());
        let outcome = runner::run(&mut command, Limits::seconds(60))?;
        let answer = outcome.success().map_err(|reason| {
            io::Error::other(format!("Cannot use {}: {reason}", program.display()))
        })?;
        let answer = Value::parse(answer).map_err(io::Error::other)?;
        let strings = |value: Option<&Value>| -> Vec<String> {
            let items = value.map(Value::items).unwrap_or_default();
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        };

        // One setting per line, for the hook.
        let mut settings = format!("root\t{}\n", root.display());
        for path in strings(answer.get("sites")) {
            settings.push_str(&format!("site\t{path}\n"));
        }
        if let Some(environment) = &environment {
            settings.push_str(&format!("keep\t{}\n", environment.display()));
        }
        for (setting, key) in [("own", "own"), ("place", "places")] {
            for value in strings(answer.get(key)) {
                settings.push_str(&format!("{setting}\t{value}\n"));
            }
        }
        let mut packages = BTreeMap::new();
        for (name, package) in answer
            .get("packages")
            .map(Value::members)
            .unwrap_or_default()
        {
            let modules = strings(package.get("modules")).join(",");
            settings.push_str(&format!("package\t{name}\t{modules}\n"));
            packages.insert(
                name.clone(),
                Package {
                    version: package
                        .get("version")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned(),
                    uses: strings(package.get("uses")),
                },
            );
        }
        fs::write(support.path().join("hook/settings"), settings)?;
        Ok(Self {
            version: answer
                .get("version")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            installed: answer.get("installed") == Some(&Value::Bool(true)),
            program,
            environment,
            packages,
            support,
        })
    }

    /// A new virtual environment in `dir` with what `installs` asks for.
    /// Each one holds the words after `python -m pip install`.
    pub fn install(
        &self,
        dir: &Path,
        root: &Path,
        installs: &[String],
        limits: Limits,
    ) -> io::Result<Result<Self, String>> {
        let environment = dir.join(".venv");
        let run = |program: &Path, args: &[String]| -> io::Result<Result<(), String>> {
            let mut command = runner::command(&program.to_string_lossy(), HOME);
            command.args(args).current_dir(dir);
            Ok(runner::run(&mut command, limits)?.success().map(drop))
        };
        let new = ["-m", "venv"].map(str::to_owned).into_iter();
        let new: Vec<String> = new
            .chain([environment.to_string_lossy().into_owned()])
            .collect();
        if let Err(reason) = run(&self.program, &new)? {
            return Ok(Err(format!("a new virtual environment failed: {reason}")));
        }
        if !installs.is_empty() {
            let pip = ["-m", "pip", "install", "--disable-pip-version-check"].map(str::to_owned);
            let args: Vec<String> = pip.into_iter().chain(installs.iter().cloned()).collect();
            if let Err(reason) = run(&program_in(&environment), &args)? {
                return Ok(Err(format!("pip install failed: {reason}")));
            }
        }
        Self::open(program_in(&environment), Some(environment), root).map(Ok)
    }

    /// Whether anything is installed besides pip itself.
    pub fn has_packages(&self) -> bool {
        self.packages
            .keys()
            .any(|name| !INSTALLERS.contains(&name.as_str()))
    }

    /// Make `command`, which runs in the copy at `dir`, use this Python and
    /// only the copy's files. `env` names more variables people let through.
    pub fn prepare(&self, command: &mut Command, dir: &Path, env: &[String]) {
        if let Some(environment) = &self.environment {
            put_on_path(command, environment);
        }
        let hook = self.support.path().join("hook");
        let more = env
            .iter()
            .any(|name| name == "PYTHONPATH")
            .then(|| std::env::var_os("PYTHONPATH"))
            .flatten()
            .unwrap_or_default();
        let paths = [hook.clone()]
            .into_iter()
            .chain(std::env::split_paths(&more));
        command
            .env(
                "PYTHONPATH",
                std::env::join_paths(paths).unwrap_or(hook.into()),
            )
            .env("REPRO_COPY", dir)
            // Python trusts compiled files by their time in whole seconds
            // and their size, which two candidates can share.
            .env("PYTHONDONTWRITEBYTECODE", "1")
            // Terminals show every character, so pipes should too.
            .env("PYTHONIOENCODING", "utf-8")
            .env("PYTHON_COLORS", "0");
    }

    /// Why the last run in `dir` says nothing about the copy, if it used
    /// code of the original project.
    pub fn left_copy(&self, dir: &Path) -> Option<String> {
        let path = fs::read_to_string(dir.join(OUTSIDE)).ok()?;
        let _ = fs::remove_file(dir.join(OUTSIDE));
        Some(format!(
            "Python imported {path} from the original project instead of the copy. Repro cannot \
             tell which code matters then. Install the project with `pip install -e .`, or remove \
             that folder from the import path."
        ))
    }

    /// The script that runs tests, in the copy at `dir`.
    pub fn tests(&self, dir: &Path, env: &[String]) -> Command {
        let mut command = crate::oracle::tool(&self.program.to_string_lossy(), env);
        self.prepare(&mut command, dir, env);
        command
            .arg(self.support.path().join(TESTS))
            .current_dir(dir);
        command
    }

    /// The helper, kept running. It starts on first use.
    pub fn server(&self, limits: Limits) -> Server {
        let program = self.program.to_string_lossy().into_owned();
        let support = self.support.path().to_owned();
        Server::new(Session::new(
            move || {
                let mut command = runner::command(&program, HOME);
                command
                    .arg(support.join(HELPER))
                    .arg("serve")
                    .env("PYTHONDONTWRITEBYTECODE", "1")
                    .current_dir(&support);
                command
            },
            limits,
        ))
    }
}

/// Make `command` use the virtual environment of the project in `root`, if it
/// has one.
pub fn activate(command: &mut Command, root: &Path) {
    if let Some(environment) = environment(root) {
        put_on_path(command, &environment);
    }
}

pub fn has_environment(root: &Path) -> bool {
    environment(root).is_some()
}

fn put_on_path(command: &mut Command, environment: &Path) {
    let programs = program_in(environment);
    let old = std::env::var_os("PATH").unwrap_or_default();
    let paths = programs
        .parent()
        .map(Path::to_owned)
        .into_iter()
        .chain(std::env::split_paths(&old));
    if let Ok(paths) = std::env::join_paths(paths) {
        command.env("PATH", paths);
    }
    command.env("VIRTUAL_ENV", environment);
}

/// Whether the project in `root` is a Python project.
pub fn is_project(root: &Path) -> bool {
    let names = [
        "pyproject.toml",
        "setup.py",
        "setup.cfg",
        "requirements.txt",
        "Pipfile",
    ];
    names.iter().any(|name| root.join(name).is_file())
        || fs::read_dir(root).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|entry| entry.path().extension().is_some_and(|ext| ext == "py"))
        })
}

/// Whether `line` runs Python: it names a Python file or program, or it runs
/// in a project that has only Python.
pub fn runs_python(root: &Path, line: &str) -> bool {
    line.split_whitespace()
        .map(|word| word.trim_matches(['"', '\'']))
        .any(|word| {
            let name = program_name(word);
            word.ends_with(".py") || name.starts_with("python") || PROGRAMS.contains(&name.as_str())
        })
        || !root.join("package.json").is_file() && is_project(root)
}

/// `python` from `.venv\Scripts\python.exe`.
fn program_name(word: &str) -> String {
    let name = word
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(word)
        .to_lowercase();
    name.strip_suffix(".exe").map(str::to_owned).unwrap_or(name)
}

/// The command as it has to run in a copy, where the virtual environment is
/// on the path and no tool may install packages first.
pub fn command_line(root: &Path, line: &str) -> io::Result<String> {
    if line.contains("PYTHONPATH=") {
        return Err(io::Error::other(
            "Set PYTHONPATH before you start Repro and pass it with --env PYTHONPATH, instead of \
             setting it in the command.",
        ));
    }
    let mut words: Vec<&str> = line.split_whitespace().collect();
    if let [manager, "run", program, ..] = words[..]
        && ["uv", "poetry", "pdm", "pipenv"].contains(&manager)
        && !program.starts_with('-')
        && environment(root).is_some()
    {
        words.drain(..2);
        if program.ends_with(".py") {
            words.insert(0, "python");
        }
        return Ok(words.join(" "));
    }
    // A program inside the environment, by its path in the project.
    let Some(first) = words.first() else {
        return Ok(line.to_owned());
    };
    let path = first.replace('\\', "/");
    let inside = environment(root).is_some_and(|environment| {
        let path = root.join(path.trim_start_matches("./"));
        path.starts_with(&environment) && path.parent() == program_in(&environment).parent()
    });
    Ok(match inside {
        true => line.trim_start().replacen(first, &program_name(first), 1),
        false => line.to_owned(),
    })
}

/// `.venv` or another virtual environment in the project, in a folder above
/// it in the same repository, or the active one.
fn environment(root: &Path) -> Option<PathBuf> {
    let mut folders: Vec<&Path> = root.ancestors().collect();
    let repository = folders.iter().position(|dir| dir.join(".git").exists());
    folders.truncate(repository.map_or(1, |at| at + 1));
    let known = folders
        .iter()
        .flat_map(|dir| [".venv", "venv", "env"].map(|name| dir.join(name)));
    let others = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path());
    let active = ["VIRTUAL_ENV"]
        .iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from);
    known
        .chain(others)
        .chain(active)
        .find(|dir| is_environment(dir) && program_in(dir).is_file())
}

pub fn is_environment(dir: &Path) -> bool {
    dir.join("pyvenv.cfg").is_file()
}

fn program_in(environment: &Path) -> PathBuf {
    environment.join(match cfg!(windows) {
        true => "Scripts/python.exe",
        false => "bin/python",
    })
}

/// The file `python -m <module>` runs or a server loads, if the project has it.
pub fn module_file(module: &str, files: &Files) -> Option<String> {
    let path = module.replace('.', "/");
    let names = ["/__main__.py", ".py", "/__init__.py"];
    names
        .map(|end| format!("{path}{end}"))
        .into_iter()
        .flat_map(|name| [name.clone(), format!("src/{name}")])
        .find(|name| files.contains_key(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_commands_that_run_python() {
        let node =
            Workspace::new(&Files::from([("package.json".into(), b"{}"[..].into())])).unwrap();
        for line in [
            "python main.py",
            "python3.12 -m app",
            "uv run app",
            r".venv\Scripts\pytest.exe",
            "./run.py",
        ] {
            assert!(runs_python(node.path(), line), "{line}");
        }
        for line in ["node src/index.js", "npm run build", "npx vite build"] {
            assert!(!runs_python(node.path(), line), "{line}");
        }
        let python = Workspace::new(&Files::from([("main.py".into(), b""[..].into())])).unwrap();
        assert!(runs_python(python.path(), "make check"));
    }

    #[test]
    fn commands_use_the_environment_on_the_path() {
        let name = match cfg!(windows) {
            true => ".venv/Scripts/python.exe",
            false => ".venv/bin/python",
        };
        let project = Workspace::new(&Files::from([
            (".venv/pyvenv.cfg".into(), b""[..].into()),
            (name.into(), b""[..].into()),
        ]))
        .unwrap();
        let line = |text: &str| command_line(project.path(), text).unwrap();
        assert_eq!(line("uv run main.py --all"), "python main.py --all");
        assert_eq!(line("poetry run pytest -x"), "pytest -x");
        assert_eq!(
            line("uv run --with rich main.py"),
            "uv run --with rich main.py"
        );
        assert_eq!(line(&format!("{name} -c \"a  b\"")), "python -c \"a  b\"");
        assert_eq!(line("python main.py"), "python main.py");
        assert!(command_line(project.path(), "PYTHONPATH=src python a.py").is_err());
    }
}
