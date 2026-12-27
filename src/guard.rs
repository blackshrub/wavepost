//! Keeps a fault where it happens. One broken message, file or request may not stop the numbers beside it.

use std::future::poll_fn;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::task::Poll;
use std::time::Duration;

/// Something in here panicked. Where it was is in the log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Broken;

impl std::fmt::Display for Broken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("A fault in WavePost stopped this piece of work. The log says where.")
    }
}

impl std::error::Error for Broken {}

/// How many faults there were since the start.
pub static FAULTS: AtomicU64 = AtomicU64::new(0);

/// Called once, when the program starts. Tests leave it out and see their panics as usual.
pub fn watch() {
    std::panic::set_hook(Box::new(|info| {
        FAULTS.fetch_add(1, Ordering::Relaxed);
        // Never the words of the panic: they can quote the message somebody wrote.
        let at = info.location().map_or_else(String::new, |l| format!("{}:{}", l.file(), l.line()));
        tracing::error!(
            at,
            "a fault in WavePost. Please report this place: https://github.com/blackshrub/wavepost/issues"
        );
    }));
}

/// Asks from a thread of its own whether this program still gets anything done. After `times` questions in a row that
/// nobody answered within `every`, it ends the program, and whoever started it starts it again.
pub fn answering<F: Future<Output = bool> + Send + 'static>(
    every: Duration,
    times: u32,
    ask: impl Fn() -> F + Send + 'static,
) {
    let program = tokio::runtime::Handle::current();
    std::thread::spawn(move || {
        hung(&program, every, times, ask);
        // Not through the log alone: it may hang with the rest.
        eprintln!(
            "WavePost got nothing done for {} seconds. It ends now, to be started again.",
            (every * times).as_secs()
        );
        std::process::exit(70);
    });
}

/// Comes back when nothing was answered for that long.
fn hung<F: Future<Output = bool> + Send + 'static>(
    program: &tokio::runtime::Handle,
    every: Duration,
    times: u32,
    ask: impl Fn() -> F,
) {
    let mut missed = 0;
    while missed < times {
        let (to, from) = std::sync::mpsc::channel();
        let question = ask();
        program.spawn(async move { to.send(question.await) });
        match from.recv_timeout(every) {
            Ok(_) => {
                missed = 0;
                std::thread::sleep(every);
            }
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => missed += 1,
            // The question went away without an answer, as at the end of the program.
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => std::thread::sleep(every),
        }
    }
}

pub fn work<T>(f: impl FnOnce() -> T) -> Result<T, Broken> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|_| Broken)
}

pub async fn task<F: Future>(f: F) -> Result<F::Output, Broken> {
    let mut f = pin!(f);
    poll_fn(|cx| match work(|| f.as_mut().poll(cx)) {
        Ok(poll) => poll.map(Ok),
        Err(broken) => Poll::Ready(Err(broken)),
    })
    .await
}

/// For a clock or a queue that has to run as long as the program. After a fault it starts again.
pub fn lasting<S, F>(on: S, run: impl Fn(S) -> F + Send + 'static)
where
    S: Clone + Send + 'static,
    F: Future<Output = ()> + Send,
{
    tokio::spawn(async move {
        while task(run(on.clone())).await.is_err() {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn a_program_that_hangs_is_noticed_and_one_that_is_busy_is_not() {
        let every = Duration::from_millis(40);
        let program = tokio::runtime::Builder::new_multi_thread().worker_threads(1).enable_all().build().unwrap();
        let ends = |handle: tokio::runtime::Handle| {
            let (to, from) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                hung(&handle, every, 5, || async { true });
                let _ = to.send(());
            });
            from
        };
        let watched = ends(program.handle().clone());
        assert!(watched.recv_timeout(every * 15).is_err(), "it answers");
        // Shorter than five questions, then forever.
        program.spawn(async move { std::thread::sleep(every * 2) });
        assert!(watched.recv_timeout(every * 10).is_err(), "it was only busy");
        program.spawn(async { std::thread::sleep(Duration::from_secs(5)) });
        assert!(watched.recv_timeout(every * 60).is_ok(), "nothing gets done any more");
        program.shutdown_background();
    }

    #[tokio::test]
    async fn a_fault_comes_back_as_an_answer() {
        assert_eq!(task(async { 1 }).await, Ok(1));
        let broken = task(async {
            tokio::task::yield_now().await;
            panic!("in the middle")
        });
        assert_eq!(broken.await, Err::<(), _>(Broken));
    }

    #[tokio::test]
    async fn a_clock_goes_on_after_a_fault() {
        let turns = Arc::new(AtomicU64::new(0));
        lasting(turns.clone(), async |turns| {
            assert!(turns.fetch_add(1, Ordering::Relaxed) > 1, "the first two turns break");
        });
        while turns.load(Ordering::Relaxed) < 3 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    /// Runs this test again as a program of its own, because the hook belongs to a whole program.
    #[test]
    fn the_log_names_the_place_of_a_fault_and_not_what_was_written() {
        const AGAIN: &str = "WAVEPOST_TEST_FAULT";
        if std::env::var_os(AGAIN).is_some() {
            tracing_subscriber::fmt().with_writer(std::io::stderr).init();
            watch();
            assert_eq!(work(|| panic!("could not read {:?}", "my secret")), Err::<(), _>(Broken));
            assert_eq!(FAULTS.load(Ordering::Relaxed), 1);
            return;
        }
        let name = "guard::tests::the_log_names_the_place_of_a_fault_and_not_what_was_written";
        let mut again = std::process::Command::new(std::env::current_exe().unwrap());
        let ran = again.args([name, "--exact", "--nocapture"]).env(AGAIN, "1").output().unwrap();
        let told = String::from_utf8(ran.stderr).unwrap();
        assert!(ran.status.success() && told.contains("src/guard.rs:") && !told.contains("my secret"), "{told}");
    }
}
