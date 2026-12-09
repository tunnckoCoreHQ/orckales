use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use orckales_core::evidence::{self, BASELINE_ENV, EVIDENCE_ENV, Record};

use super::Run;
use super::baseline::Baseline;
use super::cargo_mutants::{self, Ending, Finished, TestRun};
use super::classify::{Class, Judged, classify};
use super::out::OwnerRunFiles;
use super::process::{self, Running};
use super::protocol::{Line, Output, Stop};
use super::subjects::Subject;

const MINIMUM_TIMEOUT: u64 = 20;
const TIMEOUT_FACTOR: u64 = 5;
const BUSY_EVERY: Duration = Duration::from_secs(30);

struct OwnerRun {
    owner: String,
    mutants: Vec<String>,
}

struct Tally {
    waiting: BTreeMap<String, Waiting>,
}

struct Waiting {
    owners_without_a_result: BTreeSet<String>,
    so_far: Settled,
}

struct Settled {
    mutant: Subject,
    ending: Ending,
    records: Vec<Record>,
}

/// The mutants that have a class so far, of all that the run judges: the
/// mutants of cargo-mutants and the authored mutants count in one total.
pub struct Progress<'a> {
    pub judged: Vec<Judged>,
    total: usize,
    started: Instant,
    last_line: Instant,
    output: &'a dyn Output,
}

impl<'a> Progress<'a> {
    pub fn new(total: usize, output: &'a dyn Output) -> Self {
        Self {
            judged: Vec::new(),
            total,
            started: Instant::now(),
            last_line: Instant::now(),
            output,
        }
    }

    /// Keeps the class of one mutant and says its `progress` line.
    pub fn push(&mut self, one: Judged) {
        self.last_line = Instant::now();
        self.output.say(Line::Progress {
            done: self.judged.len() + 1,
            total: self.total,
            judged: &one,
        });

        self.judged.push(one);
    }

    /// Says a `busy` line when no line came for a while. `owner` is the
    /// property whose test runs.
    pub fn busy(&mut self, owner: &str) {
        if self.last_line.elapsed() < BUSY_EVERY {
            return;
        }

        self.last_line = Instant::now();
        self.output.say(Line::Busy {
            done: self.judged.len(),
            total: self.total,
            seconds: self.started.elapsed().as_secs(),
            owner,
        });
    }
}

/// The seconds that the test of one owner may run under a mutant.
pub fn time_limit(run: &Run<'_>, baseline: &Baseline) -> u64 {
    run.args
        .timeout
        .unwrap_or((baseline.seconds * TIMEOUT_FACTOR).max(MINIMUM_TIMEOUT))
}

pub fn run(
    run: &Run<'_>,
    baseline: &Baseline,
    mutants: Vec<Subject>,
    progress: &mut Progress<'_>,
) -> Result<(), Stop> {
    if mutants.is_empty() {
        return Ok(());
    }

    let judges = |owner: &str| baseline.judges(owner);
    let owner_runs = owner_runs(&mutants, judges);
    let mut tally = Tally::new(mutants, judges);

    for (index, owner_run) in owner_runs.iter().enumerate() {
        let files = run.out.owner_run(index + 1);
        std::fs::create_dir_all(&files.directory).map_err(|error| {
            Stop::failed(
                format!("cannot create {}", files.directory.display()),
                error.to_string(),
            )
        })?;

        run_owner(run, baseline, owner_run, &files, &mut tally, progress)?;
    }

    let judged = &progress.judged;
    if judged.iter().all(|one| one.class == Class::Unviable) {
        require_copy_builds(run, &judged[0].subject)?;
    }

    Ok(())
}

fn owner_runs(mutants: &[Subject], judges: impl Fn(&str) -> bool) -> Vec<OwnerRun> {
    let owners: BTreeSet<&str> = mutants
        .iter()
        .flat_map(|mutant| mutant.judging_owners(&judges))
        .collect();

    owners
        .into_iter()
        .map(|owner| OwnerRun {
            owner: owner.to_string(),
            mutants: mutants
                .iter()
                .filter(|mutant| mutant.owners.iter().any(|one| one == owner))
                .map(|mutant| mutant.name.clone())
                .collect(),
        })
        .collect()
}

impl Tally {
    fn new(mutants: Vec<Subject>, judges: impl Fn(&str) -> bool) -> Self {
        let waiting = mutants
            .into_iter()
            .map(|mutant| {
                let owners_without_a_result =
                    mutant.judging_owners(&judges).map(str::to_string).collect();
                let waiting = Waiting {
                    owners_without_a_result,
                    so_far: Settled {
                        mutant,
                        ending: Ending::Tested,
                        records: Vec::new(),
                    },
                };

                (waiting.so_far.mutant.name.clone(), waiting)
            })
            .collect();

        Self { waiting }
    }

    fn add(&mut self, owner: &str, finished: Finished) -> Option<Settled> {
        let Entry::Occupied(mut entry) = self.waiting.entry(finished.name) else {
            return None;
        };

        let one = entry.get_mut();
        if !one.owners_without_a_result.remove(owner) {
            return None;
        }
        one.so_far.records.extend(evidence::read(&finished.log));
        one.so_far.ending = of_every_owner(one.so_far.ending, finished.ending);
        if !one.owners_without_a_result.is_empty() {
            return None;
        }

        Some(entry.remove().so_far)
    }
}

pub fn of_every_owner(so_far: Ending, next: Ending) -> Ending {
    match (so_far, next) {
        (Ending::Unviable, _) | (_, Ending::Unviable) => Ending::Unviable,
        (Ending::Timeout, _) | (_, Ending::Timeout) => Ending::Timeout,
        (Ending::Tested, Ending::Tested) => Ending::Tested,
    }
}

fn run_owner(
    run: &Run<'_>,
    baseline: &Baseline,
    owner_run: &OwnerRun,
    files: &OwnerRunFiles,
    tally: &mut Tally,
    progress: &mut Progress<'_>,
) -> Result<(), Stop> {
    let mut running = Running::start(
        command(run, baseline, owner_run, &files.directory),
        &files.log,
    )?;

    let mut waiting = owner_run.mutants.clone();
    loop {
        let status = running.poll(&run.signals)?;

        for finished in cargo_mutants::finished(&files.directory, &waiting) {
            waiting.retain(|name| *name != finished.name);

            let Some(settled) = tally.add(&owner_run.owner, finished) else {
                continue;
            };
            progress.push(classify(
                settled.mutant,
                settled.ending,
                &settled.records,
                baseline,
            ));
        }
        progress.busy(&owner_run.owner);

        let Some(status) = status else {
            continue;
        };
        if !waiting.is_empty() || !cargo_mutants::has_results(status) {
            return Err(Stop::failed(
                format!(
                    "cargo-mutants ended with {status} and {} of {} mutants of `{}` without a result",
                    waiting.len(),
                    owner_run.mutants.len(),
                    owner_run.owner
                ),
                process::read(&files.log).unwrap_or_default(),
            ));
        }

        return Ok(());
    }
}

fn require_copy_builds(run: &Run<'_>, mutant: &Subject) -> Result<(), Stop> {
    match cargo_mutants::copy_build_failure(run, &mutant.name)? {
        None => Ok(()),
        Some(output) => Err(Stop::failed(
            "no mutant was tested: the package does not build in the copy that cargo-mutants makes of it; `cargo orckales docs gaps` names the known causes",
            output,
        )),
    }
}

fn command(run: &Run<'_>, baseline: &Baseline, owner_run: &OwnerRun, directory: &Path) -> Command {
    let mut command = cargo_mutants::test_run(
        run,
        &TestRun {
            mutants: &owner_run.mutants,
            test: baseline.test(&owner_run.owner),
            timeout: time_limit(run, baseline),
            directory,
        },
    );
    command
        .env(EVIDENCE_ENV, "1")
        .env(BASELINE_ENV, &baseline.records)
        .env("PROPTEST_RNG_SEED", run.args.seed.to_string());

    command
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: &str = "steps-count";
    const ZERO: &str = "zero-is-zero";
    const FAILING: &str = "fails-with-no-mutant";

    fn mutant(name: &str, owners: &[&str]) -> Subject {
        Subject {
            id: format!("m-{name}"),
            name: name.to_string(),
            file: "src/steps.rs".to_string(),
            line: 1,
            function: None,
            change: name.to_string(),
            author: None,
            owners: owners.iter().map(|owner| owner.to_string()).collect(),
        }
    }

    fn mutants() -> Vec<Subject> {
        vec![
            mutant("in is_zero", &[STEPS, ZERO]),
            mutant("in steps", &[STEPS]),
            mutant("in label", &[FAILING, ZERO]),
        ]
    }

    fn judges(owner: &str) -> bool {
        owner != FAILING
    }

    fn finished(name: &str, ending: Ending, log: &str) -> Finished {
        Finished {
            name: name.to_string(),
            ending,
            log: log.to_string(),
        }
    }

    #[test]
    fn each_owner_that_judges_has_a_run_with_its_own_mutants() {
        let runs: Vec<(String, Vec<String>)> = owner_runs(&mutants(), judges)
            .into_iter()
            .map(|run| (run.owner, run.mutants))
            .collect();

        assert_eq!(
            runs,
            [
                (
                    STEPS.to_string(),
                    vec!["in is_zero".to_string(), "in steps".to_string()]
                ),
                (
                    ZERO.to_string(),
                    vec!["in is_zero".to_string(), "in label".to_string()]
                ),
            ]
        );
    }

    #[test]
    fn a_mutant_settles_when_the_run_of_each_judging_owner_has_its_result() {
        let unit = format!(
            "{}{}",
            evidence::MARKER,
            r#"{"kind":"unit","property":"zero-is-zero","package":"pkg","unit":"fixed seed 1","route":"fixed seed","outcome":"violation","law":"zero","checkpoint":null,"detail":null,"history":null,"replay":null,"histories":1,"work":0,"trace":"aa","reach":{}}"#
        );
        let mut tally = Tally::new(mutants(), judges);

        assert!(
            tally
                .add(STEPS, finished("in is_zero", Ending::Timeout, ""))
                .is_none()
        );
        let settled = tally
            .add(ZERO, finished("in is_zero", Ending::Tested, &unit))
            .expect("both owners have a result");

        assert_eq!(settled.mutant.name, "in is_zero");
        assert_eq!(settled.ending, Ending::Timeout);
        assert_eq!(settled.records.len(), 1);

        let alone = tally.add(STEPS, finished("in steps", Ending::Unviable, ""));
        assert_eq!(alone.map(|settled| settled.ending), Some(Ending::Unviable));

        let waits_for_no_failing_owner = tally.add(ZERO, finished("in label", Ending::Tested, ""));
        assert!(waits_for_no_failing_owner.is_some());
    }

    #[test]
    fn a_result_that_no_mutant_waits_for_settles_nothing() {
        let mut tally = Tally::new(mutants(), judges);

        assert!(
            tally
                .add(STEPS, finished("in nothing", Ending::Tested, ""))
                .is_none()
        );
        assert!(
            tally
                .add(ZERO, finished("in steps", Ending::Tested, ""))
                .is_none()
        );

        let first = tally.add(STEPS, finished("in steps", Ending::Tested, ""));
        assert!(first.is_some());
        let again = tally.add(STEPS, finished("in steps", Ending::Tested, ""));
        assert!(again.is_none());
    }

    #[test]
    fn a_mutant_that_one_owner_could_not_build_is_unviable_and_a_timeout_outlasts_a_test() {
        assert_eq!(
            of_every_owner(Ending::Tested, Ending::Tested),
            Ending::Tested
        );
        assert_eq!(
            of_every_owner(Ending::Tested, Ending::Timeout),
            Ending::Timeout
        );
        assert_eq!(
            of_every_owner(Ending::Timeout, Ending::Tested),
            Ending::Timeout
        );
        assert_eq!(
            of_every_owner(Ending::Timeout, Ending::Unviable),
            Ending::Unviable
        );
        assert_eq!(
            of_every_owner(Ending::Unviable, Ending::Tested),
            Ending::Unviable
        );
    }
}
