use crate::zero::is_zero;

/// How many steps count `number` down to zero.
pub fn steps(mut number: u64) -> u64 {
    let mut steps = 0;
    while !is_zero(number) {
        number = number.saturating_sub(1);
        steps += 1;
    }

    steps
}

/// Two times `number`.
pub fn twice(number: u64) -> u64 {
    number * 2
}
