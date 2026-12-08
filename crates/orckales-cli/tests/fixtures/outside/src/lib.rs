const GREETING: &str = include_str!("../../greeting.txt");

/// The greeting for `name`.
pub fn greet(name: &str) -> String {
    format!("{}, {name}", GREETING.trim_end())
}
