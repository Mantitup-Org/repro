//! Stop a process and its children with a job object. Python from Microsoft's
//! store leaves the job, so its processes are also looked up by their parent.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::AsRawHandle;
use std::process::{Child, Command};
use std::ptr;

#[repr(C)]
#[derive(Default)]
struct ExtendedLimits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    min_working_set: usize,
    max_working_set: usize,
    active_processes: u32,
    affinity: usize,
    priority_class: u32,
    scheduling_class: u32,
    io_counters: [u64; 6],
    memory: [usize; 4],
}

/// One process in a snapshot of all of them: `PROCESSENTRY32W`.
#[repr(C)]
struct Entry {
    size: u32,
    usage: u32,
    id: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    file: [u16; 260],
}

const SNAPSHOT_PROCESSES: u32 = 2;
const TERMINATE_AND_QUERY: u32 = 0x0001 | 0x1000;
const EXTENDED_LIMIT_INFORMATION: i32 = 9;
const KILL_ON_JOB_CLOSE: u32 = 0x2000;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateJobObjectW(attributes: *const c_void, name: *const u16) -> *mut c_void;
    fn SetInformationJobObject(
        job: *mut c_void,
        class: i32,
        info: *const c_void,
        length: u32,
    ) -> i32;
    fn AssignProcessToJobObject(job: *mut c_void, process: *mut c_void) -> i32;
    fn TerminateJobObject(job: *mut c_void, code: u32) -> i32;
    fn CloseHandle(handle: *mut c_void) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, process: u32) -> *mut c_void;
    fn Process32FirstW(snapshot: *mut c_void, entry: *mut Entry) -> i32;
    fn Process32NextW(snapshot: *mut c_void, entry: *mut Entry) -> i32;
    fn OpenProcess(access: u32, inherit: i32, id: u32) -> *mut c_void;
    fn TerminateProcess(process: *mut c_void, code: u32) -> i32;
    fn GetProcessTimes(
        process: *mut c_void,
        created: *mut u64,
        exited: *mut u64,
        kernel: *mut u64,
        user: *mut u64,
    ) -> i32;
}

/// A job object. Windows also ends the job if Repro itself is stopped.
pub struct Tree(*mut c_void);

/// Stop everything a running process started. The job may have lost it.
pub fn kill_descendants(child: &Child) {
    let parents = parents();
    let mut found = vec![(child.id(), created(child.as_raw_handle()))];
    let mut at = 0;
    while let Some(&(parent, since)) = found.get(at) {
        at += 1;
        for &(id, _) in parents.iter().filter(|(_, of)| *of == parent) {
            // SAFETY: the handle is checked, used and closed here.
            unsafe {
                let process = OpenProcess(TERMINATE_AND_QUERY, 0, id);
                if process.is_null() {
                    continue;
                }
                // Windows reuses ids, so an older process has another parent.
                let time = created(process);
                if time >= since && time > 0 && !found.iter().any(|(known, _)| *known == id) {
                    TerminateProcess(process, 1);
                    found.push((id, time));
                }
                CloseHandle(process);
            }
        }
    }
}

/// Every process with its parent.
fn parents() -> Vec<(u32, u32)> {
    let mut found = Vec::new();
    // SAFETY: `entry` has the size it names, and the snapshot is closed once.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(SNAPSHOT_PROCESSES, 0);
        if snapshot.is_null() || snapshot as isize == -1 {
            return found;
        }
        let mut entry: Entry = std::mem::zeroed();
        entry.size = size_of::<Entry>() as u32;
        let mut more = Process32FirstW(snapshot, &raw mut entry);
        while more != 0 {
            found.push((entry.id, entry.parent));
            more = Process32NextW(snapshot, &raw mut entry);
        }
        CloseHandle(snapshot);
    }
    found
}

/// When a process started, or 0 if Windows does not say.
fn created(process: *mut c_void) -> u64 {
    let mut times = [0_u64; 4];
    let [created, exited, kernel, user] = &mut times;
    // SAFETY: a FILETIME has the size of a u64, and all four outlive the call.
    let known = unsafe { GetProcessTimes(process, created, exited, kernel, user) };
    if known == 0 { 0 } else { times[0] }
}

// SAFETY: a job handle may be used and closed from any thread.
unsafe impl Send for Tree {}

/// Held while a child starts. Windows needs nothing here.
pub struct Spawning;

pub fn prepare(_: &mut Command) -> Spawning {
    Spawning
}

impl Tree {
    pub fn adopt(child: &Child) -> io::Result<Self> {
        let limits = ExtendedLimits {
            flags: KILL_ON_JOB_CLOSE,
            ..Default::default()
        };
        // SAFETY: the handles are live, and `limits` matches the layout of
        // JOBOBJECT_EXTENDED_LIMIT_INFORMATION and outlives the call.
        unsafe {
            let job = CreateJobObjectW(ptr::null(), ptr::null());
            if job.is_null() {
                return Err(io::Error::last_os_error());
            }
            let tree = Self(job);
            if SetInformationJobObject(
                job,
                EXTENDED_LIMIT_INFORMATION,
                (&raw const limits).cast(),
                size_of::<ExtendedLimits>() as u32,
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            if AssignProcessToJobObject(job, child.as_raw_handle()) == 0 {
                let err = io::Error::last_os_error();
                // A process that has already exited cannot join a job.
                if err.kind() != io::ErrorKind::PermissionDenied {
                    return Err(err);
                }
            }
            Ok(tree)
        }
    }

    pub fn kill(&self) {
        // SAFETY: the job handle stays open until `drop`.
        unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        // SAFETY: this is the only place that closes the handle.
        unsafe { CloseHandle(self.0) };
    }
}
