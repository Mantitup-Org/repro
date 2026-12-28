//! A program that keeps running, such as a server, until it is dropped.

use std::io;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};

use super::{forward, spawn, tree::Tree};

/// Keep this much of what it printed last.
const KEPT: usize = 64 * 1024;

pub struct App {
    child: Child,
    tree: Tree,
    output: Receiver<(usize, Vec<u8>)>,
    printed: Vec<u8>,
    stopped: bool,
}

impl App {
    pub fn start(command: &mut Command) -> io::Result<Self> {
        command.stdin(Stdio::null());
        let (mut child, tree) = spawn(command)?;
        let (sender, output) = mpsc::channel();
        forward(child.stdout.take().unwrap(), 0, sender.clone());
        forward(child.stderr.take().unwrap(), 1, sender);
        Ok(Self {
            child,
            tree,
            output,
            printed: Vec::new(),
            stopped: false,
        })
    }

    /// What it printed since the last [`App::forget`].
    pub fn printed(&mut self) -> String {
        while let Ok((_, bytes)) = self.output.try_recv() {
            self.printed.extend(bytes);
        }
        let extra = self.printed.len().saturating_sub(KEPT);
        self.printed.drain(..extra);
        String::from_utf8_lossy(&self.printed).into_owned()
    }

    pub fn forget(&mut self) {
        self.printed();
        self.printed.clear();
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Stop it and all it started. Processes it started can take a moment
    /// longer to end.
    pub fn stop(&mut self) {
        // Later, its process id can belong to another program.
        if std::mem::replace(&mut self.stopped, true) {
            return;
        }
        super::tree::kill_descendants(&self.child);
        let _ = self.child.kill();
        self.tree.kill();
        let _ = self.child.wait();
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.stop();
    }
}
