macro_rules! oracle_property {
    ($name:ident, $property:expr) => {
        pub fn $name() -> u32 {
            $property
        }
    };
}

oracle_property!(slug_text, 1);

#[test]
fn a_plain_test() {}

#[cfg(test)]
mod tests {
    #[test]
    fn a_nested_plain_test() {}
}

fn main() {}
