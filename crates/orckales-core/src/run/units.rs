use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::Debug;
use std::hash::{BuildHasher, Hasher};
use std::panic::{self, AssertUnwindSafe};

use proptest::strategy::{BoxedStrategy, Strategy, ValueTree};
use proptest::test_runner::{
    Config, FailurePersistence, FileFailurePersistence, RngSeed, TestCaseError, TestError,
    TestRunner,
};

use crate::calibration::{Calibrated, Calibration, HistoryRef, Selected, Wrong};
use crate::evidence::{self, Fnv1a, Record, Route, WORK_BOUND};
use crate::histories::{Constructed, Fixed, Generated, Source};
use crate::oracle::Oracle;
use crate::trace::{caught, panic_text};

use super::judge::{Judge, Judgment};
use super::{Failure, Kind, RUNS_MULTIPLIER_ENV, Settings, Site};

const DETERMINISM_SAMPLES: u64 = 3;

pub(crate) struct Stats {
    pub(crate) histories: u64,
    pub(crate) work: u64,
    pub(crate) hash: Fnv1a,
    pub(crate) reach: BTreeMap<String, u64>,
}

impl Stats {
    fn new() -> Self {
        Self {
            histories: 0,
            work: 0,
            hash: Fnv1a::default(),
            reach: BTreeMap::new(),
        }
    }

    fn record(&mut self, judgment: &Judgment) {
        self.histories += 1;
        self.work += judgment.work;

        let trace = serde_json::to_vec(&judgment.trace).expect("a trace is data");
        self.hash.write(&trace);

        for state in &judgment.entered {
            *self.reach.entry(state.clone()).or_default() += 1;
        }
    }
}

pub(crate) struct Unit {
    pub(crate) name: String,
    pub(crate) route: Route,
    pub(crate) seed: Option<u64>,
    pub(crate) stats: Stats,
    pub(crate) failure: Option<Failure>,
}

impl Unit {
    fn of(
        name: impl Into<String>,
        route: Route,
        run: impl FnOnce(&mut Stats) -> Result<(), Failure>,
    ) -> Self {
        let mut stats = Stats::new();
        let failure = run(&mut stats).err();

        Self::new(name, route, stats, failure)
    }

    fn new(name: impl Into<String>, route: Route, stats: Stats, failure: Option<Failure>) -> Self {
        Self {
            name: name.into(),
            route,
            seed: None,
            stats,
            failure,
        }
    }
}

pub(crate) fn run<O: Oracle>(
    property: &Calibrated<O>,
    site: &Site,
    settings: &Settings,
    finished: &mut dyn FnMut(&Unit),
) -> Vec<Unit> {
    let mut ledger = Ledger {
        property,
        baseline: None,
        units: Vec::new(),
        finished,
    };
    if let Some(problem) = property.problem() {
        ledger.refuse(problem);
        return ledger.units;
    }
    match baseline_work(property, site, settings) {
        Ok(baseline) => ledger.baseline = baseline,
        Err(problem) => {
            ledger.refuse(problem);
            return ledger.units;
        }
    }
    let runs_multiplier = match runs_multiplier(settings) {
        Ok(runs_multiplier) => runs_multiplier,
        Err(problem) => {
            ledger.refuse(problem);
            return ledger.units;
        }
    };

    let mutant = settings.baseline.is_some();
    let plain_test_run = !mutant && !settings.evidence;
    let runner = Runner {
        property,
        judge: Judge {
            oracle: &property.oracle,
            histories: &property.histories,
        },
        site,
        mutant,
        keeps_regressions_file: plain_test_run,
        runs_multiplier,
    };
    match &property.histories.source {
        Source::Generated(generated) => {
            for seed in &generated.fixed_seeds {
                ledger.finish(runner.campaign(generated, *seed, Route::FixedSeed));
            }
            for constructed in &generated.constructed {
                ledger.finish(runner.constructed(generated, constructed));
            }
            for fixed in &generated.fixed {
                ledger.finish(runner.fixed(fixed));
            }

            let seed = settings.seed.unwrap_or_else(random_seed);
            ledger.finish(runner.campaign(generated, seed, Route::RandomSeed));
        }
        Source::Enumerated(histories) => ledger.finish(runner.enumerated(histories)),
    }

    if runner.mutant {
        return ledger.units;
    }

    for calibration in &property.calibrations {
        ledger.finish(runner.calibration(calibration));
    }
    ledger.finish(runner.determinism());
    ledger.require_work();

    ledger.units
}

struct Ledger<'a, O: Oracle> {
    property: &'a Calibrated<O>,
    baseline: Option<BTreeMap<String, u64>>,
    units: Vec<Unit>,
    finished: &'a mut dyn FnMut(&Unit),
}

impl<O: Oracle> Ledger<'_, O> {
    fn finish(&mut self, mut unit: Unit) {
        if unit.failure.is_none() {
            unit.failure = self.work_bound(&unit);
        }

        (self.finished)(&unit);
        self.units.push(unit);
    }

    fn refuse(&mut self, problem: String) {
        let failure = Failure::new(Kind::Framework, problem);
        self.finish(Unit::new(
            "registration",
            Route::NoHistory,
            Stats::new(),
            Some(failure),
        ));
    }

    fn work_bound(&self, unit: &Unit) -> Option<Failure> {
        let ratio = self.property.work?;
        let baseline = *self.baseline.as_ref()?.get(&unit.name)?;
        let work = unit.stats.work;
        if work as f64 <= ratio * baseline as f64 {
            return None;
        }

        Some(Failure {
            kind: Kind::Law(WORK_BOUND.to_string()),
            checkpoint: Some("work".to_string()),
            difference: format!(
                "the unit did {work} units of work; the unmodified code did {baseline}, and the bound is {ratio} times that"
            ),
            values: None,
            history: None,
        })
    }

    fn require_work(&mut self) {
        let counted = self.units.iter().any(|unit| unit.stats.work > 0);
        let failed = self.units.iter().any(|unit| unit.failure.is_some());
        if self.property.work.is_none() || counted || failed {
            return;
        }

        let failure = Failure::new(
            Kind::Framework,
            "`work` is declared, but no history counted any work; call `orckales_core::work::tick()` where production does the work that the bound limits",
        );
        self.finish(Unit::new(
            "work bound",
            Route::NoHistory,
            Stats::new(),
            Some(failure),
        ));
    }
}

struct Runner<'a, O: Oracle> {
    property: &'a Calibrated<O>,
    judge: Judge<'a, O>,
    site: &'a Site,
    mutant: bool,
    keeps_regressions_file: bool,
    /// How many times its run budget the random campaign runs. A fixed-seed
    /// campaign keeps its budget, so it runs the same histories on every run.
    runs_multiplier: u32,
}

impl<O: Oracle> Runner<'_, O> {
    fn campaign(&self, generated: &Generated<O::History>, seed: u64, route: Route) -> Unit {
        let name = match route {
            Route::FixedSeed => format!("fixed seed {seed}"),
            _ => "random seed".to_string(),
        };
        let runs = match route {
            Route::RandomSeed => generated.runs.saturating_mul(self.runs_multiplier),
            _ => generated.runs,
        };

        let persistence: Option<Box<dyn FailurePersistence>> =
            if route == Route::RandomSeed && self.keeps_regressions_file {
                Some(Box::new(FileFailurePersistence::WithSource(
                    "proptest-regressions",
                )))
            } else {
                None
            };
        let config = Config {
            cases: runs,
            rng_seed: RngSeed::Fixed(seed),
            source_file: Some(self.site.file),
            failure_persistence: persistence,
            ..Config::default()
        };

        // proptest ends with the last history that failed, which is the
        // minimal one, so the failure kept last is the one to report.
        let stats = RefCell::new(Stats::new());
        let kept: RefCell<Option<Failure>> = RefCell::new(None);
        let test = |history: O::History| {
            let mutant_run_needs_no_shrinking = self.mutant && kept.borrow().is_some();
            if mutant_run_needs_no_shrinking {
                return Ok(());
            }

            let judgment = self.judge.judge(&history);
            let Some(failure) = judgment.failure else {
                stats.borrow_mut().record(&judgment);
                return Ok(());
            };

            let mut kept = kept.borrow_mut();
            let not_the_failure_being_shrunk =
                kept.as_ref().is_some_and(|kept| kept.kind != failure.kind);
            if not_the_failure_being_shrunk {
                return Ok(());
            }

            let reason = failure.difference.clone();
            *kept = Some(failure.on(&history));

            Err(TestCaseError::fail(reason))
        };
        let result = caught(|| TestRunner::new(config).run(&generated.strategy, test));

        let failure = match result {
            Ok(Ok(())) => None,
            Ok(Err(TestError::Fail(..))) => kept.into_inner(),
            Ok(Err(TestError::Abort(reason))) => Some(Failure::new(
                Kind::Framework,
                format!("the campaign stopped: {reason}"),
            )),
            // The judge catches the panics of the oracle, so this one is the
            // strategy's. A failure that came before it, on a history that the
            // strategy did build, is still the failure.
            Err(panic) => kept
                .into_inner()
                .or_else(|| Some(no_history(seed, &strategy_panicked(panic)))),
        };

        Unit {
            name,
            route,
            seed: Some(seed),
            stats: stats.into_inner(),
            failure,
        }
    }

    fn constructed(
        &self,
        generated: &Generated<O::History>,
        constructed: &Constructed<O::History>,
    ) -> Unit {
        let name = format!("constructed: {}", constructed.name);

        Unit::of(name, Route::FixedHistory, |stats| {
            for base in 0..generated.bases {
                let history = self.build(generated, constructed, base)?;
                let judgment = self.pass(&history, stats)?;

                if let Some(state) = judgment.first_not_entered(&constructed.enters) {
                    return Err(Failure::new(
                        Kind::Reach,
                        format!(
                            "the constructed history \"{}\" did not enter \"{state}\" on base {base}",
                            constructed.name
                        ),
                    )
                    .on(&history));
                }
            }

            Ok(())
        })
    }

    fn fixed(&self, fixed: &Fixed<O::History>) -> Unit {
        let name = format!("fixed: {}", fixed.name);

        Unit::of(name, Route::FixedHistory, |stats| {
            let judgment = self.pass(&fixed.history, stats)?;

            match judgment.first_not_entered(&fixed.enters) {
                None => Ok(()),
                Some(state) => Err(Failure::new(
                    Kind::Reach,
                    format!(
                        "the fixed history \"{}\" did not enter \"{state}\"",
                        fixed.name
                    ),
                )
                .on(&fixed.history)),
            }
        })
    }

    fn enumerated(&self, histories: &[O::History]) -> Unit {
        Unit::of("enumerated", Route::Case, |stats| {
            for history in histories {
                self.pass(history, stats)?;
            }

            match self
                .property
                .histories
                .states
                .iter()
                .find(|state| !stats.reach.contains_key(*state))
            {
                None => Ok(()),
                Some(state) => Err(Failure::new(
                    Kind::Reach,
                    format!("no enumerated history entered the declared state \"{state}\""),
                )),
            }
        })
    }

    fn calibration(&self, calibration: &Calibration<O>) -> Unit {
        let name = format!("calibration: {}", calibration.name);

        Unit::of(name, Route::Calibration, |stats| {
            self.calibrate(calibration, stats)
        })
    }

    fn calibrate(&self, calibration: &Calibration<O>, stats: &mut Stats) -> Result<(), Failure> {
        let history = self.select(calibration.history)?;
        let clean = self.pass(&history, stats).map_err(|failure| {
            Failure::new(
                Kind::Calibration,
                format!(
                    "the history fails before the wrong answer is planted, with {}: {}",
                    failure.kind.label(),
                    failure.difference
                ),
            )
            .on(&history)
        })?;

        let rejection = match &calibration.wrong {
            Wrong::Driver(driver) => {
                let wrong = self.judge.judge_with(&history, driver.as_ref());
                if let Some(crash) = wrong.crash {
                    return Err(Failure::new(
                        Kind::Calibration,
                        format!(
                            "the mutant driver panicked, and a crash is not a rejection: {crash}"
                        ),
                    )
                    .on(&history));
                }

                wrong.failure
            }
            Wrong::Corrupt(corrupt) => {
                let corrupted =
                    panic::catch_unwind(AssertUnwindSafe(|| corrupt(&clean.trace, &history)))
                        .map_err(|panic| {
                            Failure::new(
                                Kind::Calibration,
                                format!("the corruption panicked: {}", panic_text(panic)),
                            )
                        })?;
                let Some(corrupted) = corrupted else {
                    return Err(Failure::new(
                        Kind::Calibration,
                        "the corruption did not apply to the trace of the selected history",
                    )
                    .on(&history));
                };
                if corrupted == clean.trace {
                    return Err(Failure::new(
                        Kind::Calibration,
                        "the corrupted trace is equal to the clean trace",
                    )
                    .on(&history));
                }

                self.judge.judge_trace(&history, &corrupted)
            }
        };

        let law = &calibration.law;
        let problem = match rejection {
            None => format!("the check accepted the wrong answer; law \"{law}\" must reject it"),
            Some(Failure {
                kind: Kind::Law(rejected),
                difference,
                ..
            }) if rejected == *law => match &calibration.difference {
                Some(text) if !difference.contains(text) => format!(
                    "law \"{law}\" rejected the wrong answer, but its difference \"{difference}\" does not contain \"{text}\""
                ),
                _ => return Ok(()),
            },
            Some(failure) => format!(
                "law \"{law}\" must reject the wrong answer, but it failed with {}: {}",
                failure.kind.label(),
                failure.difference
            ),
        };

        Err(Failure::new(Kind::Calibration, problem).on(&history))
    }

    fn determinism(&self) -> Unit {
        Unit::of("determinism", Route::Calibration, |stats| {
            for history in self.determinism_subjects()? {
                let first = self.judge.judge(&history);
                let second = self.judge.judge(&history);
                stats.record(&first);

                if first.trace != second.trace {
                    return Err(Failure::new(
                        Kind::Framework,
                        "the same history gave two different traces; a failure of this property would not replay",
                    )
                    .on(&history));
                }
                if first.work != second.work {
                    return Err(Failure::new(
                        Kind::Framework,
                        format!(
                            "the same history counted {} and then {} units of work",
                            first.work, second.work
                        ),
                    )
                    .on(&history));
                }
            }

            Ok(())
        })
    }

    fn determinism_subjects(&self) -> Result<Vec<O::History>, Failure> {
        let generated = match &self.property.histories.source {
            Source::Enumerated(histories) => {
                return Ok(histories
                    .iter()
                    .take(DETERMINISM_SAMPLES as usize)
                    .cloned()
                    .collect());
            }
            Source::Generated(generated) => generated,
        };

        let mut subjects = Vec::new();
        for index in 0..DETERMINISM_SAMPLES {
            subjects.push(sample(generated, index)?);
        }
        for constructed in &generated.constructed {
            subjects.push(self.build(generated, constructed, 0)?);
        }
        subjects.extend(generated.fixed.iter().map(|fixed| fixed.history.clone()));

        Ok(subjects)
    }

    fn select(&self, history: HistoryRef) -> Result<O::History, Failure> {
        match history.select(&self.property.histories) {
            Some(Selected::Constructed(generated, constructed)) => {
                self.build(generated, constructed, 0)
            }
            Some(Selected::Stored(history)) => Ok(history.clone()),
            None => Err(Failure::new(
                Kind::Calibration,
                format!("{history:?} is not a history"),
            )),
        }
    }

    fn build(
        &self,
        generated: &Generated<O::History>,
        constructed: &Constructed<O::History>,
        base: usize,
    ) -> Result<O::History, Failure> {
        let base = sample(generated, base as u64)?;

        panic::catch_unwind(AssertUnwindSafe(|| (constructed.build)(&base))).map_err(|panic| {
            Failure::new(
                Kind::Framework,
                format!(
                    "the constructed history \"{}\" panicked while it was built: {}",
                    constructed.name,
                    panic_text(panic)
                ),
            )
        })
    }

    fn pass(&self, history: &O::History, stats: &mut Stats) -> Result<Judgment, Failure> {
        let mut judgment = self.judge.judge(history);
        stats.record(&judgment);

        match judgment.failure.take() {
            Some(failure) => Err(failure.on(history)),
            None => Ok(judgment),
        }
    }
}

fn sample<H: Debug>(generated: &Generated<H>, index: u64) -> Result<H, Failure> {
    let seed = generated.fixed_seeds[0].wrapping_add(index);

    value_at(&generated.strategy, seed).map_err(|reason| no_history(seed, &reason))
}

fn no_history(seed: u64, reason: &str) -> Failure {
    Failure::new(
        Kind::Framework,
        format!("the grammar gave no history at seed {seed}: {reason}"),
    )
}

fn strategy_panicked(panic: String) -> String {
    format!("the strategy panicked: {panic}")
}

fn value_at<H: Debug>(strategy: &BoxedStrategy<H>, seed: u64) -> Result<H, String> {
    let config = Config {
        rng_seed: RngSeed::Fixed(seed),
        failure_persistence: None,
        ..Config::default()
    };

    caught(|| {
        strategy
            .new_tree(&mut TestRunner::new(config))
            .map(|tree| tree.current())
    })
    .map_err(strategy_panicked)?
    .map_err(|reason| reason.to_string())
}

fn random_seed() -> u64 {
    std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish()
}

/// The multiplier of the run budget of the random campaign: 1 unless
/// `ORCKALES_RUNS_MULTIPLIER` holds a whole number above zero.
fn runs_multiplier(settings: &Settings) -> Result<u32, String> {
    let Some(text) = &settings.runs_multiplier else {
        return Ok(1);
    };

    match text.parse::<u32>() {
        Ok(multiplier) if multiplier > 0 => Ok(multiplier),
        _ => Err(format!(
            "`{RUNS_MULTIPLIER_ENV}` is \"{text}\"; it must be a whole number above zero"
        )),
    }
}

fn baseline_work<O: Oracle>(
    property: &Calibrated<O>,
    site: &Site,
    settings: &Settings,
) -> Result<Option<BTreeMap<String, u64>>, String> {
    let Some(path) = &settings.baseline else {
        return Ok(None);
    };
    let text = std::fs::read_to_string(path)
        .map_err(|error| format!("cannot read the baseline {}: {error}", path.display()))?;

    let records = evidence::baseline_records(&text)
        .map_err(|problem| format!("cannot read the baseline {}: {problem}", path.display()))?;

    let work = records
        .into_iter()
        .filter_map(|record| match record {
            Record::Unit(unit) if unit.property == property.id && unit.package == site.package => {
                Some((unit.unit, unit.work))
            }
            _ => None,
        })
        .collect();

    Ok(Some(work))
}
