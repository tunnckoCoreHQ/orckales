/// The weight in grams above which a parcel is heavy.
pub const HEAVY: u64 = 2000;
/// The fee in cents of a parcel that is not heavy.
pub const BASE: u64 = 500;

/// The fee in cents for a parcel of `grams`: `BASE`, plus one cent for each
/// gram above `HEAVY`.
pub fn fee(grams: u64) -> u64 {
    if grams > HEAVY {
        BASE + (grams - HEAVY)
    } else {
        BASE
    }
}

/// Whether a parcel of `grams` needs a signature: a heavy parcel does.
pub fn signature(grams: u64) -> bool {
    grams > HEAVY
}

/// The cents of `euros`. No property owns this function.
pub fn cents(euros: u64) -> u64 {
    euros * 100
}
