//! What the test files share: the properties that more than one file runs,
//! and the child process that runs a property the way `cargo test` and the
//! gap check do.

#![allow(
    dead_code,
    reason = "each test file is a crate of its own, and it uses a part of this module"
)]

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;

use orckales_core::evidence::{self, BASELINE_ENV, EVIDENCE_ENV, Outcome, Record, UnitRecord};
use orckales_core::{
    Calibrated, Histories, HistoryRef, Law, Observer, Oracle, Property, Site, Trace, Verdict,
    differs, violation, work,
};

pub const RUNS_MULTIPLIER_ENV: &str = "ORCKALES_RUNS_MULTIPLIER";

pub const SITE: Site = Site {
    package: "pkg",
    module: "pkg::oracles",
    test: "doubling",
    file: "src/oracles.rs",
};

pub struct Doubling {
    production: fn(u32) -> u32,
}

impl Oracle for Doubling {
    type History = u32;
    type Expected = u32;

    fn model(&self, history: &u32, _trace: &Trace) -> u32 {
        history + history
    }

    fn driver(&self, history: &u32, observe: &mut Observer) {
        work::add(u64::from(*history));
        if *history == 0 {
            observe.reach("zero");
        }

        observe.observe("result", (self.production)(*history));
    }

    fn check(&self, _history: &u32, trace: &Trace, expected: &u32) -> Verdict {
        match trace.first("result") {
            Some(result) => differs("result", "doubles", result, expected),
            None => violation("result", "doubles", "no result was observed"),
        }
    }
}

fn doubling_histories() -> Histories<u32> {
    Histories::generated(0u32..1000)
        .runs(50)
        .fixed_seeds(&[1, 2])
        .state("zero")
        .constructed("zero", &["zero"], |_| 0)
        .fixed("seven", 7, &[])
}

pub fn doubling_property(production: fn(u32) -> u32) -> Property<Doubling> {
    Property {
        id: "doubling",
        law: Law {
            statement: "production(x) is x + x",
            authority: "the test suite of orckales-core",
            limits: "inputs below 1000",
        },
        owns: &["src/lib.rs#double"],
        oracle: Doubling { production },
        histories: doubling_histories(),
        work: None,
    }
}

pub fn off_by_one(property: Property<Doubling>) -> Calibrated<Doubling> {
    property.calibrate_trace(
        "off by one",
        "doubles",
        HistoryRef::Fixed("seven"),
        |trace, _| trace.replace("result", 15),
    )
}

pub fn doubling(production: fn(u32) -> u32) -> Calibrated<Doubling> {
    off_by_one(doubling_property(production))
}

pub struct Lenient;

impl Oracle for Lenient {
    type History = u32;
    type Expected = ();

    fn model(&self, _history: &u32, _trace: &Trace) {}

    fn driver(&self, history: &u32, observe: &mut Observer) {
        observe.observe("input", history);
        assert!(*history < 100, "production panicked at {history}");
    }

    fn check(&self, _history: &u32, trace: &Trace, _expected: &()) -> Verdict {
        match trace.first("input").and_then(|input| input.as_u64()) {
            Some(u64::MAX) => violation("input", "bounded", "the input is at its limit"),
            _ => Verdict::Pass,
        }
    }
}

/// Declares the test `name`, which runs `property` at [`SITE`]. `cargo test`
/// ignores it, because most of these properties fail on purpose. A test of
/// the same file names it to [`records`] or to [`units`], which run it alone
/// in a child process.
macro_rules! hosted {
    ($name:ident, $property:expr $(,)?) => {
        #[test]
        #[ignore = "a test of this file runs this property in a child process"]
        fn $name() {
            orckales_core::run($property, $crate::support::SITE);
        }
    };
}
pub(crate) use hosted;

/// The records of the property that `hosted!` declares as the test `host` of
/// this test file. The child process has the settings of a baseline run of
/// the gap check: evidence on stderr, and the seed 11 for the random
/// campaign. `settings` holds more environment variables for it.
pub fn records(host: &str, settings: &[(&str, &OsStr)]) -> Vec<Record> {
    let test_binary = std::env::current_exe().expect("the test binary has a path");
    let output = Command::new(test_binary)
        .args(["--exact", host, "--ignored"])
        .env(EVIDENCE_ENV, "1")
        .env("PROPTEST_RNG_SEED", "11")
        .env_remove(RUNS_MULTIPLIER_ENV)
        .env_remove(BASELINE_ENV)
        .envs(settings.iter().copied())
        .output()
        .expect("the test binary starts");

    let records = evidence::read(&String::from_utf8_lossy(&output.stderr));
    assert!(
        !records.is_empty(),
        "the test \"{host}\" wrote no record:\n{}",
        String::from_utf8_lossy(&output.stdout)
    );

    records
}

pub fn units(host: &str, settings: &[(&str, &OsStr)]) -> Vec<UnitRecord> {
    records(host, settings)
        .into_iter()
        .filter_map(|record| match record {
            Record::Unit(unit) => Some(unit),
            Record::Property(_) => None,
        })
        .collect()
}

/// The units of a mutant run of the test `host`, with `baseline` as its
/// baseline file.
pub fn mutant_units(host: &str, baseline: &Path) -> Vec<UnitRecord> {
    units(host, &[(BASELINE_ENV, baseline.as_os_str())])
}

/// The baseline file that the gap check writes from a run of the test `host`.
pub fn baseline_file(directory: &tempfile::TempDir, host: &str) -> PathBuf {
    let path = directory.path().join("baseline.jsonl");
    std::fs::write(&path, evidence::baseline_text(&records(host, &[]))).unwrap();

    path
}

pub fn unit<'a>(units: &'a [UnitRecord], name: &str) -> &'a UnitRecord {
    units
        .iter()
        .find(|unit| unit.unit == name)
        .unwrap_or_else(|| panic!("no unit \"{name}\""))
}

pub fn failed(units: &[UnitRecord]) -> Vec<&UnitRecord> {
    units
        .iter()
        .filter(|unit| unit.outcome != Outcome::Pass)
        .collect()
}
