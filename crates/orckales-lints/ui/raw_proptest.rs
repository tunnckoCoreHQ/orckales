macro_rules! oracle_property {
    ($name:ident, $property:expr) => {
        pub fn $name() -> u32 {
            $property
        }
    };
}

macro_rules! proptest {
    ($($tokens:tt)*) => {};
}

pub struct TestRunner;

impl TestRunner {
    pub fn new() -> Self {
        TestRunner
    }
}

oracle_property!(slug_text, 1);

proptest! {
    fn a_generated_test(input in 0u32..10) {}
}

pub fn a_hand_made_campaign() -> TestRunner {
    TestRunner::new()
}

fn main() {}
