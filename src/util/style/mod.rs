//! CLI presentation: per-stream colors, tables, progress and command-specific formatting.
pub mod progress;
pub mod table;
pub mod view;

use colored::Colorize;
use std::{
    io::{self, IsTerminal},
    sync::atomic::{AtomicI8, Ordering},
};

static COLOR: AtomicI8 = AtomicI8::new(-1);

#[derive(Clone, Copy)]
pub enum Tone {
    Accent,
    Success,
    Warning,
    Error,
    Muted,
}

pub fn init() {
    // colored normally checks stdout only. Gate each stream below so stderr
    // progress can still be colored when JSON stdout is redirected.
    colored::control::set_override(true);
}

pub fn configure(color: Option<bool>) {
    COLOR.store(
        match color {
            Some(true) => 1,
            Some(false) => 0,
            None => -1,
        },
        Ordering::Relaxed,
    );
}

fn enabled(terminal: bool) -> bool {
    match COLOR.load(Ordering::Relaxed) {
        1 => return true,
        0 => return false,
        _ => {}
    }
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var("CLICOLOR_FORCE").is_ok_and(|v| v != "0" && !v.is_empty()) {
        return true;
    }
    terminal
        && std::env::var("TERM").as_deref() != Ok("dumb")
        && std::env::var("CLICOLOR").as_deref() != Ok("0")
}

fn paint(text: &str, tone: Tone, terminal: bool) -> String {
    if !enabled(terminal) {
        return text.to_owned();
    }
    match tone {
        Tone::Accent => text.cyan().bold(),
        Tone::Success => text.green(),
        Tone::Warning => text.yellow(),
        Tone::Error => text.red().bold(),
        Tone::Muted => text.dimmed(),
    }
    .to_string()
}

pub fn stdout(text: &str, tone: Tone) -> String {
    paint(text, tone, io::stdout().is_terminal())
}
pub fn stderr(text: &str, tone: Tone) -> String {
    paint(text, tone, io::stderr().is_terminal())
}
