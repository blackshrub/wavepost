//! Runs what the WhatsApp library does for one number, so that a fault in there stays with that number.

use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tracing::{Instrument, Span};
use whatsapp_rust::TokioRuntime;
use whatsapp_rust::wacore::runtime::{AbortHandle, Runtime};

use crate::guard;

type Task<T = ()> = Pin<Box<dyn Future<Output = T> + Send>>;

pub(super) struct Careful {
    /// Told about every fault. The connection may have lost the part that reads or the part that answers.
    pub broken: Arc<dyn Fn() + Send + Sync>,
    /// Names the device on every line that the library writes to the log.
    pub whose: Span,
}

impl Careful {
    fn kept(&self, task: Task) -> Task {
        let broken = self.broken.clone();
        let task = async move {
            if guard::task(task).await.is_err() {
                broken();
            }
        };
        Box::pin(task.instrument(self.whose.clone()))
    }
}

impl Runtime for Careful {
    fn spawn(&self, task: Task) -> AbortHandle {
        TokioRuntime.spawn(self.kept(task))
    }

    fn spawn_detached(&self, task: Task) {
        TokioRuntime.spawn_detached(self.kept(task));
    }

    fn sleep(&self, time: Duration) -> Task {
        TokioRuntime.sleep(time)
    }

    fn spawn_blocking(&self, f: Box<dyn FnOnce() + Send + 'static>) -> Task {
        let (broken, whose) = (self.broken.clone(), self.whose.clone());
        TokioRuntime.spawn_blocking(Box::new(move || {
            let _whose = whose.enter();
            if guard::work(f).is_err() {
                broken();
            }
        }))
    }

    fn yield_now(&self) -> Option<Task> {
        TokioRuntime.yield_now()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    #[tokio::test]
    async fn a_fault_in_the_library_is_told_and_goes_no_further() {
        let told = Arc::new(AtomicU32::new(0));
        let count = told.clone();
        let broken = Arc::new(move || {
            count.fetch_add(1, Ordering::Relaxed);
        });
        let run = Careful { broken, whose: Span::none() };
        run.spawn_blocking(Box::new(|| panic!("a file"))).await;
        run.spawn_detached(Box::pin(async { panic!("a message") }));
        let (tx, rx) = tokio::sync::oneshot::channel();
        run.spawn(Box::pin(async { tx.send(7).unwrap() })).detach();
        assert_eq!(rx.await, Ok(7));
        while told.load(Ordering::Relaxed) < 2 {
            run.sleep(Duration::from_millis(1)).await;
        }
    }

    #[tokio::test]
    async fn a_line_of_the_library_says_whose_it_is() {
        use tracing_subscriber::layer::SubscriberExt;
        let _log = tracing::subscriber::set_default(tracing_subscriber::registry().with(crate::log::Kept));
        let run = Careful { broken: Arc::new(|| {}), whose: tracing::error_span!("number", device = %"shop") };
        let (tx, rx) = tokio::sync::oneshot::channel();
        run.spawn_detached(Box::pin(async {
            tracing::warn!("retry receipt without a session");
            tx.send(()).unwrap();
        }));
        rx.await.unwrap();
        let lines = crate::log::last();
        let line = lines.iter().find(|l| l.text.starts_with("retry receipt")).unwrap();
        assert_eq!(line.text, "retry receipt without a session device=shop");
    }
}
