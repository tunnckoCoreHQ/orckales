//! The baseline: the oracle tests of the package with no mutant active.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;

use orckales_core::evidence::{
    self, BASELINE_ENV, EVIDENCE_ENV, Outcome, PROTOCOL, PropertyRecord, Record, Route, UnitRecord,
};

use super::Run;
use super::process;
use super::protocol::{Stop, say, under};
use super::workspace::Workspace;

pub struct Baseline {
    pub properties: Vec<PropertyRecord>,
    pub units: Vec<UnitRecord>,
    /// How long the tests ran, in seconds.
    pub seconds: u64,
    pub files: usize,
    pub failed_files: usize,
    /// The file of the records as JSON lines, which a mutant run reads.
    pub records: PathBuf,
}

impl Baseline {
    /// A result that waits for a failing oracle file is provisional.
    pub fn provisional(&self) -> bool {
        self.failed_files > 0
    }

    /// The units of `property` that judge a mutant: they pass with no mutant
    /// active, and they are not calibrations.
    pub fn judging<'a>(&'a self, property: &'a str) -> impl Iterator<Item = &'a UnitRecord> {
        self.units.iter().filter(move |unit| {
            unit.property == property
                && unit.outcome == Outcome::Pass
                && unit.route != Route::Calibration
        })
    }

    /// The tests that hold the properties `owners`.
    pub fn tests<'a>(&'a self, owners: &[String]) -> BTreeSet<&'a str> {
        self.properties
            .iter()
            .filter(|property| owners.contains(&property.id))
            .map(|property| property.test.as_str())
            .collect()
    }

    fn units_of<'a>(&'a self, property: &'a str) -> impl Iterator<Item = &'a UnitRecord> {
        self.units
            .iter()
            .filter(move |unit| unit.property == property)
    }

    fn passes(&self, property: &str) -> bool {
        self.units_of(property).next().is_some()
            && self
                .units_of(property)
                .all(|unit| unit.outcome == Outcome::Pass)
    }
}

pub fn run(run: &Run<'_>) -> Result<Baseline, Stop> {
    let log = run.out.join("baseline.log");
    build(run, &log)?;

    let started = Instant::now();
    let output = test(run, &log)?;
    let seconds = started.elapsed().as_secs();

    let (properties, units) = records(run, &output)?;
    let records = run.out.join("baseline.jsonl");
    save(&records, &properties, &units)?;

    let mut baseline = Baseline {
        properties,
        units,
        seconds,
        files: 0,
        failed_files: 0,
        records,
    };
    report(&run.workspace, &mut baseline);

    Ok(baseline)
}

fn build(run: &Run<'_>, log: &Path) -> Result<(), Stop> {
    let package = &run.workspace.package;
    let mut command = run.workspace.cargo();
    command
        .args(["test", "-p", package, "--tests", "--no-run"])
        .args(run.args.features());

    let (status, _) = process::run(command, log, &run.signals)?;
    if status.success() {
        return Ok(());
    }

    Err(Stop::refused(
        format!("the tests of package {package} do not build"),
        format!(
            "correct the errors that `cargo test -p {package} --tests --no-run` prints; they are in {}",
            log.display()
        ),
    ))
}

fn test(run: &Run<'_>, log: &Path) -> Result<String, Stop> {
    let mut command = run.workspace.cargo();
    command
        .args(["test", "-p", &run.workspace.package, "--tests"])
        .args(run.args.features())
        .arg("--no-fail-fast")
        .env(EVIDENCE_ENV, "1")
        .env("PROPTEST_RNG_SEED", run.args.seed.to_string())
        .env_remove(BASELINE_ENV);

    // A failing test is a baseline result, not a broken run.
    let (_, output) = process::run(command, log, &run.signals)?;

    Ok(output)
}

/// The properties to use and their units.
fn records(run: &Run<'_>, output: &str) -> Result<(Vec<PropertyRecord>, Vec<UnitRecord>), Stop> {
    let package = &run.workspace.package;
    let chosen = &run.args.properties;
    let mut properties = Vec::new();
    let mut units = Vec::new();
    for record in evidence::read(output) {
        match record {
            Record::Property(property) if property.package == *package => properties.push(property),
            Record::Unit(unit) if unit.package == *package => units.push(unit),
            _ => {}
        }
    }

    if properties.is_empty() {
        return Err(Stop::refused(
            format!("package {package} has no oracle property"),
            "declare one with `oracle_property!`; `cargo orckales skill setup` shows how",
        ));
    }
    if let Some(property) = properties
        .iter()
        .find(|property| property.protocol != PROTOCOL)
    {
        return Err(Stop::refused(
            format!(
                "the orckales-core of package {package} writes evidence protocol {}, and this cargo-orckales reads protocol {PROTOCOL}",
                property.protocol
            ),
            "install the cargo-orckales of the same release as orckales-core",
        ));
    }

    let mut ids = BTreeSet::new();
    if let Some(twice) = properties
        .iter()
        .find(|property| !ids.insert(property.id.as_str()))
    {
        return Err(Stop::refused(
            format!("two properties have the id \"{}\"", twice.id),
            "give each property its own id",
        ));
    }
    if let Some(unknown) = chosen.iter().find(|id| !ids.contains(id.as_str())) {
        return Err(Stop::refused(
            format!("--property names \"{unknown}\", which is not a property of package {package}"),
            format!(
                "name one of: {}",
                ids.into_iter().collect::<Vec<_>>().join(", ")
            ),
        ));
    }

    if !chosen.is_empty() {
        properties.retain(|property| chosen.contains(&property.id));
        units.retain(|unit| chosen.contains(&unit.property));
    }

    Ok((properties, units))
}

fn save(path: &Path, properties: &[PropertyRecord], units: &[UnitRecord]) -> Result<(), Stop> {
    let lines: Vec<String> = properties
        .iter()
        .cloned()
        .map(Record::Property)
        .chain(units.iter().cloned().map(Record::Unit))
        .map(|record| evidence::json(&record))
        .collect();

    std::fs::write(path, lines.join("\n")).map_err(|error| {
        Stop::failed(
            format!("cannot write {}", path.display()),
            error.to_string(),
        )
    })
}

/// One line for each oracle file, the failures under it, then the line that
/// decides whether the result is provisional.
fn report(workspace: &Workspace, baseline: &mut Baseline) {
    let files: BTreeSet<&str> = baseline
        .properties
        .iter()
        .map(|property| property.file.as_str())
        .collect();
    let mut failed_files = 0;

    for file in &files {
        let shown = workspace.in_package(file).unwrap_or(file);
        let properties: Vec<&PropertyRecord> = baseline
            .properties
            .iter()
            .filter(|property| property.file == *file)
            .collect();
        let failing: Vec<&PropertyRecord> = properties
            .iter()
            .copied()
            .filter(|property| !baseline.passes(&property.id))
            .collect();

        if failing.is_empty() {
            let units: usize = properties
                .iter()
                .map(|property| baseline.units_of(&property.id).count())
                .sum();
            say(
                "baseline",
                format!(
                    "pass {shown}: {} properties, {units} units",
                    properties.len()
                ),
            );
            continue;
        }

        failed_files += 1;
        say(
            "baseline",
            format!(
                "fail {shown}: {} of {} properties fail",
                failing.len(),
                properties.len()
            ),
        );
        for property in failing {
            report_failures(baseline, property);
        }
    }

    baseline.files = files.len();
    baseline.failed_files = failed_files;
    match failed_files {
        0 => say("baseline", format!("all {} oracle files pass", files.len())),
        failed => say(
            "baseline",
            format!(
                "{failed} of {} oracle files failed (provisional)",
                files.len()
            ),
        ),
    }
}

fn report_failures(baseline: &Baseline, property: &PropertyRecord) {
    let failing: Vec<&UnitRecord> = baseline
        .units_of(&property.id)
        .filter(|unit| unit.outcome != Outcome::Pass)
        .collect();
    if failing.is_empty() {
        under(format!(
            "failing: {} | no unit ran; its test ended early",
            property.id
        ));
        under(format!(
            "replay: cargo test -p {} -- --exact {}",
            property.package, property.test
        ));
    }

    for unit in failing {
        under(format!("failing: {} | {}", property.id, unit.unit));
        match &unit.law {
            Some(law) => under(format!("law: {law}")),
            None => under(format!("failure: {}", outcome_name(unit.outcome))),
        }
        if let Some(detail) = &unit.detail {
            under(format!("difference: {detail}"));
        }
        if let Some(history) = &unit.history {
            under(format!("counterexample: {history}"));
        }
        if let Some(replay) = &unit.replay {
            under(format!("replay: {replay}"));
        }
    }
}

pub fn outcome_name(outcome: Outcome) -> &'static str {
    match outcome {
        Outcome::Pass => "pass",
        Outcome::Violation => "a law violation",
        Outcome::Driver => "a driver crash",
        Outcome::Model => "a model crash",
        Outcome::Reach => "a reach failure",
        Outcome::Calibration => "a calibration failure",
        Outcome::Framework => "a framework error",
    }
}
