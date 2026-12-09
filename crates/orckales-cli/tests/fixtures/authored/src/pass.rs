use crate::fare::CAP;

/// The cents of a pass for `days` days. A day costs three times `CAP`.
pub fn pass(days: u64) -> u64 {
    days * CAP * 3
}
