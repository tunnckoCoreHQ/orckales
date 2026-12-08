use crate::calibration::Calibrated;
use crate::evidence::{self, Outcome, PROTOCOL, PropertyRecord, Route, UnitRecord};
use crate::oracle::Oracle;

use super::units::Unit;
use super::{Failure, Kind, Site};

const RECORD_TEXT_LIMIT: usize = 1200;

pub(crate) fn property_record<O: Oracle>(property: &Calibrated<O>, site: &Site) -> PropertyRecord {
    PropertyRecord {
        protocol: PROTOCOL,
        id: property.id.to_string(),
        package: site.package.to_string(),
        test: site.test_name(),
        file: site.file.to_string(),
        statement: property.law.statement.to_string(),
        authority: property.law.authority.to_string(),
        limits: property.law.limits.to_string(),
        owns: property
            .owns
            .iter()
            .map(|entry| entry.to_string())
            .collect(),
        work: property.work,
        states: property.histories.states.clone(),
        measured: property.histories.measured.clone(),
    }
}

pub(crate) fn unit_record<O: Oracle>(
    property: &Calibrated<O>,
    site: &Site,
    unit: &Unit,
) -> UnitRecord {
    let failure = unit.failure.as_ref();

    UnitRecord {
        property: property.id.to_string(),
        package: site.package.to_string(),
        unit: unit.name.clone(),
        route: unit.route,
        outcome: failure.map_or(Outcome::Pass, |failure| failure.kind.outcome()),
        law: failure.and_then(|failure| match &failure.kind {
            Kind::Law(law) => Some(law.clone()),
            _ => None,
        }),
        checkpoint: failure.and_then(|failure| failure.checkpoint.clone()),
        detail: failure.map(|failure| shorten(&detail(failure))),
        history: failure
            .and_then(|failure| failure.history.as_deref())
            .map(shorten),
        replay: failure.map(|_| replay(site, unit)),
        histories: unit.stats.histories,
        work: unit.stats.work,
        trace: format!("{:016x}", unit.stats.hash),
        reach: unit.stats.reach.clone(),
    }
}

fn detail(failure: &Failure) -> String {
    match failure.values.as_deref() {
        Some((actual, expected)) => {
            format!("{}: observed {actual}, owed {expected}", failure.difference)
        }
        None => failure.difference.clone(),
    }
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= RECORD_TEXT_LIMIT {
        return text.to_string();
    }

    let kept: String = text.chars().take(RECORD_TEXT_LIMIT).collect();
    format!("{kept}…")
}

fn replay(site: &Site, unit: &Unit) -> String {
    let test = evidence::replay_command(site.package, &site.test_name());

    match (unit.route, unit.seed) {
        (Route::RandomSeed, Some(seed)) => format!("PROPTEST_RNG_SEED={seed} {test}"),
        _ => test,
    }
}

pub(crate) fn render<O: Oracle>(property: &Calibrated<O>, site: &Site, units: &[Unit]) -> String {
    let failed: Vec<&Unit> = units.iter().filter(|unit| unit.failure.is_some()).collect();
    let mut lines = vec![
        format!(
            "oracle property \"{}\" failed in {} of {} units",
            property.id,
            failed.len(),
            units.len()
        ),
        format!("statement: {}", property.law.statement),
        format!("authority: {}", property.law.authority),
        format!("limits: {}", property.law.limits),
    ];

    for unit in failed {
        let Some(failure) = &unit.failure else {
            continue;
        };

        lines.push(String::new());
        lines.push(format!("failing: {} ({})", unit.name, unit.route.name()));
        lines.push(format!("failure: {}", failure.kind.label()));
        if let Some(checkpoint) = &failure.checkpoint {
            lines.push(format!("checkpoint: {checkpoint}"));
        }
        lines.push(format!("difference: {}", failure.difference));
        if let Some((actual, expected)) = failure.values.as_deref() {
            lines.push(format!("observed: {actual}"));
            lines.push(format!("owed: {expected}"));
        }
        if let Some(history) = &failure.history {
            lines.push(format!("counterexample: {history}"));
        }
        lines.push(format!("replay: {}", replay(site, unit)));
    }

    lines.join("\n")
}
