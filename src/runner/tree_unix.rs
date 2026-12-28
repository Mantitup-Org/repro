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
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering};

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
/// Children started and not yet in `GROUPS`.
static SPAWNING: AtomicUsize = AtomicUsize::new(0);
/// A signal that arrived while a child was starting, 0 for none.
static PENDING: AtomicI32 = AtomicI32::new(0);

/// Not a slot: the group was never registered, or was released.
const NO_SLOT: usize = usize::MAX;

/// A process group led by the child.
pub struct Tree {
    group: i32,
    slot: AtomicUsize,
}

/// Held from `prepare` until the child's tree is adopted, or its start
/// failed. A signal in between waits for it, so the new group is stopped too.
pub struct Spawning(());

impl Drop for Spawning {
    fn drop(&mut self) {
        if SPAWNING.fetch_sub(1, Ordering::SeqCst) == 1 {
            let number = PENDING.load(Ordering::SeqCst);
            if number != 0 {
                stop_all(number);
            }
        }
    }
}

pub fn prepare(command: &mut Command) -> Spawning {
    static HANDLERS: Once = Once::new();
    HANDLERS.call_once(|| {
        for number in [SIGHUP, SIGINT, SIGTERM] {
            // SAFETY: `on_signal` only uses atomics and calls functions that
            // are safe in a signal handler.
            let before = unsafe { signal(number, on_signal as extern "C" fn(i32) as usize) };
            // A signal Repro was started to ignore, as under `nohup`, stays
            // ignored.
            if before == IGNORE {
                // SAFETY: restores the action Repro started with.
                unsafe { signal(number, IGNORE) };
            }
        }
    });
    command.process_group(0);
    SPAWNING.fetch_add(1, Ordering::SeqCst);
    Spawning(())
}

/// All of them are in the group.
pub fn kill_descendants(_: &Child) {}

impl Tree {
    pub fn adopt(child: &Child) -> io::Result<Self> {
        let group = child.id() as i32;
        let slot = GROUPS
            .iter()
            .position(|slot| {
                slot.compare_exchange(0, group, Ordering::SeqCst, Ordering::SeqCst)
                    .is_ok()
            })
            .unwrap_or(NO_SLOT);
        Ok(Self {
            group,
            slot: AtomicUsize::new(slot),
        })
    }

    pub fn kill(&self) {
        // SAFETY: a negative id signals the group created in `prepare`.
        unsafe { kill(-self.group, SIGKILL) };
        self.release();
    }

    /// Free the group's slot, once, before its leader is waited for and its
    /// id can be given to another process.
    fn release(&self) {
        let slot = self.slot.swap(NO_SLOT, Ordering::SeqCst);
        if let Some(slot) = GROUPS.get(slot) {
            slot.store(0, Ordering::SeqCst);
        }
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        self.release();
    }
}

/// Stop now, unless a child is starting: the last `Spawning` to finish then
/// stops, once the new group is registered.
extern "C" fn on_signal(number: i32) {
    PENDING.store(number, Ordering::SeqCst);
    if SPAWNING.load(Ordering::SeqCst) == 0 {
        kill_all();
        // A child that began to start meanwhile is left to its `Spawning`.
        if SPAWNING.load(Ordering::SeqCst) == 0 {
            exit_with(number);
        }
    }
}

fn stop_all(number: i32) {
    kill_all();
    exit_with(number);
}

fn kill_all() {
    for slot in &GROUPS {
        let group = slot.load(Ordering::SeqCst);
        if group > 0 {
            // SAFETY: `kill` is async-signal-safe.
            unsafe { kill(-group, SIGKILL) };
        }
    }
}

/// Stop the way the signal would have stopped Repro, so the shell sees the
/// usual exit status.
fn exit_with(number: i32) {
    // SAFETY: `signal` and `raise` are async-signal-safe.
    unsafe {
        signal(number, DEFAULT);
        raise(number);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registered(group: i32) -> bool {
        GROUPS
            .iter()
            .any(|slot| slot.load(Ordering::SeqCst) == group)
    }

    #[test]
    fn a_released_tree_leaves_a_newer_group_with_its_id_alone() {
        let mut command = Command::new("sleep");
        command.arg("30");
        let spawning = prepare(&mut command);
        let mut child = command.spawn().unwrap();
        let old = Tree::adopt(&child).unwrap();
        drop(spawning);
        old.kill();
        child.wait().unwrap();
        // A new group that was given the same id.
        let new = Tree::adopt(&child).unwrap();
        drop(old);
        assert!(registered(new.group));
        drop(new);
        assert!(!registered(child.id() as i32));
    }
}
