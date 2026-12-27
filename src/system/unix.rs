use std::path::Path;
use std::time::Duration;

use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
use rustix::time::{ClockId, clock_gettime};

use super::{Disk, Program};

pub fn disk(folder: &Path) -> Option<Disk> {
    let disk = rustix::fs::statvfs(folder).ok()?;
    Some(Disk { total: disk.f_blocks * disk.f_frsize, free: disk.f_bavail * disk.f_frsize })
}

/// The threads of this program, and its memory in bytes.
#[cfg(not(target_os = "macos"))]
fn threads_and_memory() -> Option<(u64, u64)> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let number = |name| status.lines().find_map(|l| l.strip_prefix(name)?.split_whitespace().next()?.parse().ok());
    Some((number("Threads:").unwrap_or(0), number("VmRSS:").unwrap_or(0) * 1024))
}
#[cfg(target_os = "macos")]
use super::macos::threads_and_memory;

pub fn program() -> Program {
    let (threads, memory_bytes) = threads_and_memory().unwrap_or_default();
    Program { cpu_seconds: worked(ClockId::ProcessCPUTime).as_secs_f64(), threads, memory_bytes }
}

fn worked(clock: ClockId) -> Duration {
    let at = clock_gettime(clock);
    Duration::from_secs(u64::try_from(at.tv_sec).unwrap_or(0))
        + Duration::from_nanos(u64::try_from(at.tv_nsec).unwrap_or(0))
}

/// The processor time of this thread.
pub fn thread_time() -> Duration {
    worked(ClockId::ThreadCPUTime)
}

/// systemd and most shells give a program 1,024 open files, and every number, webhook and visitor takes some. The system
/// lets a program raise that itself up to a second, much higher limit. Returns what holds now.
pub fn more_open_files() -> Option<u64> {
    let limit = getrlimit(Resource::Nofile);
    if setrlimit(Resource::Nofile, Rlimit { current: limit.maximum, maximum: limit.maximum }).is_err() {
        // Linux refuses every change while the second limit stands above its own highest number, so that one comes down first.
        let most = std::fs::read_to_string("/proc/sys/fs/nr_open").ok().and_then(|n| n.trim().parse().ok());
        if most > limit.current && limit.current.is_some() {
            let _ = setrlimit(Resource::Nofile, Rlimit { current: most, maximum: most });
        }
        // macOS refuses "as many as you like" and does not say how many it allows, so this asks for less and less.
        #[cfg(target_os = "macos")]
        for most in (10..=20).map(|n| 1 << n).rev().filter(|most| limit.current.is_some_and(|now| now < *most)) {
            if setrlimit(Resource::Nofile, Rlimit { current: Some(most), maximum: limit.maximum }).is_ok() {
                break;
            }
        }
    }
    getrlimit(Resource::Nofile).current
}

/// From here on this program gets no more memory than that.
#[cfg(not(target_os = "macos"))]
pub fn limit_memory(most: u64) -> std::io::Result<()> {
    Ok(setrlimit(Resource::As, Rlimit { current: Some(most), maximum: Some(most) })?)
}

/// macOS refuses such a limit, so the program looks at itself all the time, and ends when it has taken more than that.
#[cfg(target_os = "macos")]
pub fn limit_memory(most: u64) -> std::io::Result<()> {
    let look = move || {
        while program().memory_bytes <= most {
            std::thread::sleep(Duration::from_millis(5));
        }
        std::process::exit(1)
    };
    std::thread::Builder::new().spawn(look).map(|_: std::thread::JoinHandle<()>| ())
}

/// Runs this while the terminal does not show what is typed.
pub fn unseen<T>(read: impl FnOnce() -> T) -> std::io::Result<T> {
    let input = std::io::stdin();
    let usual = tcgetattr(&input)?;
    let mut quiet = usual.clone();
    quiet.local_modes.remove(LocalModes::ECHO);
    tcsetattr(&input, OptionalActions::Now, &quiet)?;
    let done = read();
    tcsetattr(&input, OptionalActions::Now, &usual)?;
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_of_open_files_is_as_high_as_the_system_allows() {
        let now = more_open_files();
        // macOS promises 10,240 to every program, and never "as many as you like".
        let enough = cfg!(target_os = "macos") && now >= Some(10_240);
        assert!(enough || now == getrlimit(Resource::Nofile).maximum, "{now:?}");
    }
}
