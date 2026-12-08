//! The runs of cargo-mutants over the judged mutants, read as they go.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use orckales_core::evidence::{self, BASELINE_ENV, EVIDENCE_ENV};
use serde::Deserialize;

use super::Run;
use super::baseline::Baseline;
use super::classify::{Class, Ending, Judged, classify};
use super::process::{self, Running};
use super::protocol::{Stop, say};
use super::subjects::Mutant;

const MINIMUM_TIMEOUT: u64 = 20;
const TIMEOUT_FACTOR: u64 = 5;
const BUSY_EVERY: Duration = Duration::from_secs(30);
/// cargo-mutants exits with 2 when a mutant was missed and with 3 when one
/// timed out. Both are results.
const RESULT_CODES: [i32; 3] = [0, 2, 3];
/// cargo-mutants exits with 4 when the package fails with no mutant active.
const BASELINE_FAILED: i32 = 4;

#[derive(Deserialize)]
struct Outcomes {
    outcomes: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    scenario: Scenario,
    summary: String,
    log_path: String,
}

#[derive(Deserialize)]
enum Scenario {
    Baseline,
    Mutant(ScenarioMutant),
}

#[derive(Deserialize)]
struct ScenarioMutant {
    name: String,
}

/// The mutants that one set of properties answers for. One run of
/// cargo-mutants gives every mutant the same tests, so each set of owners
/// has a run of its own: a test of another oracle must not decide how a
/// mutant ends.
struct Group {
    owners: Vec<String>,
    mutants: Vec<Mutant>,
}

/// One mutant that cargo-mutants has a result for.
struct Finished {
    name: String,
    ending: Ending,
    log: String,
}

struct Progress {
    judged: usize,
    total: usize,
    started: Instant,
    last_line: Instant,
}

/// Runs every mutant of `mutants` against the tests of its owners, with the
/// seed of the baseline, and says how each one ends.
pub fn run(run: &Run<'_>, baseline: &Baseline, mutants: Vec<Mutant>) -> Result<Vec<Judged>, Stop> {
    if mutants.is_empty() {
        return Ok(Vec::new());
    }

    let mut progress = Progress {
        judged: 0,
        total: mutants.len(),
        started: Instant::now(),
        last_line: Instant::now(),
    };
    let mut judged = Vec::new();
    for (index, group) in groups(mutants).into_iter().enumerate() {
        let directory = run.out.join("mutants").join((index + 1).to_string());
        std::fs::create_dir_all(&directory).map_err(|error| {
            Stop::failed(
                format!("cannot create {}", directory.display()),
                error.to_string(),
            )
        })?;

        judged.extend(run_group(run, baseline, group, &directory, &mut progress)?);
    }

    if judged.iter().all(|one| one.class == Class::Unviable) {
        require_copy_builds(run, &judged[0].mutant)?;
    }

    Ok(judged)
}

fn groups(mutants: Vec<Mutant>) -> Vec<Group> {
    let mut by_owners: BTreeMap<Vec<String>, Vec<Mutant>> = BTreeMap::new();
    for mutant in mutants {
        by_owners
            .entry(mutant.owners.clone())
            .or_default()
            .push(mutant);
    }

    by_owners
        .into_iter()
        .map(|(owners, mutants)| Group { owners, mutants })
        .collect()
}

fn run_group(
    run: &Run<'_>,
    baseline: &Baseline,
    group: Group,
    directory: &Path,
    progress: &mut Progress,
) -> Result<Vec<Judged>, Stop> {
    let log = directory.join("cargo-mutants.log");
    let results = directory.join("mutants.out");
    let mut running = Running::start(command(run, baseline, &group, directory), &log)?;

    let in_group = group.mutants.len();
    let mut waiting = group.mutants;
    let mut judged = Vec::new();
    loop {
        let status = running.poll(&run.signals)?;

        for finished in finished(&results, &waiting) {
            let position = waiting
                .iter()
                .position(|mutant| mutant.name == finished.name)
                .expect("it waits");
            let mutant = waiting.remove(position);
            let one = classify(
                mutant,
                finished.ending,
                &evidence::read(&finished.log),
                baseline,
            );

            progress.judged += 1;
            progress.last_line = Instant::now();
            say(
                "progress",
                format!(
                    "{}/{} {} {} {}",
                    progress.judged,
                    progress.total,
                    one.class.name(),
                    one.mutant.id,
                    one.mutant.change
                ),
            );
            judged.push(one);
        }
        if progress.last_line.elapsed() >= BUSY_EVERY {
            progress.last_line = Instant::now();
            say(
                "busy",
                format!(
                    "{}/{} mutants after {}s",
                    progress.judged,
                    progress.total,
                    progress.started.elapsed().as_secs()
                ),
            );
        }

        let Some(status) = status else {
            continue;
        };
        if !waiting.is_empty()
            || !status
                .code()
                .is_some_and(|code| RESULT_CODES.contains(&code))
        {
            return Err(Stop::failed(
                format!(
                    "cargo-mutants ended with {status} and {} of {in_group} mutants without a result",
                    waiting.len()
                ),
                process::read(&log).unwrap_or_default(),
            ));
        }

        return Ok(judged);
    }
}

/// cargo-mutants builds each mutant in a copy of the package. When no
/// mutant builds, the copy itself may not build, and then nothing was
/// tested: a check of the copy with no mutant active tells the two apart.
fn require_copy_builds(run: &Run<'_>, mutant: &Mutant) -> Result<(), Stop> {
    let mut command = cargo_mutants(run);
    command
        .arg("--check")
        .arg("--output")
        .arg(run.out.join("copy-check"))
        .arg("--re")
        .arg(format!("^{}$", escape(&mutant.name)));

    let (status, output) = process::run(command, &run.out.join("copy-check.log"), &run.signals)?;
    if status.code() != Some(BASELINE_FAILED) {
        return Ok(());
    }

    Err(Stop::failed(
        "no mutant was tested: the package does not build in the copy that cargo-mutants makes of it; `cargo orckales skill gaps` names the known causes",
        output,
    ))
}

/// `cargo mutants` on the package, with the build of the run.
fn cargo_mutants(run: &Run<'_>) -> Command {
    let mut command = run.workspace.cargo();
    command
        .args(["mutants", "-p", &run.workspace.package, "--colors=never"])
        .args(run.args.features());

    // One build directory for every run of cargo-mutants, so that the
    // dependencies compile once. With more than one job each job keeps a
    // directory of its own, as cargo-mutants does by default: two jobs in
    // one directory would overwrite the binaries of each other.
    if run.args.jobs.unwrap_or(1) <= 1 {
        command.env("CARGO_TARGET_DIR", run.build());
    }

    command
}

fn command(run: &Run<'_>, baseline: &Baseline, group: &Group, directory: &Path) -> Command {
    let timeout = run
        .args
        .timeout
        .unwrap_or((baseline.seconds * TIMEOUT_FACTOR).max(MINIMUM_TIMEOUT));

    let mut command = cargo_mutants(run);
    command
        .arg("--baseline=skip")
        .arg(format!("--timeout={timeout}"))
        .arg("--output")
        .arg(directory);
    if let Some(jobs) = run.args.jobs {
        command.arg(format!("--jobs={jobs}"));
    }
    for mutant in &group.mutants {
        command
            .arg("--re")
            .arg(format!("^{}$", escape(&mutant.name)));
    }

    // The arguments of `cargo test`, then those of the test binaries: only
    // the tests of the owners run, and every one of them runs to its end.
    command
        .args(["--", "--tests", "--no-fail-fast", "--", "--exact"])
        .args(baseline.tests(&group.owners));
    command
        .env(EVIDENCE_ENV, "1")
        .env(BASELINE_ENV, &baseline.records)
        .env("PROPTEST_RNG_SEED", run.args.seed.to_string());

    command
}

/// The mutants of `waiting` that cargo-mutants has a result for.
fn finished(results: &Path, waiting: &[Mutant]) -> Vec<Finished> {
    let Ok(text) = std::fs::read_to_string(results.join("outcomes.json")) else {
        return Vec::new();
    };
    // cargo-mutants rewrites the file after each mutant. A read in the middle
    // of a write is not JSON, and the next read is.
    let Ok(outcomes) = serde_json::from_str::<Outcomes>(&text) else {
        return Vec::new();
    };

    outcomes
        .outcomes
        .into_iter()
        .filter_map(|entry| {
            let Scenario::Mutant(scenario) = entry.scenario else {
                return None;
            };
            if !waiting.iter().any(|mutant| mutant.name == scenario.name) {
                return None;
            }

            let ending = match entry.summary.as_str() {
                "Timeout" => Ending::Timeout,
                "Unviable" => Ending::Unviable,
                _ => Ending::Tested,
            };
            let log = std::fs::read_to_string(results.join(&entry.log_path)).ok()?;

            Some(Finished {
                name: scenario.name,
                ending,
                log,
            })
        })
        .collect()
}

/// `text` as a regular expression that matches only `text`.
fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if r"\.+*?()|[]{}^$#&-~".contains(character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }

    escaped
}

#[cfg(test)]
mod tests {
    use super::escape;

    #[test]
    fn a_mutant_name_becomes_a_pattern_that_matches_only_itself() {
        assert_eq!(
            escape("src/memo.rs:23:9: replace Memo<K, V>::get -> V with Default::default()"),
            r"src/memo\.rs:23:9: replace Memo<K, V>::get \-> V with Default::default\(\)"
        );
        assert_eq!(
            escape("replace || with && in is_slug"),
            r"replace \|\| with \&\& in is_slug"
        );
        assert_eq!(
            escape("replace += with *= in width"),
            r"replace \+= with \*= in width"
        );
    }
}
