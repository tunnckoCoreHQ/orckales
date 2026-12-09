//! Oracle testing for Rust.
//!
//! An oracle states one law, predicts the result with an independent model,
//! runs real production through a driver, and lets only the check judge. A
//! [`Property`] holds the law record, the code the oracle answers for, the
//! histories to run, and at least one calibration: a planted wrong answer
//! that the check must reject.
//!
//! The runtime builds on `proptest`: histories are strategies, failures
//! shrink, and `PROPTEST_RNG_SEED` replays a random campaign. `cargo orckales
//! gaps` then runs `cargo-mutants` and reports the owned code that no law
//! rejects.
//!
//! Production code that only counts work or reports a state depends on this
//! crate with `default-features = false`, which builds [`work`] and
//! [`probe`] alone.

mod ambient;

pub use ambient::{probe, work};

/// The versions of the crates that strategies, state machines, and
/// observations are written with.
#[cfg(feature = "oracle")]
pub use {proptest, proptest_state_machine, serde, serde_json};

#[cfg(feature = "evidence")]
pub mod evidence;

#[cfg(feature = "oracle")]
mod calibration;
#[cfg(feature = "oracle")]
mod histories;
#[cfg(feature = "oracle")]
mod oracle;
#[cfg(feature = "oracle")]
mod property;
#[cfg(feature = "oracle")]
mod run;
#[cfg(feature = "oracle")]
mod sequence;
#[cfg(feature = "oracle")]
mod trace;
#[cfg(feature = "oracle")]
mod verdict;

#[cfg(feature = "oracle")]
pub use calibration::{Calibrated, HistoryRef};
#[cfg(feature = "oracle")]
pub use histories::Histories;
#[cfg(feature = "oracle")]
pub use oracle::Oracle;
#[cfg(feature = "oracle")]
pub use property::{Law, Property};
#[cfg(feature = "oracle")]
pub use run::{Site, run};
#[cfg(feature = "oracle")]
pub use sequence::{Sequence, sequences};
#[cfg(feature = "oracle")]
pub use trace::{Observation, Observer, REACH, Trace, caught, float};
#[cfg(feature = "oracle")]
pub use verdict::{Verdict, Violation, differs, violation};

/// Declares one oracle property as one test.
///
/// ```ignore
/// oracle_property!(slug_shape, Property {
///     id: "slug-shape",
///     law: Law { statement: "...", authority: "...", limits: "..." },
///     owns: &["src/lib.rs#slugify"],
///     oracle: SlugShape,
///     histories: Histories::generated(".{0,40}")
///         .fixed_seeds(&[1])
///         .fixed("two words", "Two words".to_string(), &[]),
///     work: None,
/// }
/// .calibrate_trace("another slug", "slug shape", HistoryRef::Fixed("two words"), |trace, _| {
///     trace.replace("slug", "another-slug")
/// }));
/// ```
#[cfg(feature = "oracle")]
#[macro_export]
macro_rules! oracle_property {
    ($name:ident, $property:expr $(,)?) => {
        #[test]
        fn $name() {
            $crate::run(
                $property,
                $crate::Site {
                    package: env!("CARGO_PKG_NAME"),
                    module: module_path!(),
                    test: stringify!($name),
                    file: file!(),
                },
            );
        }
    };
}

#[cfg(all(test, feature = "oracle"))]
mod tests;
