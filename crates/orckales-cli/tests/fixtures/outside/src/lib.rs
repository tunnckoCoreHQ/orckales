//! The greeting is in a file outside this package, which a copy of the
//! package does not hold.

const GREETING: &str = include_str!("../../greeting.txt");

/// The greeting for `name`.
pub fn greet(name: &str) -> String {
    format!("{}, {name}", GREETING.trim_end())
}
