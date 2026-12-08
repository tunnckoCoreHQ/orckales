/// `amount` down to a multiple of 5.
pub fn round(amount: u64) -> u64 {
    amount - amount % 5
}

/// No function that the oracle owns reaches this one.
pub fn double(amount: u64) -> u64 {
    amount * 2
}
