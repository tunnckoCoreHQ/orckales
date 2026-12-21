/// `amount` down to a multiple of 5.
pub fn round(amount: u64) -> u64 {
    amount - amount % 5
}

pub fn double(amount: u64) -> u64 {
    amount * 2
}

#[cfg(feature = "cents")]
pub fn cents(amount: u64) -> u64 {
    amount * 100
}
