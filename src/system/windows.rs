//! Windows has no calls for this that Rust counts as safe. Each one here gets only values that live until it returns.

use std::io::Error;
use std::mem::zeroed;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows_sys::Win32::System::Console::{
    ENABLE_ECHO_INPUT, ENABLE_VIRTUAL_TERMINAL_PROCESSING, GetConsoleMode, SetConsoleCtrlHandler, SetConsoleMode,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, GetCurrentProcessId, GetCurrentThread, GetProcessTimes, GetThreadTimes,
};
use windows_sys::core::BOOL;

use super::{Disk, Program};

/// These calls answer 0 when they fail, and Windows keeps the reason.
fn done(answer: BOOL) -> std::io::Result<()> {
    if answer == 0 { Err(Error::last_os_error()) } else { Ok(()) }
}

pub fn disk(folder: &Path) -> Option<Disk> {
    let folder: Vec<u16> = folder.as_os_str().encode_wide().chain([0]).collect();
    let (mut free, mut total) = (0, 0);
    // SAFETY: the name ends with a zero, and both numbers are there to be written.
    done(unsafe { GetDiskFreeSpaceExW(folder.as_ptr(), &mut free, &mut total, null_mut()) }).ok()?;
    Some(Disk { total, free })
}

type Times = unsafe extern "system" fn(HANDLE, *mut FILETIME, *mut FILETIME, *mut FILETIME, *mut FILETIME) -> BOOL;

/// The time in the system and in the program itself, which Windows counts in steps of 100 nanoseconds.
fn worked(times: Times, whose: HANDLE) -> Duration {
    let mut at = [FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 }; 4];
    let [start, end, system, own] = &mut at;
    // SAFETY: the four times are there to be written, and the handle means this program or this thread and is never closed.
    if unsafe { times(whose, start, end, system, own) } == 0 {
        return Duration::ZERO;
    }
    let steps = |t: &FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    Duration::from_nanos((steps(system) + steps(own)) * 100)
}

/// Only the list of all programs has the number of threads.
fn threads() -> Option<u64> {
    // SAFETY: the list is closed below and not used afterwards, and the entry says its own size.
    unsafe {
        let list = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if list == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..zeroed() };
        let mut found = None;
        let mut more = Process32FirstW(list, &mut entry);
        while more != 0 && found.is_none() {
            found = (entry.th32ProcessID == GetCurrentProcessId()).then_some(u64::from(entry.cntThreads));
            more = Process32NextW(list, &mut entry);
        }
        CloseHandle(list);
        found
    }
}

pub fn program() -> Program {
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: these are plain numbers, for which zero is a value, and the call gets their true size.
    let memory = unsafe {
        let mut memory = PROCESS_MEMORY_COUNTERS { cb: size, ..zeroed() };
        done(K32GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, size)).map(|()| memory.WorkingSetSize as u64)
    };
    Program {
        // SAFETY: it only says which program is meant.
        cpu_seconds: worked(GetProcessTimes, unsafe { GetCurrentProcess() }).as_secs_f64(),
        threads: threads().unwrap_or(0),
        memory_bytes: memory.unwrap_or(0),
    }
}

/// The processor time of this thread. Windows counts it in steps of about 16 milliseconds.
pub fn thread_time() -> Duration {
    // SAFETY: it only says which thread is meant.
    worked(GetThreadTimes, unsafe { GetCurrentThread() })
}

/// Windows has no such limit.
pub fn more_open_files() -> Option<u64> {
    None
}

/// From here on this program gets no more memory than that.
pub fn limit_memory(most: u64) -> std::io::Result<()> {
    // SAFETY: the limits are plain numbers, for which zero is a value, and the call gets their true size. The job stays
    // for as long as this program is in it.
    unsafe {
        let job = CreateJobObjectW(null(), null());
        if job.is_null() {
            return Err(Error::last_os_error());
        }
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = zeroed();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        limits.ProcessMemoryLimit = usize::try_from(most).unwrap_or(usize::MAX);
        let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
        let kind = JobObjectExtendedLimitInformation;
        let set = done(SetInformationJobObject(job, kind, (&raw const limits).cast(), size))
            .and_then(|()| done(AssignProcessToJobObject(job, GetCurrentProcess())));
        CloseHandle(job);
        set
    }
}

/// A program inherits "take no notice of Ctrl+C" from the one that started it, for example from a service or a script.
pub fn hear_ctrl_c() {
    // SAFETY: without a function this only clears that mark.
    let _ = done(unsafe { SetConsoleCtrlHandler(None, 0) });
}

/// Lets a console of before Windows Terminal understand colours and the moves of the cursor.
pub fn colours() {
    let output = std::io::stdout().as_raw_handle();
    let mut usual = 0;
    // SAFETY: the output stays open for the whole program. One that is no console keeps what it has.
    let _ = done(unsafe { GetConsoleMode(output, &mut usual) })
        .and_then(|()| done(unsafe { SetConsoleMode(output, usual | ENABLE_VIRTUAL_TERMINAL_PROCESSING) }));
}

/// Runs this while the terminal does not show what is typed.
pub fn unseen<T>(read: impl FnOnce() -> T) -> std::io::Result<T> {
    let input = std::io::stdin().as_raw_handle();
    let mut usual = 0;
    // SAFETY: the input stays open for the whole program.
    done(unsafe { GetConsoleMode(input, &mut usual) })?;
    // SAFETY: as above.
    done(unsafe { SetConsoleMode(input, usual & !ENABLE_ECHO_INPUT) })?;
    let answer = read();
    // SAFETY: as above.
    done(unsafe { SetConsoleMode(input, usual) })?;
    Ok(answer)
}
