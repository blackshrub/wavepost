//! The last warnings and errors, kept in memory so that they can be read without a terminal.

use std::collections::VecDeque;
use std::fmt::{Debug, Write};

use parking_lot::Mutex;
use schemars::JsonSchema;
use serde::Serialize;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::Layer;
use tracing_subscriber::layer::Context;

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

impl<S: Subscriber> Layer<S> for Kept {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let level = match *event.metadata().level() {
            Level::ERROR => "error",
            Level::WARN => "warn",
            _ => return,
        };
        let mut words = Words::default();
        event.record(&mut words);
        keep(level, words.message + &words.fields);
    }
}

fn keep(level: &'static str, mut text: String) {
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

/// The newest first.
pub fn last() -> Vec<Line> {
    LINES.lock().iter().rev().cloned().collect()
}
