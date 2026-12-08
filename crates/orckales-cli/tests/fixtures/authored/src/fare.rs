/// The fare in cents of a ride of one stop.
pub const BASE: u64 = 200;
/// The cents that each stop after the first adds.
pub const STEP: u64 = 50;
/// The most that a ride costs, in cents.
pub const CAP: u64 = 500;

/// The fare in cents of a ride of `stops` stops: `BASE`, plus `STEP` for
/// each stop after the first, and never more than `CAP`.
pub fn fare(stops: u64) -> u64 {
    let extra = stops.saturating_sub(1) * STEP;

    capped(BASE + extra)
}

/// `cents`, and never more than `CAP`.
pub fn capped(cents: u64) -> u64 {
    cents.min(CAP)
}

/// Whether a ride of `stops` stops costs nothing. No property owns this
/// function.
pub fn free(stops: u64) -> bool {
    stops == 0
}
