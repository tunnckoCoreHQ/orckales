macro_rules! oracle_property {
    ($name:ident, $property:expr) => {
        pub fn $name() -> u32 {
            $property
        }
    };
}

#[ignore]
oracle_property!(slug_text, 1);

#[should_panic]
pub fn inverted() {}

fn main() {}
