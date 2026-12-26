//! Stop a process and its children with a process group.

use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
}

/// A process group led by the child.
pub struct Tree(i32);

pub fn prepare(command: &mut Command) {
    command.process_group(0);
}

/// All of them are in the group.
pub fn kill_descendants(_: &Child) {}

impl Tree {
    pub fn adopt(child: &Child) -> io::Result<Self> {
        Ok(Self(child.id() as i32))
    }

    pub fn kill(&self) {
        // SAFETY: a negative id signals the group created in `prepare`.
        unsafe { kill(-self.0, 9) };
    }
}
