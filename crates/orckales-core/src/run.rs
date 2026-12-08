//! Runs a property: every campaign, every constructed and fixed history,
//! every calibration, and the determinism check. Each of them is one unit.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::hash::{BuildHasher, Hasher};
use std::panic::{self, AssertUnwindSafe};
use std::path::PathBuf;

use proptest::strategy::{BoxedStrategy, Strategy, ValueTree};
use proptest::test_runner::{
    Config, FailurePersistence, FileFailurePersistence, RngSeed, TestCaseError, TestError,
    TestRunner,
};
use serde_json::Value;

use crate::ambient;
use crate::calibration::{Calibrated, Calibration, HistoryRef, Wrong};
use crate::evidence::{
    self, BASELINE_ENV, EVIDENCE_ENV, Outcome, PROTOCOL, PropertyRecord, Record, Route, UnitRecord,
    WORK_BOUND,
};
use crate::histories::{Constructed, Fixed, Generated, Source};
use crate::oracle::Oracle;
use crate::sequence;
use crate::trace::{Observer, Trace, panic_text};
use crate::verdict::Verdict;

const HASH_START: u64 = 0xcbf2_9ce4_8422_2325;
const HASH_PRIME: u64 = 0x0100_0000_01b3;
const RECORD_TEXT_LIMIT: usize = 1200;
const DETERMINISM_SAMPLES: u64 = 3;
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
        panic!("{}", render(&property, &site, &units));
    }
}

pub(crate) struct Settings {
    /// The seed of the random campaign, from `PROPTEST_RNG_SEED`.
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

/// What a failure is. Shrinking keeps it: a smaller history that fails in
/// another way is not the failure being shrunk.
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
            Kind::Law(_) => Outcome::Violation,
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
            Kind::Driver => "a driver crash".to_string(),
            Kind::Model => "a model crash".to_string(),
            Kind::Reach => "a reach failure".to_string(),
            Kind::Calibration => "a calibration failure".to_string(),
            Kind::Framework => "a framework error".to_string(),
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Failure {
    pub(crate) kind: Kind,
    pub(crate) checkpoint: Option<String>,
    pub(crate) difference: String,
    /// Boxed, so that a `Result` that carries a failure stays small.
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

struct Judgment {
    trace: Trace,
    work: u64,
    entered: BTreeSet<String>,
    failure: Option<Failure>,
    /// The panic of the driver or of production, when one cut the trace.
    crash: Option<String>,
}

pub(crate) struct Stats {
    pub(crate) histories: u64,
    pub(crate) work: u64,
    pub(crate) hash: u64,
    pub(crate) reach: BTreeMap<String, u64>,
}

impl Stats {
    fn new() -> Self {
        Self {
            histories: 0,
            work: 0,
            hash: HASH_START,
            reach: BTreeMap::new(),
        }
    }

    fn record(&mut self, judgment: &Judgment) {
        self.histories += 1;
        self.work += judgment.work;

        let trace = serde_json::to_vec(&judgment.trace).expect("a trace is data");
        for byte in trace {
            self.hash = (self.hash ^ u64::from(byte)).wrapping_mul(HASH_PRIME);
        }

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

/// Runs every unit of `property` and hands each record to `sink`.
pub(crate) fn execute<O: Oracle>(
    property: &Calibrated<O>,
    site: &Site,
    settings: &Settings,
    sink: &mut dyn FnMut(Record),
) -> Vec<Unit> {
    sink(Record::Property(property_record(property, site)));

    let mut ledger = Ledger {
        property,
        site,
        baseline: None,
        units: Vec::new(),
        sink,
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
    let runner = Runner {
        property,
        site,
        mutant,
        persist: !mutant && !settings.evidence,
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

    // A mutant run asks only which law rejects the mutant.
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
    site: &'a Site,
    /// The unmodified code's work in each unit, in a mutant run.
    baseline: Option<BTreeMap<String, u64>>,
    units: Vec<Unit>,
    sink: &'a mut dyn FnMut(Record),
}

impl<O: Oracle> Ledger<'_, O> {
    fn finish(&mut self, mut unit: Unit) {
        if unit.failure.is_none() {
            unit.failure = self.work_bound(&unit);
        }

        (self.sink)(Record::Unit(unit_record(self.property, self.site, &unit)));
        self.units.push(unit);
    }

    fn refuse(&mut self, problem: String) {
        let failure = Failure::new(Kind::Framework, problem);
        self.finish(Unit::new(
            "registration",
            Route::Calibration,
            Stats::new(),
            Some(failure),
        ));
    }

    /// The work bound: a unit that passes every law still fails when it does
    /// more than `work` times the unmodified code's work.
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

    /// A declared work bound over histories that count no work bounds
    /// nothing.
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
            Route::Calibration,
            Stats::new(),
            Some(failure),
        ));
    }
}

struct Runner<'a, O: Oracle> {
    property: &'a Calibrated<O>,
    site: &'a Site,
    mutant: bool,
    /// Whether the random campaign keeps a regressions file next to the oracle
    /// file, as proptest does for an integration test. Evidence runs do
    /// not: a file that one mutant writes would change the histories of the
    /// next mutant.
    persist: bool,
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
            if route == Route::RandomSeed && self.persist {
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
        let result = TestRunner::new(config).run(&generated.strategy, |history| {
            // A mutant run asks which law rejects, not for the minimal
            // history: every history after the failure passes unseen, which
            // ends the shrinking at once.
            if self.mutant && kept.borrow().is_some() {
                return Ok(());
            }

            let judgment = self.judge(&history);
            let Some(failure) = judgment.failure else {
                stats.borrow_mut().record(&judgment);
                return Ok(());
            };

            let mut kept = kept.borrow_mut();
            if kept.as_ref().is_some_and(|kept| kept.kind != failure.kind) {
                return Ok(());
            }

            let reason = failure.difference.clone();
            *kept = Some(failure.on(&history));

            Err(TestCaseError::fail(reason))
        });

        let failure = match result {
            Ok(()) => None,
            Err(TestError::Fail(..)) => kept.into_inner(),
            Err(TestError::Abort(reason)) => Some(Failure::new(
                Kind::Framework,
                format!("the campaign stopped: {reason}"),
            )),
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
        let mut stats = Stats::new();
        let failure = (0..generated.bases).find_map(|base| {
            self.run_constructed(generated, constructed, base, &mut stats)
                .err()
        });

        Unit::new(
            format!("constructed: {}", constructed.name),
            Route::FixedHistory,
            stats,
            failure,
        )
    }

    fn run_constructed(
        &self,
        generated: &Generated<O::History>,
        constructed: &Constructed<O::History>,
        base: usize,
        stats: &mut Stats,
    ) -> Result<(), Failure> {
        let history = self.build(generated, constructed, base)?;
        let judgment = self.pass(&history, stats)?;

        match constructed
            .enters
            .iter()
            .find(|state| !judgment.entered.contains(*state))
        {
            None => Ok(()),
            Some(state) => Err(Failure::new(
                Kind::Reach,
                format!(
                    "the constructed history \"{}\" did not enter \"{state}\" on base {base}",
                    constructed.name
                ),
            )
            .on(&history)),
        }
    }

    fn fixed(&self, fixed: &Fixed<O::History>) -> Unit {
        let mut stats = Stats::new();
        let failure = self.run_fixed(fixed, &mut stats).err();

        Unit::new(
            format!("fixed: {}", fixed.name),
            Route::FixedHistory,
            stats,
            failure,
        )
    }

    fn run_fixed(&self, fixed: &Fixed<O::History>, stats: &mut Stats) -> Result<(), Failure> {
        let judgment = self.pass(&fixed.history, stats)?;

        match fixed
            .enters
            .iter()
            .find(|state| !judgment.entered.contains(*state))
        {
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
    }

    fn enumerated(&self, histories: &[O::History]) -> Unit {
        let mut stats = Stats::new();
        let failure = self.run_enumerated(histories, &mut stats).err();

        Unit::new("enumerated", Route::Case, stats, failure)
    }

    fn run_enumerated(&self, histories: &[O::History], stats: &mut Stats) -> Result<(), Failure> {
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
    }

    fn calibration(&self, calibration: &Calibration<O>) -> Unit {
        let mut stats = Stats::new();
        let failure = self.calibrate(calibration, &mut stats).err();

        Unit::new(
            format!("calibration: {}", calibration.name),
            Route::Calibration,
            stats,
            failure,
        )
    }

    /// The selected history must pass clean, and the wrong answer must then
    /// fail under exactly the law the calibration names.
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
                let wrong = self.judge_with(&history, driver.as_ref());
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

                self.appraise(&history, &corrupted, None).0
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
        let mut stats = Stats::new();
        let failure = self.run_determinism(&mut stats).err();

        Unit::new("determinism", Route::Calibration, stats, failure)
    }

    fn run_determinism(&self, stats: &mut Stats) -> Result<(), Failure> {
        for history in self.determinism_subjects()? {
            let first = self.judge(&history);
            let second = self.judge(&history);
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
        let unknown = || Failure::new(Kind::Calibration, format!("{history:?} is not a history"));

        match (&self.property.histories.source, history) {
            (Source::Generated(generated), HistoryRef::Constructed(name)) => {
                let constructed = generated
                    .constructed
                    .iter()
                    .find(|constructed| constructed.name == name)
                    .ok_or_else(unknown)?;

                self.build(generated, constructed, 0)
            }
            (Source::Generated(generated), HistoryRef::Fixed(name)) => generated
                .fixed
                .iter()
                .find(|fixed| fixed.name == name)
                .map(|fixed| fixed.history.clone())
                .ok_or_else(unknown),
            (Source::Enumerated(histories), HistoryRef::Enumerated(index)) => {
                histories.get(index).cloned().ok_or_else(unknown)
            }
            _ => Err(unknown()),
        }
    }

    /// The constructed history over base `base`.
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

    /// Judges `history`, which must pass.
    fn pass(&self, history: &O::History, stats: &mut Stats) -> Result<Judgment, Failure> {
        let mut judgment = self.judge(history);
        stats.record(&judgment);

        match judgment.failure.take() {
            Some(failure) => Err(failure.on(history)),
            None => Ok(judgment),
        }
    }

    fn judge(&self, history: &O::History) -> Judgment {
        self.judge_with(history, &|history, observer| {
            self.property.oracle.driver(history, observer)
        })
    }

    fn judge_with(
        &self,
        history: &O::History,
        driver: &dyn Fn(&O::History, &mut Observer),
    ) -> Judgment {
        let mut observer = Observer::default();

        // A refusal that an earlier reader left is not about this history.
        sequence::take_refused();
        ambient::open();
        let crash = panic::catch_unwind(AssertUnwindSafe(|| driver(history, &mut observer)))
            .err()
            .map(panic_text);
        let (work, probed) = ambient::close();

        let trace = observer.into_trace();
        let (failure, mut entered) = self.appraise(history, &trace, crash.clone());
        entered.extend(probed.into_iter().filter(|state| self.declares(state)));

        // A sequence that breaks a precondition is no history of the grammar,
        // so nothing that its reader did after the refusal is a verdict.
        let failure = match sequence::take_refused() {
            Some(broken) => Some(Failure::new(Kind::Framework, broken)),
            None => failure,
        };

        Judgment {
            trace,
            work,
            entered,
            failure,
            crash,
        }
    }

    /// The model's and the check's judgment of `trace`, and the states the
    /// oracle says the history entered. A violation in a trace that a crash
    /// cut short is still the law's verdict; without one, the crash is the
    /// failure.
    fn appraise(
        &self,
        history: &O::History,
        trace: &Trace,
        crash: Option<String>,
    ) -> (Option<Failure>, BTreeSet<String>) {
        let oracle = &self.property.oracle;
        let judged = panic::catch_unwind(AssertUnwindSafe(|| {
            let expected = oracle.model(history, trace);
            let verdict = oracle.check(history, trace, &expected);
            let reached = oracle.reached(history, trace, &expected);

            (verdict, reached)
        }));
        let driver_crash = |crash: String| {
            Failure::new(
                Kind::Driver,
                format!("the driver or production panicked: {crash}"),
            )
        };

        let (verdict, reached) = match (judged, crash.clone()) {
            (Ok(judged), _) => judged,
            (Err(_), Some(crash)) => return (Some(driver_crash(crash)), BTreeSet::new()),
            (Err(panic), None) => {
                let failure = Failure::new(
                    Kind::Model,
                    format!("the model or the check panicked: {}", panic_text(panic)),
                );
                return (Some(failure), BTreeSet::new());
            }
        };
        let entered: BTreeSet<String> = reached.into_iter().collect();

        if let Verdict::Violation(violation) = verdict {
            let failure = Failure {
                kind: Kind::Law(violation.law),
                checkpoint: Some(violation.checkpoint),
                difference: violation.difference,
                values: violation.values.map(Box::new),
                history: None,
            };
            return (Some(failure), entered);
        }
        if let Some(crash) = crash {
            return (Some(driver_crash(crash)), entered);
        }
        if let Some(state) = entered.iter().find(|state| !self.declares(state)) {
            let failure = Failure::new(
                Kind::Reach,
                format!(
                    "the history reports the state \"{state}\", which is not declared or measured"
                ),
            );
            return (Some(failure), entered);
        }

        (None, entered)
    }

    fn declares(&self, state: &str) -> bool {
        let histories = &self.property.histories;

        histories
            .states
            .iter()
            .chain(&histories.measured)
            .any(|declared| declared == state)
    }
}

/// The base history `index`: the first value the grammar generates at the
/// first fixed seed plus `index`.
fn sample<H: Debug>(generated: &Generated<H>, index: u64) -> Result<H, Failure> {
    let seed = generated.fixed_seeds[0].wrapping_add(index);

    value_at(&generated.strategy, seed).map_err(|reason| {
        Failure::new(
            Kind::Framework,
            format!("the grammar gave no history at seed {seed}: {reason}"),
        )
    })
}

fn value_at<H: Debug>(strategy: &BoxedStrategy<H>, seed: u64) -> Result<H, String> {
    let config = Config {
        rng_seed: RngSeed::Fixed(seed),
        failure_persistence: None,
        ..Config::default()
    };

    strategy
        .new_tree(&mut TestRunner::new(config))
        .map(|tree| tree.current())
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

/// The work of each unit of this property in the baseline, when the run is a
/// mutant run.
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

    let work = text
        .lines()
        .filter_map(|line| serde_json::from_str::<Record>(line).ok())
        .filter_map(|record| match record {
            Record::Unit(unit) if unit.property == property.id && unit.package == site.package => {
                Some((unit.unit, unit.work))
            }
            _ => None,
        })
        .collect();

    Ok(Some(work))
}

fn property_record<O: Oracle>(property: &Calibrated<O>, site: &Site) -> PropertyRecord {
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

fn unit_record<O: Oracle>(property: &Calibrated<O>, site: &Site, unit: &Unit) -> UnitRecord {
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

/// The command that runs the failing unit again.
fn replay(site: &Site, unit: &Unit) -> String {
    let test = format!(
        "cargo test -p {} -- --exact {}",
        site.package,
        site.test_name()
    );

    match (unit.route, unit.seed) {
        (Route::RandomSeed, Some(seed)) => format!("PROPTEST_RNG_SEED={seed} {test}"),
        _ => test,
    }
}

fn render<O: Oracle>(property: &Calibrated<O>, site: &Site, units: &[Unit]) -> String {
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
