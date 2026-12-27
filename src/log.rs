//! The last warnings and errors, kept in memory so that they can be read without a terminal.

use std::borrow::Cow;
use std::collections::{HashMap, VecDeque};
use std::fmt::{Debug, Write};
use std::io;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use regex::Regex;
use schemars::JsonSchema;
use serde::Serialize;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::LookupSpan;

const MOST: usize = 300;
static LINES: Mutex<VecDeque<Line>> = Mutex::new(VecDeque::new());

#[derive(Debug, Clone, Serialize, JsonSchema)]
pub struct Line {
    /// Unix seconds.
    pub at: i64,
    /// `warn` or `error`.
    pub level: &'static str,
    pub text: String,
    /// How often it came in a row.
    pub times: u32,
}

/// Takes the warnings and errors that the filter of the log lets through.
pub struct Kept;

#[derive(Default)]
struct Words {
    message: String,
    fields: String,
}

impl Visit for Words {
    fn record_debug(&mut self, field: &Field, value: &dyn Debug) {
        let _ = match field.name() {
            "message" => write!(self.message, "{value:?}"),
            name => write!(self.fields, " {name}={value:?}"),
        };
    }
}

/// What a span says about every line in it, such as the device.
struct Said(String);

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for Kept {
    fn on_new_span(&self, about: &Attributes<'_>, id: &Id, all: Context<'_, S>) {
        let mut words = Words::default();
        about.record(&mut words);
        if let Some(span) = all.span(id) {
            span.extensions_mut().insert(Said(words.fields));
        }
    }

    fn on_event(&self, event: &Event<'_>, all: Context<'_, S>) {
        let level = match *event.metadata().level() {
            Level::ERROR => "error",
            Level::WARN => "warn",
            _ => return,
        };
        let mut words = Words::default();
        event.record(&mut words);
        for span in all.event_scope(event).into_iter().flatten() {
            // A line that names its device itself says it once.
            if let Some(said) = span.extensions().get::<Said>().filter(|said| !words.fields.contains(&said.0)) {
                words.fields += &said.0;
            }
        }
        keep(level, &(words.message + &words.fields));
    }
}

/// One place in the code writes at most this many lines in a minute, or one fault would fill the disk with the same line.
const PER_MINUTE: u32 = 60;

/// Leaves out what one place in the code says too often. Whoever asks for `debug` gets everything of that level.
#[derive(Default)]
pub struct Calm(Mutex<HashMap<(String, u64), (Instant, u32)>>);

/// Where a line of the WhatsApp library comes from: all of them reach us through one place, which names the real one.
#[derive(Default)]
struct Place(String, u64);

impl Visit for Place {
    fn record_debug(&mut self, _: &Field, _: &dyn Debug) {}

    fn record_str(&mut self, field: &Field, value: &str) {
        if field.name() == "log.file" {
            value.clone_into(&mut self.0);
        }
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        if field.name() == "log.line" {
            self.1 = value;
        }
    }
}

impl<S: Subscriber> Layer<S> for Calm {
    fn event_enabled(&self, event: &Event<'_>, _: Context<'_, S>) -> bool {
        let about = event.metadata();
        if *about.level() > Level::INFO {
            return true;
        }
        let mut place = Place(about.file().unwrap_or_default().to_owned(), about.line().unwrap_or_default().into());
        event.record(&mut place);
        let mut places = self.0.lock();
        let (since, lines) = places.entry((place.0, place.1)).or_insert((Instant::now(), 0));
        if since.elapsed() >= Duration::from_secs(60) {
            (*since, *lines) = (Instant::now(), 0);
        }
        *lines += 1;
        if *lines == PER_MINUTE {
            let now = jiff::Timestamp::now();
            let left_out = "The next line came 60 times in a minute. More of it is left out until the minute is over.";
            let _ = io::Write::write_all(&mut Out, format!("{now:.6}  WARN wavepost::log: {left_out}\n").as_bytes());
        }
        *lines <= PER_MINUTE
    }
}

/// Takes the numbers of people out of a line. The WhatsApp library writes some of them, and a log is read by many.
pub fn hidden(line: &str) -> Cow<'_, str> {
    static NUMBER: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"\+?\d{5,}(?:[.:_]\d+)*(@(?:s\.whatsapp\.net|c\.us|lid|hosted(?:\.lid)?)|-\d+@g\.us)")
            .expect("a pattern")
    });
    // Most lines have none, and this is quicker than the pattern.
    if line.contains('@') { NUMBER.replace_all(line, "***$1") } else { Cow::Borrowed(line) }
}

/// The output of the log.
pub struct Out;

impl io::Write for Out {
    /// A line comes in one piece.
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        io::Write::write_all(&mut io::stdout(), hidden(&String::from_utf8_lossy(line)).as_bytes())?;
        Ok(line.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        io::Write::flush(&mut io::stdout())
    }
}

fn keep(level: &'static str, text: &str) {
    let mut text = hidden(text).into_owned();
    if let Some((end, _)) = text.char_indices().nth(1000) {
        text.truncate(end);
    }
    let at = crate::core::now();
    let mut lines = LINES.lock();
    if let Some(last) = lines.back_mut().filter(|l| l.text == text) {
        (last.at, last.times) = (at, last.times + 1);
        return;
    }
    if lines.len() == MOST {
        lines.pop_front();
    }
    lines.push_back(Line { at, level, text, times: 1 });
}

/// What was said about one device, the newest first.
pub fn about(device: &str) -> Vec<Line> {
    let names = [format!(" device={device}"), format!(" device=\"{device}\"")];
    // The name ends there, or `shop` would also find `shop-2`.
    let named = |l: &&Line| {
        names.iter().any(|name| {
            l.text.match_indices(name).any(|(at, _)| l.text[at + name.len()..].chars().next().is_none_or(|c| c == ' '))
        })
    };
    LINES.lock().iter().rev().filter(named).cloned().collect()
}

/// The newest first.
pub fn last() -> Vec<Line> {
    LINES.lock().iter().rev().cloned().collect()
}

#[cfg(test)]
mod hiding {
    #[test]
    fn a_line_has_no_number_of_a_person() {
        for (line, shown) in [
            ("no vote key for 6281234567890@s.whatsapp.net", "no vote key for ***@s.whatsapp.net"),
            ("session 6281234567890:12@s.whatsapp.net.0", "session ***@s.whatsapp.net.0"),
            ("sender 123456789012345.0:3@lid gone", "sender ***@lid gone"),
            ("group 6281234567890-1600000000@g.us", "group ***-1600000000@g.us"),
            (
                "group 120363025246125486@g.us and status@broadcast",
                "group 120363025246125486@g.us and status@broadcast",
            ),
            ("took 1234567 ms", "took 1234567 ms"),
        ] {
            assert_eq!(super::hidden(line), shown);
        }
    }
}

#[cfg(test)]
mod calm {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU32, Ordering};

    use super::*;

    struct Count(Arc<AtomicU32>);

    impl<S: Subscriber> Layer<S> for Count {
        fn on_event(&self, _: &Event<'_>, _: Context<'_, S>) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn one_fault_does_not_fill_the_log() {
        use tracing_subscriber::layer::SubscriberExt;

        let written = Arc::new(AtomicU32::new(0));
        let all = tracing_subscriber::registry().with(Calm::default()).with(Count(written.clone()));
        tracing::subscriber::with_default(all, || {
            let took = || written.swap(0, Ordering::Relaxed);
            for person in 0..5000 {
                tracing::warn!("no session for person {person}");
            }
            assert_eq!(took(), PER_MINUTE);
            tracing::warn!("another fault is still told");
            assert_eq!(took(), 1);
            // Two places of the WhatsApp library, which reach the log through the same line of code.
            for line in [7u64, 8] {
                for _ in 0..5000 {
                    tracing::warn!(log.file = "retry.rs", log.line = line, "asked again");
                }
            }
            assert_eq!(took(), 2 * PER_MINUTE);
        });
    }
}
