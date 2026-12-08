use orckales_core::work;

/// `prices` from the lowest to the highest.
pub fn by_price(prices: &[u64]) -> Vec<u64> {
    if in_order(prices) {
        return prices.to_vec();
    }

    work::add(prices.len() as u64);
    let mut sorted = prices.to_vec();
    sorted.sort_unstable();

    sorted
}

fn in_order(prices: &[u64]) -> bool {
    prices.windows(2).all(|pair| pair[0] <= pair[1])
}
