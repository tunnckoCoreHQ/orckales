//! The runs of cargo-mutants over the judged mutants, read as they go.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use orckales_core::evidence::{self, BASELINE_ENV, EVIDENCE_ENV, Record};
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

/// The mutants that one property answers for. One run of cargo-mutants
/// gives every mutant the same tests, so each property has a run of its
/// own, with its own test: a test of another oracle must not decide how a
/// mutant ends, and a test that does not end must not hide the verdict of
/// another owner.
struct Group<'a> {
    owner: &'a str,
    /// The names of its mutants.
    mutants: Vec<String>,
}

/// One mutant that cargo-mutants has a result for.
struct Finished {
    name: String,
    ending: Ending,
    log: String,
}

/// What the runs so far say about one mutant.
struct Pending {
    mutant: Mutant,
    /// How many runs of its owners have no result for it yet.
    waits_for: usize,
    ending: Ending,
    records: Vec<Record>,
}

/// The mutants that have a class so far, of all that the run judges: the
/// mutants of cargo-mutants and the authored mutants count in one total.
pub struct Progress {
    pub judged: Vec<Judged>,
    total: usize,
    started: Instant,
    last_line: Instant,
}

impl Progress {
    pub fn new(total: usize) -> Self {
        Self {
            judged: Vec::new(),
            total,
            started: Instant::now(),
            last_line: Instant::now(),
        }
    }

    /// Keeps the class of one mutant and says its `progress` line.
    pub fn push(&mut self, one: Judged) {
        self.last_line = Instant::now();
        say(
            "progress",
            format!(
                "{}/{} {} {} {}",
                self.judged.len() + 1,
                self.total,
                one.class.name(),
                one.mutant.id,
                one.mutant.change
            ),
        );

        self.judged.push(one);
    }

    /// Says a `busy` line when no line came for a while. `owner` is the
    /// property whose test runs.
    pub fn busy(&mut self, owner: &str) {
        if self.last_line.elapsed() < BUSY_EVERY {
            return;
        }

        self.last_line = Instant::now();
        say(
            "busy",
            format!(
                "{}/{} mutants after {}s, with the test of `{owner}`",
                self.judged.len(),
                self.total,
                self.started.elapsed().as_secs()
            ),
        );
    }
}

/// The seconds that the test of one owner may run under a mutant.
pub fn time_limit(run: &Run<'_>, baseline: &Baseline) -> u64 {
    run.args
        .timeout
        .unwrap_or((baseline.seconds * TIMEOUT_FACTOR).max(MINIMUM_TIMEOUT))
}

/// Runs every mutant of `mutants` against the test of each of its owners,
/// with the seed of the baseline, and says how each one ends.
pub fn run(
    run: &Run<'_>,
    baseline: &Baseline,
    mutants: Vec<Mutant>,
    progress: &mut Progress,
) -> Result<(), Stop> {
    if mutants.is_empty() {
        return Ok(());
    }

    let judges = |owner: &str| baseline.judging(owner).next().is_some();
    let owners: BTreeSet<&str> = mutants
        .iter()
        .flat_map(|mutant| &mutant.owners)
        .map(String::as_str)
        .filter(|owner| judges(owner))
        .collect();
    let groups: Vec<Group<'_>> = owners
        .into_iter()
        .map(|owner| Group {
            owner,
            mutants: mutants
                .iter()
                .filter(|mutant| mutant.owners.iter().any(|one| one == owner))
                .map(|mutant| mutant.name.clone())
                .collect(),
        })
        .collect();

    let mut pending: BTreeMap<String, Pending> = mutants
        .iter()
        .map(|mutant| {
            let waits_for = mutant.owners.iter().filter(|owner| judges(owner)).count();
            let pending = Pending {
                mutant: mutant.clone(),
                waits_for,
                ending: Ending::Tested,
                records: Vec::new(),
            };

            (mutant.name.clone(), pending)
        })
        .collect();

    for (index, group) in groups.iter().enumerate() {
        let directory = run.out.join("mutants").join((index + 1).to_string());
        std::fs::create_dir_all(&directory).map_err(|error| {
            Stop::failed(
                format!("cannot create {}", directory.display()),
                error.to_string(),
            )
        })?;

        run_group(run, baseline, group, &directory, &mut pending, progress)?;
    }

    let judged = &progress.judged;
    if judged.iter().all(|one| one.class == Class::Unviable) {
        require_copy_builds(run, &judged[0].mutant)?;
    }

    Ok(())
}

fn run_group(
    run: &Run<'_>,
    baseline: &Baseline,
    group: &Group<'_>,
    directory: &Path,
    pending: &mut BTreeMap<String, Pending>,
    progress: &mut Progress,
) -> Result<(), Stop> {
    let log = directory.join("cargo-mutants.log");
    let results = directory.join("mutants.out");
    let mut running = Running::start(command(run, baseline, group, directory), &log)?;

    let mut waiting = group.mutants.clone();
    loop {
        let status = running.poll(&run.signals)?;

        for finished in finished(&results, &waiting) {
            waiting.retain(|name| *name != finished.name);

            let one = pending.get_mut(&finished.name).expect("it waits");
            one.records.extend(evidence::read(&finished.log));
            one.ending = one.ending.with(finished.ending);
            one.waits_for -= 1;
            if one.waits_for > 0 {
                continue;
            }

            let one = pending.remove(&finished.name).expect("it waits");
            progress.push(classify(one.mutant, one.ending, &one.records, baseline));
        }
        progress.busy(group.owner);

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
                    "cargo-mutants ended with {status} and {} of {} mutants of `{}` without a result",
                    waiting.len(),
                    group.mutants.len(),
                    group.owner
                ),
                process::read(&log).unwrap_or_default(),
            ));
        }

        return Ok(());
    }
}

/// cargo-mutants builds each mutant in a copy of the package. When no
/// mutant builds, the copy itself may not build, and then nothing was
/// tested: a check of the copy with no mutant active tells the two apart.
fn require_copy_builds(run: &Run<'_>, mutant: &Mutant) -> Result<(), Stop> {
    let mut command = run.cargo_mutants();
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
        "no mutant was tested: the package does not build in the copy that cargo-mutants makes of it; `cargo orckales docs gaps` names the known causes",
        output,
    ))
}

fn command(run: &Run<'_>, baseline: &Baseline, group: &Group<'_>, directory: &Path) -> Command {
    let mut command = run.cargo_mutants();
    command
        .arg("--baseline=skip")
        .arg(format!("--timeout={}", time_limit(run, baseline)))
        .arg("--output")
        .arg(directory);
    if let Some(jobs) = run.args.jobs {
        command.arg(format!("--jobs={jobs}"));
    }
    for name in &group.mutants {
        command.arg("--re").arg(format!("^{}$", escape(name)));
    }

    // The arguments of `cargo test`, then those of the test binaries: only
    // the tests of the owners run, and every one of them runs to its end.
    command
        .args(["--", "--tests", "--no-fail-fast", "--", "--exact"])
        .args(baseline.test(group.owner));
    command
        .env(EVIDENCE_ENV, "1")
        .env(BASELINE_ENV, &baseline.records)
        .env("PROPTEST_RNG_SEED", run.args.seed.to_string());

    command
}

/// The mutants of `waiting` that cargo-mutants has a result for.
fn finished(results: &Path, waiting: &[String]) -> Vec<Finished> {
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
            if !waiting.contains(&scenario.name) {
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
