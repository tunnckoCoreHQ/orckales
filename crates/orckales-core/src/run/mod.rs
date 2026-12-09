mod judge;
mod report;
mod units;

use std::fmt::Debug;
use std::path::PathBuf;

use serde_json::Value;

use crate::calibration::Calibrated;
use crate::evidence::{self, BASELINE_ENV, EVIDENCE_ENV, Outcome, Record};
use crate::oracle::Oracle;

use self::units::Unit;

/// A whole number above zero in this environment variable multiplies the run
/// budget of the random campaign, for a longer campaign with no code change.
const RUNS_MULTIPLIER_ENV: &str = "ORCKALES_RUNS_MULTIPLIER";

/// Where a property is declared. `oracle_property!` fills it in.
pub struct Site {
    pub package: &'static str,
    pub module: &'static str,
    pub test: &'static str,
    pub file: &'static str,
}

impl Site {
    /// The name libtest gives the test: the module path without the crate.
    fn test_name(&self) -> String {
        match self.module.split_once("::") {
            Some((_, module)) => format!("{module}::{}", self.test),
            None => self.test.to_string(),
        }
    }
}

/// Runs `property` and panics with every failure when a unit fails.
pub fn run<O: Oracle>(property: Calibrated<O>, site: Site) {
    let settings = Settings::from_env();
    let units = execute(&property, &site, &settings, &mut |record| {
        if settings.evidence {
            evidence::write(&record);
        }
    });

    for unit in &units {
        println!(
            "orckales: {} | {} | {} histories, work {}, reach {:?}",
            property.id, unit.name, unit.stats.histories, unit.stats.work, unit.stats.reach
        );
    }
    if units.iter().any(|unit| unit.failure.is_some()) {
        panic!("{}", report::render(&property, &site, &units));
    }
}

pub(crate) struct Settings {
    pub(crate) seed: Option<u64>,
    /// The text of `ORCKALES_RUNS_MULTIPLIER`, when it is set.
    pub(crate) runs_multiplier: Option<String>,
    pub(crate) evidence: bool,
    pub(crate) baseline: Option<PathBuf>,
}

impl Settings {
    fn from_env() -> Self {
        Self {
            seed: std::env::var("PROPTEST_RNG_SEED")
                .ok()
                .and_then(|seed| seed.parse().ok()),
            runs_multiplier: std::env::var_os(RUNS_MULTIPLIER_ENV)
                .map(|text| text.to_string_lossy().into_owned()),
            evidence: std::env::var_os(EVIDENCE_ENV).is_some(),
            baseline: std::env::var_os(BASELINE_ENV).map(PathBuf::from),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Kind {
    Law(String),
    Driver,
    Model,
    Reach,
    Calibration,
    Framework,
}

impl Kind {
    fn outcome(&self) -> Outcome {
        match self {
            Kind::Law(law) => Outcome::Violation { law: law.clone() },
            Kind::Driver => Outcome::Driver,
            Kind::Model => Outcome::Model,
            Kind::Reach => Outcome::Reach,
            Kind::Calibration => Outcome::Calibration,
            Kind::Framework => Outcome::Framework,
        }
    }

    fn label(&self) -> String {
        match self {
            Kind::Law(law) => format!("law \"{law}\""),
            other => other.outcome().name().to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Failure {
    pub(crate) kind: Kind,
    pub(crate) checkpoint: Option<String>,
    pub(crate) difference: String,
    pub(crate) values: Option<Box<(Value, Value)>>,
    pub(crate) history: Option<String>,
}

impl Failure {
    fn new(kind: Kind, difference: impl Into<String>) -> Self {
        Self {
            kind,
            checkpoint: None,
            difference: difference.into(),
            values: None,
            history: None,
        }
    }

    fn on(mut self, history: &impl Debug) -> Self {
        self.history = Some(format!("{history:?}"));
        self
    }
}

pub(crate) fn execute<O: Oracle>(
    property: &Calibrated<O>,
    site: &Site,
    settings: &Settings,
    sink: &mut dyn FnMut(Record),
) -> Vec<Unit> {
    sink(Record::Property(report::property_record(property, site)));

    units::run(property, site, settings, &mut |unit| {
        sink(Record::Unit(report::unit_record(property, site, unit)));
    })
}
