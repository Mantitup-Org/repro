//! A program that stays running and answers one request at a time.
//!
//! Each request is one line on standard input. The answer is everything the
//! program prints up to a line that holds a record separator (`\x1e`) and a
//! status code. A program that hangs, floods or crashes is stopped, and the
//! next request starts a new one.

use std::io::{self, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::time::Instant;

use super::{Limits, forward, spawn, tree::Tree};

/// The status code and output of an answer, or why there was none.
pub type Reply = Result<(i32, String), String>;

pub struct Session {
    make: Box<dyn Fn() -> Command + Send>,
    limits: Limits,
    live: Option<Live>,
}

struct Live {
    child: Child,
    tree: Tree,
    stdin: ChildStdin,
    output: Receiver<(usize, Vec<u8>)>,
}

impl Session {
    /// Nothing starts until the first request.
    pub fn new(make: impl Fn() -> Command + Send + 'static, limits: Limits) -> Self {
        Self {
            make: Box::new(make),
            limits,
            live: None,
        }
    }

    /// `Err` means the program could not be started at all.
    pub fn request(&mut self, line: &str) -> io::Result<Reply> {
        let live = match &mut self.live {
            Some(live) => live,
            None => self.live.insert(Live::start((self.make)())?),
        };
        let reply = live.ask(line, self.limits);
        if reply.is_err() {
            self.stop();
        }
        Ok(reply)
    }

    fn stop(&mut self) {
        if let Some(live) = self.live.take() {
            drop(live.stdin);
            let mut child = live.child;
            super::tree::kill_descendants(&child);
            let _ = child.kill();
            live.tree.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Live {
    fn start(mut command: Command) -> io::Result<Self> {
        command.stdin(Stdio::piped());
        let (mut child, tree) = spawn(&mut command)?;
        let (sender, output) = mpsc::channel();
        forward(child.stdout.take().unwrap(), 0, sender.clone());
        forward(child.stderr.take().unwrap(), 1, sender);
        let stdin = child.stdin.take().unwrap();
        Ok(Self {
            child,
            tree,
            stdin,
            output,
        })
    }

    fn ask(&mut self, line: &str, limits: Limits) -> Reply {
        // Warnings printed since the last answer belong to nobody.
        while self.output.try_recv().is_ok() {}
        let deadline = Instant::now() + limits.timeout;
        let [mut stdout, mut stderr] = [Vec::new(), Vec::new()];
        let sent = writeln!(self.stdin, "{line}").and_then(|()| self.stdin.flush());
        if sent.is_err() {
            return Err("it stopped before the request".to_owned());
        }
        loop {
            if let Some(answer) = answer(&stdout) {
                return Ok(answer);
            }
            match self
                .output
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
            {
                Ok((stream, bytes)) => {
                    if stdout.len() + stderr.len() + bytes.len() > limits.max_output {
                        return Err("it printed too much output".to_owned());
                    }
                    [&mut stdout, &mut stderr][stream].extend(bytes);
                }
                Err(RecvTimeoutError::Timeout) => return Err("it took too long".to_owned()),
                Err(RecvTimeoutError::Disconnected) => {
                    let stderr = String::from_utf8_lossy(&stderr);
                    return Err(format!("it stopped\n{}", stderr.trim_end()));
                }
            }
        }
    }
}

/// A complete answer: output, then `\x1e`, a status code and a line break.
fn answer(stdout: &[u8]) -> Option<(i32, String)> {
    let body = stdout.strip_suffix(b"\n")?;
    let mark = body.iter().rposition(|&byte| byte == 0x1e)?;
    if mark > 0 && body[mark - 1] != b'\n' {
        return None;
    }
    let code = std::str::from_utf8(&body[mark + 1..]).ok()?.parse().ok()?;
    Some((code, String::from_utf8_lossy(&body[..mark]).into_owned()))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::runner::command;

    /// Answers "n <line>" with status n, hangs on "hang" and exits on "exit".
    fn echo() -> Session {
        let script = "require('readline').createInterface({ input: process.stdin }).on('line', l => { \
             if (l === 'exit') process.exit(3); \
             if (l === 'hang') return; \
             process.stdout.write(`got ${l}\\n\\x1e${l.length}\\n`) })";
        let limits = Limits {
            timeout: Duration::from_secs(10),
            max_output: 1024,
        };
        Session::new(
            move || {
                let mut node = command("node", &[]);
                node.args(["--eval", script]);
                node
            },
            limits,
        )
    }

    #[test]
    fn answers_requests_in_turn() {
        let mut session = echo();
        assert_eq!(session.request("a").unwrap(), Ok((1, "got a\n".into())));
        assert_eq!(session.request("bcd").unwrap(), Ok((3, "got bcd\n".into())));
    }

    #[test]
    fn starts_again_after_a_crash() {
        let mut session = echo();
        assert!(session.request("exit").unwrap().is_err());
        assert_eq!(session.request("ok").unwrap(), Ok((2, "got ok\n".into())));
    }

    #[test]
    fn stops_a_program_that_does_not_answer() {
        let mut session = echo();
        session.limits.timeout = Duration::from_millis(500);
        assert_eq!(
            session.request("hang").unwrap(),
            Err("it took too long".to_owned())
        );
        session.limits.timeout = Duration::from_secs(10);
        assert_eq!(session.request("x").unwrap(), Ok((1, "got x\n".into())));
    }

    #[test]
    fn reads_only_complete_answers() {
        assert_eq!(answer(b"\x1e0\n"), Some((0, String::new())));
        assert_eq!(answer(b"out\n\x1e2\n"), Some((2, "out\n".into())));
        assert_eq!(answer(b"out\n\x1e2"), None);
        assert_eq!(answer(b"out\x1e2\n"), None);
    }
}
