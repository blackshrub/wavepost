//! The last warnings and errors, kept in memory so that they can be read without a terminal.

use std::borrow::Cow;
use std::collections::VecDeque;
use std::fmt::{Debug, Write};
use std::io;
use std::sync::LazyLock;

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
