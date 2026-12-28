//! What the system tells about this program, and what it lets the program ask for. Every system has its own words for it,
//! so they stand together here.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(unix)]
pub use unix::{disk, limit_memory, more_open_files, program, thread_time, unseen};
#[cfg(windows)]
pub use windows::{colours, disk, hear_ctrl_c, limit_memory, more_open_files, program, thread_time, unseen};

/// The disk under a folder, in bytes.
#[derive(Debug, Clone, Copy)]
pub struct Disk {
    pub total: u64,
    /// What this user may still write.
    pub free: u64,
}

/// This program from its start until now. A 0 stands for what the system does not tell.
#[derive(Debug, Clone, Copy, Default)]
pub struct Program {
    pub cpu_seconds: f64,
    pub threads: u64,
    pub memory_bytes: u64,
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    #[test]
    fn the_disk_has_a_size_and_a_missing_folder_has_none() {
        let dir = tempfile::tempdir().unwrap();
        let disk = super::disk(dir.path()).unwrap();
        assert!(disk.total > 0 && disk.free <= disk.total, "{disk:?}");
        assert!(super::disk(&dir.path().join("missing")).is_none());
    }

    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    #[test]
    fn the_program_knows_its_time_threads_and_memory() {
        let before = super::thread_time();
        // Longer than the steps in which the systems count.
        while super::thread_time() < before + Duration::from_millis(50) {}
        let program = super::program();
        assert!(program.cpu_seconds >= 0.03 && program.threads > 0 && program.memory_bytes > 1 << 20, "{program:?}");
    }
    /// In a program of its own, because the limit holds for all of it and never goes away.
    #[test]
    fn a_program_cannot_take_more_memory_than_its_limit() {
        const ALONE: &str = "WAVEPOST_TEST_MEMORY";
        const PIECE: usize = 16 * 1024 * 1024;
        if std::env::var_os(ALONE).is_some() {
            super::limit_memory(512 * 1024 * 1024).unwrap();
            let mut taken = Vec::new();
            for _ in 0..128 {
                let mut piece: Vec<u8> = Vec::new();
                if piece.try_reserve_exact(PIECE).is_err() {
                    std::process::exit(1);
                }
                piece.resize(PIECE, 1);
                taken.push(piece);
            }
            println!("it took {} MB", taken.len() * 16);
            return;
        }
        let name = "system::tests::a_program_cannot_take_more_memory_than_its_limit";
        let mut alone = std::process::Command::new(std::env::current_exe().unwrap());
        let run = alone.args(["--exact", name, "--nocapture"]).env(ALONE, "1").output().unwrap();
        let said = String::from_utf8_lossy(&run.stdout);
        assert!(!run.status.success() && said.contains("running 1 test") && !said.contains("it took"), "{said}");
    }
}
