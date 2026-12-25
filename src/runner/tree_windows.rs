//! Stop a process and its children with a job object.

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
}

/// A job object. Windows also ends the job if Repro itself is stopped.
pub struct Tree(*mut c_void);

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
