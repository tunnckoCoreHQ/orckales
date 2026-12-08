//! The output protocol of the gap check: every line is `orckales: <kind> ...`,
//! and one `done` line ends every run.

use std::fmt::Display;
use std::process::ExitCode;

pub const EXIT_GAPS: u8 = 1;
pub const EXIT_REFUSED: u8 = 2;
pub const EXIT_ERROR: u8 = 3;

pub fn say(kind: &str, text: impl Display) {
    println!("orckales: {kind} {text}");
}

/// A line that belongs to the protocol line above it.
pub fn under(text: impl Display) {
    println!("  {text}");
}

/// Why a run ended without a result.
pub enum Stop {
    /// The request cannot run as given. `fix` is the one thing to do.
    Refused { cause: String, fix: String },
    /// The run broke. `log` is what `error.log` keeps.
    Failed { message: String, log: String },
    /// A signal stopped the run.
    Signalled(i32),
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
