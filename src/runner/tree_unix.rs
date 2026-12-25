//! Stop a process and its children with a process group.
//!
//! Each command runs in a group of its own, so a Ctrl-C in the terminal does
//! not reach it. Repro keeps the ids of the live groups, and when it is
//! interrupted, terminated or hung up, it kills them before it stops, as
//! Windows does with a job object.

use std::io;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::sync::Once;
use std::sync::atomic::{AtomicI32, Ordering};

const SIGHUP: i32 = 1;
const SIGINT: i32 = 2;
const SIGKILL: i32 = 9;
const SIGTERM: i32 = 15;
/// `SIG_DFL` and `SIG_IGN`: the signal's default action, or none.
const DEFAULT: usize = 0;
const IGNORE: usize = 1;

unsafe extern "C" {
    fn kill(pid: i32, signal: i32) -> i32;
    fn signal(signal: i32, handler: usize) -> usize;
    fn raise(signal: i32) -> i32;
}

/// The groups that may still be running, 0 for a free slot. A search runs
/// about one command per core at once. A group that finds no slot is still
/// stopped by `kill`, only not when Repro is interrupted.
static GROUPS: [AtomicI32; 256] = [const { AtomicI32::new(0) }; 256];

/// A process group led by the child.
pub struct Tree(i32);

pub fn prepare(command: &mut Command) {
    command.process_group(0);
}

impl Tree {
    pub fn adopt(child: &Child) -> io::Result<Self> {
        static HANDLERS: Once = Once::new();
        HANDLERS.call_once(|| {
            for number in [SIGHUP, SIGINT, SIGTERM] {
                // SAFETY: `stop_all` only reads atomics and calls functions
                // that are safe in a signal handler.
                let before = unsafe { signal(number, stop_all as extern "C" fn(i32) as usize) };
                // A signal Repro was started to ignore, as under `nohup`,
                // stays ignored.
                if before == IGNORE {
                    // SAFETY: restores the action Repro started with.
                    unsafe { signal(number, IGNORE) };
                }
            }
        });
        let group = child.id() as i32;
        let _ = GROUPS.iter().find(|slot| {
            slot.compare_exchange(0, group, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
        });
        Ok(Self(group))
    }

    pub fn kill(&self) {
        // SAFETY: a negative id signals the group created in `prepare`.
        unsafe { kill(-self.0, SIGKILL) };
        self.release();
    }

    /// Forget the group, before its leader is waited for and its id can be
    /// given to another process.
    fn release(&self) {
        if let Some(slot) = GROUPS
            .iter()
            .find(|slot| slot.load(Ordering::SeqCst) == self.0)
        {
            let _ = slot.compare_exchange(self.0, 0, Ordering::SeqCst, Ordering::SeqCst);
        }
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        self.release();
    }
}

/// Kill every live group, then stop the way the signal would have stopped
/// Repro, so the shell sees the usual exit status.
extern "C" fn stop_all(number: i32) {
    for slot in &GROUPS {
        let group = slot.load(Ordering::SeqCst);
        if group > 0 {
            // SAFETY: `kill` is async-signal-safe.
            unsafe { kill(-group, SIGKILL) };
        }
    }
    // SAFETY: `signal` and `raise` are async-signal-safe.
    unsafe {
        signal(number, DEFAULT);
        raise(number);
    }
}
