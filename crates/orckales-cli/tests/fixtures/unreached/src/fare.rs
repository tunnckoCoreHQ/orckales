/// The stops up to which a ride is short.
pub const SHORT: u64 = 3;
/// The stops above which a ride is long.
pub const LONG: u64 = 10;
/// The fare in cents of a short ride.
pub const FLAT: u64 = 200;
/// The cents for each stop after `SHORT`.
pub const STEP: u64 = 50;
/// The price in cents of a day pass.
pub const DAY: u64 = 1200;

/// The fare in cents of a ride of `stops` stops: `FLAT` for a short ride,
/// half a day pass for a long ride, and for the others `FLAT` and `STEP`
/// for each stop after `SHORT`.
pub fn fare(stops: u64) -> u64 {
    if stops <= SHORT {
        return FLAT;
    }
    if stops > LONG {
        return DAY / 2;
    }

    FLAT + STEP * (stops - SHORT)
}
