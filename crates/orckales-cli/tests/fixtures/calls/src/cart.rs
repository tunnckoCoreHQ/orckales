use orckales_core::work;

use crate::money::round;

/// The total of `prices` with a tenth of tax, down to a multiple of 5.
pub fn total(prices: &[u64]) -> u64 {
    work::add(prices.len() as u64 + 1);

    round(tax(subtotal(prices)))
}

fn subtotal(prices: &[u64]) -> u64 {
    prices.iter().sum()
}

#[mutants::skip]
fn tax(amount: u64) -> u64 {
    amount + amount / 10
}
