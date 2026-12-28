//! Run one program with a time limit, an output limit and a small environment.

use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

// Killing a process leaves its children running. TypeScript 7 is a Node
// launcher around a native compiler, so the whole tree has to be stopped.
mod app;
mod session;
#[cfg_attr(windows, path = "tree_windows.rs")]
#[cfg_attr(unix, path = "tree_unix.rs")]
mod tree;

pub use app::App;
pub use session::{Reply, Session};

/// Everything a child may inherit. Tokens and `NODE_OPTIONS` stay behind.
const INHERITED: &[&str] = &[
    "PATH",
    "PATHEXT",
    "COMSPEC",
    "SystemRoot",
    "SystemDrive",
    "TEMP",
    "TMP",
    "TMPDIR",
];

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub timeout: Duration,
    /// Standard output and standard error combined, in bytes.
    pub max_output: usize,
}

impl Limits {
    pub fn seconds(seconds: u64) -> Self {
        Self {
            timeout: Duration::from_secs(seconds),
            max_output: 8 * 1024 * 1024,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Finished {
        code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    TimedOut,
    TooMuchOutput,
}

impl Outcome {
    /// Standard output if the program succeeded, or a reason it is unusable.
    pub fn success(&self) -> Result<&str, String> {
        match self {
            Self::Finished {
                code: Some(0),
                stdout,
                ..
            } => Ok(stdout),
            other => Err(other.describe()),
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Self::TimedOut => "it took too long".to_owned(),
            Self::TooMuchOutput => "it printed too much output".to_owned(),
            Self::Finished {
                code,
                stdout,
                stderr,
            } => format!(
                "it ended with {}\n{}{}",
                describe_code(*code),
                stdout.trim_end(),
                stderr.trim_end()
            ),
        }
    }
}

pub fn describe_code(code: Option<i32>) -> String {
    match code {
        Some(code) => format!("exit code {code}"),
        None => "a signal".to_owned(),
    }
}

/// A command that inherits only the variables in `INHERITED` and `extra`.
pub fn command(program: &str, extra: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.env_clear();
    for name in INHERITED.iter().chain(extra) {
        if let Some(value) = std::env::var_os(name) {
            command.env(name, value);
        }
    }
    command
}

/// Let `command` find the programs in `folder` first.
pub fn put_on_path(command: &mut Command, folder: &Path) {
    let set = command
        .get_envs()
        .find(|(name, _)| name.eq_ignore_ascii_case("PATH"));
    let old = set
        .and_then(|(_, value)| value.map(ToOwned::to_owned))
        .or_else(|| std::env::var_os("PATH"))
        .unwrap_or_default();
    let paths = [folder.to_owned()]
        .into_iter()
        .chain(std::env::split_paths(&old));
    if let Ok(paths) = std::env::join_paths(paths) {
        command.env("PATH", paths);
    }
}

/// Run to completion or to a limit. Every process it started is then stopped.
/// `Err` means the program could not be run at all.
pub fn run(command: &mut Command, limits: Limits) -> io::Result<Outcome> {
    command.stdin(Stdio::null());
    let (mut child, tree) = spawn(command)?;
    let (sender, receiver) = mpsc::channel();
    forward(child.stdout.take().unwrap(), 0, sender.clone());
    forward(child.stderr.take().unwrap(), 1, sender);
    let outcome = collect(&mut child, &receiver, limits);
    if !matches!(outcome, Ok(Outcome::Finished { .. })) {
        tree::kill_descendants(&child);
        let _ = child.kill();
    }
    tree.kill();
    child.wait()?;
    outcome
}

/// Start `command` with piped output, in a tree that can be stopped as one.
fn spawn(command: &mut Command) -> io::Result<(Child, tree::Tree)> {
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    // Held until the tree is adopted, so that an interrupt in between still
    // stops the new child.
    let _spawning = tree::prepare(command);
    let mut child = command.spawn().map_err(|err| {
        let program = command.get_program().to_string_lossy();
        io::Error::new(err.kind(), format!("Cannot start {program}: {err}"))
    })?;
    match tree::Tree::adopt(&child) {
        Ok(tree) => Ok((child, tree)),
        Err(err) => {
            let _ = child.kill();
            let _ = child.wait();
            Err(err)
        }
    }
}

fn forward(mut pipe: impl Read + Send + 'static, stream: usize, sender: Sender<(usize, Vec<u8>)>) {
    thread::spawn(move || {
        let mut buffer = [0; 16 * 1024];
        while let Ok(count @ 1..) = pipe.read(&mut buffer) {
            if sender.send((stream, buffer[..count].to_vec())).is_err() {
                break;
            }
        }
    });
}

fn collect(
    child: &mut Child,
    receiver: &Receiver<(usize, Vec<u8>)>,
    limits: Limits,
) -> io::Result<Outcome> {
    let deadline = Instant::now() + limits.timeout;
    let mut streams = [Vec::new(), Vec::new()];
    loop {
        match receiver.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok((stream, bytes)) => {
                if streams[0].len() + streams[1].len() + bytes.len() > limits.max_output {
                    return Ok(Outcome::TooMuchOutput);
                }
                streams[stream].extend(bytes);
            }
            Err(RecvTimeoutError::Timeout) => return Ok(Outcome::TimedOut),
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }
    // Both pipes are closed, so the process is exiting or has exited.
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            return Ok(Outcome::TimedOut);
        }
        thread::sleep(Duration::from_millis(2));
    };
    let [stdout, stderr] = streams.map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
    Ok(Outcome::Finished {
        code: status.code(),
        stdout,
        stderr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(script: &str) -> Command {
        let mut node = command("node", &[]);
        node.args(["--eval", script]);
        node
    }

    #[test]
    fn captures_both_streams_and_the_exit_code() {
        let script = "console.log('out'); console.error('err'); process.exitCode = 3";
        assert_eq!(
            run(&mut node(script), Limits::seconds(30)).unwrap(),
            Outcome::Finished {
                code: Some(3),
                stdout: "out\n".into(),
                stderr: "err\n".into()
            }
        );
    }

    #[test]
    fn a_missing_program_is_an_error() {
        let result = run(&mut command("repro-no-such-tool", &[]), Limits::seconds(5));
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("repro-no-such-tool")
        );
    }

    #[test]
    fn stops_a_program_that_hangs() {
        let limits = Limits {
            timeout: Duration::from_millis(300),
            max_output: 1024,
        };
        let started = Instant::now();
        let outcome = run(&mut node("setInterval(() => {}, 1000)"), limits).unwrap();
        assert_eq!(outcome, Outcome::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(20));
    }

    #[test]
    fn stops_grandchildren_when_output_is_unbounded() {
        let pid_file = std::env::temp_dir().join(format!("repro-pid-{}", std::process::id()));
        // The grandchild records its id, then writes forever to the shared pipe.
        let grandchild = "require('fs').writeFileSync(process.argv[1], String(process.pid)); \
            const w = () => process.stdout.write('x'.repeat(4096), w); w()";
        let script = format!(
            "require('child_process').spawn(process.execPath, ['--eval', {grandchild:?}, \
             process.argv[1]], {{ stdio: 'inherit' }})"
        );
        let outcome = run(
            node(&script).arg(&pid_file),
            Limits {
                timeout: Duration::from_secs(30),
                max_output: 64 * 1024,
            },
        );
        let pid = std::fs::read_to_string(&pid_file).unwrap();
        std::fs::remove_file(&pid_file).unwrap();
        assert_eq!(outcome.unwrap(), Outcome::TooMuchOutput);
        let probe = format!(
            "let n = 0; const t = setInterval(() => {{ \
             try {{ process.kill({pid}, 0) }} catch {{ clearInterval(t); return }} \
             if (++n > 100) {{ clearInterval(t); process.exitCode = 1 }} }}, 20)"
        );
        let probe = run(&mut node(&probe), Limits::seconds(30)).unwrap();
        assert!(
            matches!(probe, Outcome::Finished { code: Some(0), .. }),
            "grandchild {pid} is still running"
        );
    }

    #[test]
    fn hides_unlisted_environment_variables() {
        // Cargo always sets this variable for tests.
        assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
        let script = "console.log(process.env.CARGO_MANIFEST_DIR, !!process.env.PATH)";
        let Outcome::Finished { stdout, .. } = run(&mut node(script), Limits::seconds(30)).unwrap()
        else {
            panic!("node did not finish");
        };
        assert_eq!(stdout, "undefined true\n");
    }
}
