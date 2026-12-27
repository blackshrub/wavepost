//! macOS has no /proc. One call of its library knows the threads and the memory, and Rust does not count it as safe.

use libc::{PROC_PIDTASKINFO, c_int, proc_pidinfo, proc_taskinfo};

/// The threads of this program, and its memory in bytes.
pub fn threads_and_memory() -> Option<(u64, u64)> {
    let size = size_of::<proc_taskinfo>() as c_int;
    let own = c_int::try_from(std::process::id()).ok()?;
    // SAFETY: these are plain numbers, for which zero is a value, and the call gets their true size.
    let (task, written) = unsafe {
        let mut task: proc_taskinfo = std::mem::zeroed();
        let written = proc_pidinfo(own, PROC_PIDTASKINFO, 0, (&raw mut task).cast(), size);
        (task, written)
    };
    (written == size).then_some((u64::try_from(task.pti_threadnum).unwrap_or(0), task.pti_resident_size))
}
