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

pub fn under(text: impl Display) {
    line(format_args!("  {text}"));
}

pub fn reader_gone() -> bool {
    READER_GONE.load(Ordering::SeqCst)
}

fn line(text: std::fmt::Arguments<'_>) {
    if writeln!(std::io::stdout(), "{text}").is_err() {
        READER_GONE.store(true, Ordering::SeqCst);
    }
}

pub enum Stop {
    Refused { cause: String, fix: String },
    Failed { message: String, log: String },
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
