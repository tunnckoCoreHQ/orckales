//! The output protocol of the gap check: every line is `orckales: <kind> ...`,
//! and one `done` line ends every run.

use std::fmt::Display;
use std::io::Write;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};

use super::process::Interrupt;

pub const EXIT_GAPS: u8 = 1;
pub const EXIT_REFUSED: u8 = 2;
pub const EXIT_ERROR: u8 = 3;

static READER_GONE: AtomicBool = AtomicBool::new(false);

pub fn say(kind: &str, text: impl Display) {
    line(format_args!("orckales: {kind} {text}"));
}

/// A line that belongs to the protocol line above it.
pub fn under(text: impl Display) {
    line(format_args!("  {text}"));
}

/// True when a line could not be written: the reader of the output is gone,
/// as in `cargo orckales gaps | head`.
pub fn reader_gone() -> bool {
    READER_GONE.load(Ordering::SeqCst)
}

/// `println!` panics when the reader is gone, and a panic would leave the
/// child processes running. The run stops at its next poll instead.
fn line(text: std::fmt::Arguments<'_>) {
    if writeln!(std::io::stdout(), "{text}").is_err() {
        READER_GONE.store(true, Ordering::SeqCst);
    }
}

/// Why a run ended without a result.
pub enum Stop {
    /// The request cannot run as given. `fix` is the one thing to do.
    Refused { cause: String, fix: String },
    /// The run broke. `log` is what `error.log` keeps.
    Failed { message: String, log: String },
    /// A signal or a reader that is gone stopped the run.
    Interrupted(Interrupt),
}

impl Stop {
    pub fn refused(cause: impl Into<String>, fix: impl Into<String>) -> Self {
        Stop::Refused {
            cause: cause.into(),
            fix: fix.into(),
        }
    }

    pub fn failed(message: impl Into<String>, log: impl Into<String>) -> Self {
        Stop::Failed {
            message: message.into(),
            log: log.into(),
        }
    }
}

pub fn exit(code: u8) -> ExitCode {
    ExitCode::from(code)
}
