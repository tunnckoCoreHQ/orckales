use std::time::{Duration, Instant};

macro_rules! oracle_property {
    ($name:ident, $property:expr) => {
        pub fn $name() -> u32 {
            $property
        }
    };
}

pub trait Oracle {
    fn model(&self) -> Duration;
    fn driver(&self) -> Duration;
    fn check(&self) -> bool;
}

pub struct Timed;

impl Oracle for Timed {
    fn model(&self) -> Duration {
        Instant::now().elapsed()
    }

    // The driver runs production, which may read a clock.
    fn driver(&self) -> Duration {
        Instant::now().elapsed()
    }

    fn check(&self) -> bool {
        std::thread::sleep(Duration::ZERO);

        std::env::var("STRICT").is_ok()
    }
}

oracle_property!(timed, 1);

fn main() {}
