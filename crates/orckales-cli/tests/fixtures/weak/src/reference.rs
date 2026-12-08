/// How many digits the reference `number` of a parcel prints.
pub fn width(mut number: u64) -> u64 {
    let mut width = 0;
    while number > 0 {
        number /= 10;
        width += 1;
    }

    width.max(1)
}
