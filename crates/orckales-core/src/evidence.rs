//! The evidence protocol: what a property run tells the gap check. Each
//! record is one line of JSON on stderr after [`MARKER`].

use std::collections::BTreeMap;
use std::io::Write;

use serde::{Deserialize, Serialize};

/// The version of this protocol. The gap check refuses another version.
pub const PROTOCOL: u32 = 1;
/// What every evidence line starts with.
pub const MARKER: &str = "orckales-evidence: ";
/// A property run writes evidence when this environment variable is set.
pub const EVIDENCE_ENV: &str = "ORCKALES_EVIDENCE";
/// The path of the baseline's records as JSON lines. A run that has it is a
/// mutant run: the work bound applies, and a failure is not shrunk.
pub const BASELINE_ENV: &str = "ORCKALES_BASELINE";
/// The law under which a unit fails when it breaks its work bound.
pub const WORK_BOUND: &str = "work bound";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Record {
    Property(PropertyRecord),
    Unit(UnitRecord),
}

/// A property's law record and what it answers for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PropertyRecord {
    pub protocol: u32,
    pub id: String,
    pub package: String,
    /// The name libtest gives the property's test.
    pub test: String,
    pub file: String,
    pub statement: String,
    pub authority: String,
    pub limits: String,
    pub owns: Vec<String>,
    pub work: Option<f64>,
    pub states: Vec<String>,
    pub measured: Vec<String>,
}

/// How a unit's histories were chosen, which decides whether a failure in it
/// replays.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Route {
    #[serde(rename = "fixed seed")]
    FixedSeed,
    #[serde(rename = "fixed history")]
    FixedHistory,
    #[serde(rename = "case")]
    Case,
    #[serde(rename = "random seed")]
    RandomSeed,
    #[serde(rename = "calibration")]
    Calibration,
}

impl Route {
    pub fn name(self) -> &'static str {
        match self {
            Route::FixedSeed => "fixed seed",
            Route::FixedHistory => "fixed history",
            Route::Case => "case",
            Route::RandomSeed => "random seed",
            Route::Calibration => "calibration",
        }
    }
}

/// How a unit ended. Only `Violation` is a law's verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Pass,
    Violation,
    Driver,
    Model,
    Reach,
    Calibration,
    Framework,
}

/// One unit of a property: a campaign, a constructed or a fixed history, the
/// enumerated list, a calibration, or the determinism check.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitRecord {
    pub property: String,
    pub package: String,
    pub unit: String,
    pub route: Route,
    pub outcome: Outcome,
    /// The law that rejected, when the outcome is a violation.
    pub law: Option<String>,
    pub checkpoint: Option<String>,
    pub detail: Option<String>,
    /// The counterexample, as its `Debug` text.
    pub history: Option<String>,
    pub replay: Option<String>,
    pub histories: u64,
    pub work: u64,
    /// A hash of every trace of the unit, in order.
    pub trace: String,
    pub reach: BTreeMap<String, u64>,
}

/// The record on an evidence line, or `None` for any other line.
pub fn parse(line: &str) -> Option<Record> {
    serde_json::from_str(line.strip_prefix(MARKER)?).ok()
}

/// Every record in `text`, such as a test log.
pub fn read(text: &str) -> Vec<Record> {
    text.lines().filter_map(parse).collect()
}

/// The JSON of `record`, which is one line.
pub fn json(record: &Record) -> String {
    serde_json::to_string(record).expect("a record is data")
}

/// Writes `record` to stderr in one write, on a line of its own. libtest
/// does not capture it, so it reaches the log of a passing test too.
pub fn write(record: &Record) {
    let line = format!("\n{MARKER}{}\n", json(record));
    let _ = std::io::stderr().lock().write_all(line.as_bytes());
}
