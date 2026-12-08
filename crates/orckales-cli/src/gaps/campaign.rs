//! One run of cargo-mutants over the judged mutants, read as it goes.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{Duration, Instant};

use orckales_core::evidence::{self, BASELINE_ENV, EVIDENCE_ENV};
use serde::Deserialize;

use super::Args;
use super::baseline::Baseline;
use super::classify::{Class, Ending, Judged, classify};
use super::process::{self, Running, Signals};
use super::protocol::{Stop, say};
use super::subjects::Mutant;
use super::workspace::Workspace;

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

/// Runs every mutant of `mutants` against the tests of its owners, with the
/// seed of the baseline, and says how each one ends.
pub fn run(
    workspace: &Workspace,
    baseline: &Baseline,
    mutants: Vec<Mutant>,
    args: &Args,
    out: &Path,
    signals: &Signals,
) -> Result<Vec<Judged>, Stop> {
    if mutants.is_empty() {
        return Ok(Vec::new());
    }

    let log = out.join("cargo-mutants.log");
    let results = out.join("mutants.out");
    let mut running = Running::start(command(workspace, baseline, &mutants, args, out), &log)?;

    let total = mutants.len();
    let mut waiting = mutants;
    let mut judged = Vec::new();
    let started = Instant::now();
    let mut last_progress = Instant::now();
    loop {
        let status = running.poll(signals)?;

        for entry in finished(&results, &waiting) {
            let position = waiting
                .iter()
                .position(|mutant| mutant.name == entry.0)
                .expect("it waits");
            let mutant = waiting.remove(position);
            let one = classify(mutant, entry.1, &evidence::read(&entry.2), baseline);

            say(
                "progress",
                format!(
                    "{}/{total} {} {} {}",
                    total - waiting.len(),
                    one.class.name(),
                    one.mutant.id,
                    one.mutant.change
                ),
            );
            judged.push(one);
            last_progress = Instant::now();
        }
        if last_progress.elapsed() >= BUSY_EVERY {
            say(
                "busy",
                format!(
                    "{}/{total} mutants after {}s",
                    total - waiting.len(),
                    started.elapsed().as_secs()
                ),
            );
            last_progress = Instant::now();
        }

        let Some(status) = status else {
            continue;
        };
        if !waiting.is_empty()
            || !status
                .code()
                .is_some_and(|code| RESULT_CODES.contains(&code))
        {
            let output = std::fs::read_to_string(&log).unwrap_or_default();
            return Err(Stop::failed(
                format!(
                    "cargo-mutants ended with {status} and {} of {total} mutants without a result",
                    waiting.len()
                ),
                output,
            ));
        }

        if judged.iter().all(|one| one.class == Class::Unviable) {
            require_copy_builds(workspace, &judged[0].mutant, out, signals)?;
        }

        return Ok(judged);
    }
}

/// cargo-mutants builds each mutant in a copy of the package. When no
/// mutant builds, the copy itself may not build, and then nothing was
/// tested: a check of the copy with no mutant active tells the two apart.
fn require_copy_builds(
    workspace: &Workspace,
    mutant: &Mutant,
    out: &Path,
    signals: &Signals,
) -> Result<(), Stop> {
    let mut command = workspace.cargo();
    command
        .args([
            "mutants",
            "-p",
            &workspace.package,
            "--check",
            "--colors=never",
        ])
        .arg("--output")
        .arg(out.join("copy-check"))
        .arg("--re")
        .arg(format!("^{}$", escape(&mutant.name)));

    let (status, output) = process::run(command, &out.join("copy-check.log"), signals)?;
    if status.code() != Some(BASELINE_FAILED) {
        return Ok(());
    }

    Err(Stop::failed(
        "no mutant was tested: the package does not build in the copy that cargo-mutants makes of it; `cargo orckales skill gaps` names the known causes",
        output,
    ))
}

fn command(
    workspace: &Workspace,
    baseline: &Baseline,
    mutants: &[Mutant],
    args: &Args,
    out: &Path,
) -> std::process::Command {
    let timeout = args
        .timeout
        .unwrap_or((baseline.seconds * TIMEOUT_FACTOR).max(MINIMUM_TIMEOUT));
    let tests: BTreeSet<&str> = baseline
        .properties
        .iter()
        .filter(|property| {
            mutants
                .iter()
                .any(|mutant| mutant.owners.contains(&property.id))
        })
        .map(|property| property.test.as_str())
        .collect();

    let mut command = workspace.cargo();
    command
        .args([
            "mutants",
            "-p",
            &workspace.package,
            "--baseline=skip",
            "--colors=never",
        ])
        .arg(format!("--timeout={timeout}"))
        .arg("--output")
        .arg(out);
    if let Some(jobs) = args.jobs {
        command.arg(format!("--jobs={jobs}"));
    }
    for mutant in mutants {
        command
            .arg("--re")
            .arg(format!("^{}$", escape(&mutant.name)));
    }

    // The arguments of `cargo test`, then those of the test binaries: only
    // the tests of the owners run, and every one of them runs to its end.
    command
        .args(["--", "--tests", "--no-fail-fast", "--", "--exact"])
        .args(tests);
    command
        .env(EVIDENCE_ENV, "1")
        .env(BASELINE_ENV, &baseline.records)
        .env("PROPTEST_RNG_SEED", args.seed.to_string());

    command
}

/// The mutants of `waiting` that cargo-mutants has a result for: their name,
/// how the run ended, and the log of the run.
fn finished(results: &Path, waiting: &[Mutant]) -> Vec<(String, Ending, String)> {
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

            Some((scenario.name, ending, log))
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
