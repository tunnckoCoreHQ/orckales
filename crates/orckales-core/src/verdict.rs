//! Verdicts: only a check reports a violation of a law.

use serde::Serialize;
use serde_json::Value;

use crate::trace::{encode, same};

/// The check's judgment of one history.
#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Pass,
    Violation(Violation),
}

/// A history broke `law` at `checkpoint`.
#[derive(Clone, Debug, PartialEq)]
pub struct Violation {
    pub checkpoint: String,
    /// The law broken, which shrinking preserves.
    pub law: String,
    pub difference: String,
    /// The observed and the owed value, which the failure prints.
    pub values: Option<(Value, Value)>,
}

impl Verdict {
    /// This verdict when it is a violation, otherwise the next comparison's:
    /// comparisons chain as `differs(..).and(|| differs(..))`.
    pub fn and(self, next: impl FnOnce() -> Verdict) -> Verdict {
        match self {
            Verdict::Pass => next(),
            violation => violation,
        }
    }
}

/// A violation of `law` at `checkpoint`.
pub fn violation(checkpoint: &str, law: &str, difference: &str) -> Verdict {
    Verdict::Violation(Violation {
        checkpoint: checkpoint.to_string(),
        law: law.to_string(),
        difference: difference.to_string(),
        values: None,
    })
}

/// One exact comparison: a violation of `law` at `checkpoint` when `actual`
/// and `expected` are different data, with both values attached. A float is
/// its bit pattern, so `0.0` differs from `-0.0`.
pub fn differs(
    checkpoint: &str,
    law: &str,
    actual: impl Serialize,
    expected: impl Serialize,
) -> Verdict {
    let actual = encode(checkpoint, actual);
    let expected = encode(checkpoint, expected);
    if same(&actual, &expected) {
        return Verdict::Pass;
    }

    Verdict::Violation(Violation {
        checkpoint: checkpoint.to_string(),
        law: law.to_string(),
        difference: "the observed value differs from the owed value".to_string(),
        values: Some((actual, expected)),
    })
}
