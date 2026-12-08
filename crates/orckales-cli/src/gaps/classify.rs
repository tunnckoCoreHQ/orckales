//! What one mutant's run says: which law rejected it, or which kind of gap
//! it is.

use orckales_core::evidence::{Outcome, Record, Route, UnitRecord};
use serde::Serialize;

use super::baseline::{Baseline, outcome_name};
use super::subjects::Mutant;

/// The classes of a mutant. Only `Killed` and `Unviable` are not gaps: only
/// a law's verdict on a route that replays kills a mutant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Class {
    Killed,
    RandomOnlyKill,
    Crashed,
    FrameworkError,
    Timeout,
    NotJudged,
    ExtraWork,
    NotObserved,
    Unreached,
    Blocked,
    Excluded,
    DoesNotApply,
    Unviable,
}

impl Class {
    pub fn name(self) -> &'static str {
        match self {
            Class::Killed => "killed",
            Class::RandomOnlyKill => "random-only-kill",
            Class::Crashed => "crashed",
            Class::FrameworkError => "framework-error",
            Class::Timeout => "timeout",
            Class::NotJudged => "not-judged",
            Class::ExtraWork => "extra-work",
            Class::NotObserved => "not-observed",
            Class::Unreached => "unreached",
            Class::Blocked => "blocked",
            Class::Excluded => "excluded",
            Class::DoesNotApply => "does-not-apply",
            Class::Unviable => "unviable",
        }
    }

    pub fn is_gap(self) -> bool {
        !matches!(self, Class::Killed | Class::Unviable)
    }
}

/// A law's verdict against a mutant.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Rejection {
    pub property: String,
    pub law: String,
    pub unit: String,
    pub route: Route,
    /// The history that the law rejected, as its `Debug` text.
    pub history: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Judged {
    #[serde(flatten)]
    pub mutant: Mutant,
    pub class: Class,
    /// Every law verdict against the mutant, in the order the units ran. The
    /// first one on a route that replays is the first law to reject.
    pub rejections: Vec<Rejection>,
    /// The one thing to do about a gap.
    pub message: Option<String>,
}

impl Judged {
    /// The first law to reject the mutant on a route that replays.
    pub fn first_law(&self) -> Option<&Rejection> {
        self.rejections
            .iter()
            .find(|rejection| rejection.route != Route::RandomSeed)
    }
}

/// How cargo-mutants says the run of a mutant ended.
#[derive(Clone, Copy, PartialEq)]
pub enum Ending {
    Tested,
    Timeout,
    Unviable,
}

impl Ending {
    /// How a mutant ended that ended as `self` in the run of one owner and
    /// as `other` in the run of another.
    pub fn with(self, other: Ending) -> Ending {
        match (self, other) {
            (Ending::Unviable, _) | (_, Ending::Unviable) => Ending::Unviable,
            (Ending::Timeout, _) | (_, Ending::Timeout) => Ending::Timeout,
            (Ending::Tested, Ending::Tested) => Ending::Tested,
        }
    }
}

/// What a unit that passes with no mutant active did under the mutant.
struct Seen<'a> {
    baseline: &'a UnitRecord,
    mutant: Option<&'a UnitRecord>,
}

pub fn blocked(mutant: Mutant) -> Judged {
    let owners = mutant
        .owners
        .iter()
        .map(|owner| format!("`{owner}`"))
        .collect::<Vec<_>>();
    let message = format!(
        "Make {} pass with no mutant active, then check again: this mutant waits for it.",
        owners.join(", ")
    );

    Judged {
        mutant,
        class: Class::Blocked,
        rejections: Vec::new(),
        message: Some(message),
    }
}

pub fn excluded(mutant: Mutant) -> Judged {
    let message = format!(
        "Remove the `mutants::skip` attribute at line {}. It hides this code from cargo-mutants, so no mutant of it was judged, and a gap there stays unseen.",
        mutant.line
    );

    Judged {
        mutant,
        class: Class::Excluded,
        rejections: Vec::new(),
        message: Some(message),
    }
}

/// An authored mutant that has no place in its source, or with which the
/// package does not build. That is an error of its author, so it is a gap
/// and not `unviable`. `message` is the correction.
pub fn does_not_apply(mutant: Mutant, message: String) -> Judged {
    Judged {
        mutant,
        class: Class::DoesNotApply,
        rejections: Vec::new(),
        message: Some(message),
    }
}

pub fn classify(mutant: Mutant, ending: Ending, records: &[Record], baseline: &Baseline) -> Judged {
    if ending == Ending::Unviable {
        return Judged {
            mutant,
            class: Class::Unviable,
            rejections: Vec::new(),
            message: None,
        };
    }

    let units: Vec<&UnitRecord> = records
        .iter()
        .filter_map(|record| match record {
            Record::Unit(unit) => Some(unit),
            Record::Property(_) => None,
        })
        .collect();
    let seen: Vec<Seen<'_>> = mutant
        .owners
        .iter()
        .flat_map(|owner| baseline.judging(owner))
        .map(|baseline| Seen {
            baseline,
            mutant: units
                .iter()
                .copied()
                .find(|unit| unit.property == baseline.property && unit.unit == baseline.unit),
        })
        .collect();

    let rejections: Vec<Rejection> = seen
        .iter()
        .filter_map(|seen| seen.mutant)
        .filter(|unit| unit.outcome == Outcome::Violation)
        .map(|unit| Rejection {
            property: unit.property.clone(),
            law: unit.law.clone().unwrap_or_default(),
            unit: unit.unit.clone(),
            route: unit.route,
            history: unit.history.clone(),
        })
        .collect();
    let (class, message) = gap(&seen, &rejections, ending);

    Judged {
        mutant,
        class,
        rejections,
        message,
    }
}

fn gap(seen: &[Seen<'_>], rejections: &[Rejection], ending: Ending) -> (Class, Option<String>) {
    if rejections
        .iter()
        .any(|rejection| rejection.route != Route::RandomSeed)
    {
        return (Class::Killed, None);
    }
    if let Some(rejection) = rejections.first() {
        let message = format!(
            "Keep the counterexample that the random campaign of `{}` found as a fixed history: law \"{}\" rejects this mutant only there. The counterexample is {}.",
            rejection.property,
            rejection.law,
            rejection
                .history
                .as_deref()
                .unwrap_or("in the log of the mutant")
        );
        return (Class::RandomOnlyKill, Some(message));
    }
    if ending == Ending::Timeout {
        let message = "Bound the run of the owner tests so that they end, and let a law reject a run that does not.";
        return (Class::Timeout, Some(message.to_string()));
    }

    let failed = |outcomes: &[Outcome]| {
        seen.iter()
            .filter_map(|seen| seen.mutant)
            .find(|unit| outcomes.contains(&unit.outcome))
    };
    if let Some(unit) = failed(&[Outcome::Driver, Outcome::Model]) {
        let message = format!(
            "Production panicked in `{}` of `{}` where no law judged it ({}). Record the panic as an observation in the driver with `caught`, and state the law that decides the outcome of this input.",
            unit.unit,
            unit.property,
            unit.detail.as_deref().unwrap_or("no message")
        );
        return (Class::Crashed, Some(message));
    }
    if let Some(missing) = seen.iter().find(|seen| seen.mutant.is_none()) {
        let message = format!(
            "The test of `{}` ended before `{}` ran: the mutant stopped the test process. Let the driver end, and state the law that decides the outcome of this input.",
            missing.baseline.property, missing.baseline.unit
        );
        return (Class::Crashed, Some(message));
    }
    if let Some(unit) = failed(&[Outcome::Reach, Outcome::Framework, Outcome::Calibration]) {
        let message = format!(
            "The check `{}` of `{}` failed with {} ({}), and it judges no behavior: state the law that decides the outcome of this input, and let it reject the change.",
            unit.unit,
            unit.property,
            outcome_name(unit.outcome),
            unit.detail.as_deref().unwrap_or("no message")
        );
        return (Class::FrameworkError, Some(message));
    }

    survivor(seen)
}

/// A mutant that every unit passed. A changed trace is an observation that
/// no law judged; more work for the same trace is a lost shortcut; and the
/// same trace for the same work is code that no history observes.
fn survivor(seen: &[Seen<'_>]) -> (Class, Option<String>) {
    let pairs = || {
        seen.iter()
            .filter_map(|seen| seen.mutant.map(|mutant| (seen.baseline, mutant)))
    };

    if let Some((_, unit)) = pairs().find(|(baseline, mutant)| baseline.trace != mutant.trace) {
        let message = format!(
            "Make a law of `{}` reject the changed observation: the trace of `{}` changed, and the check accepted it.",
            unit.property, unit.unit
        );
        return (Class::NotJudged, Some(message));
    }
    if let Some((baseline, unit)) = pairs().find(|(baseline, mutant)| mutant.work > baseline.work) {
        let message = format!(
            "Declare `work: Some({})` on `{}`, so that its work bound rejects this mutant: it changed no observation, and the work of `{}` rose from {} to {}.",
            bound_between(baseline.work, unit.work),
            unit.property,
            unit.unit,
            baseline.work,
            unit.work
        );
        return (Class::ExtraWork, Some(message));
    }

    let owners: Vec<String> = {
        let mut owners: Vec<&str> = seen
            .iter()
            .map(|seen| seen.baseline.property.as_str())
            .collect();
        owners.dedup();
        owners
            .into_iter()
            .map(|owner| format!("`{owner}`"))
            .collect()
    };
    let message = format!(
        "Observe the value this code changes in the driver of {}, and let a law compare it. Where the changed code gives the same result on every history, add a constructed history on which it gives a different one.",
        owners.join(" or ")
    );

    (Class::NotObserved, Some(message))
}

/// A work bound that accepts the unmodified code and rejects the mutant:
/// halfway between the two, as a ratio with one decimal.
fn bound_between(before: u64, after: u64) -> String {
    if before == 0 {
        return "1.0".to_string();
    }

    let ratio = after as f64 / before as f64;
    let halfway = 1.0 + (ratio - 1.0) / 2.0;
    let rounded = (halfway * 10.0).floor() / 10.0;

    format!("{:.1}", rounded.max(1.0))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::*;

    const CAMPAIGN: &str = "fixed seed 1";
    const FIXED: &str = "fixed: empty";
    const RANDOM: &str = "random seed";

    fn unit(name: &str, route: Route, outcome: Outcome) -> UnitRecord {
        UnitRecord {
            property: "slug-text".to_string(),
            package: "pkg".to_string(),
            unit: name.to_string(),
            route,
            outcome,
            law: (outcome == Outcome::Violation).then(|| "slug text".to_string()),
            checkpoint: None,
            detail: None,
            history: None,
            replay: None,
            histories: 100,
            work: 40,
            trace: "aa".to_string(),
            reach: BTreeMap::new(),
        }
    }

    fn passing() -> Vec<UnitRecord> {
        vec![
            unit(CAMPAIGN, Route::FixedSeed, Outcome::Pass),
            unit(FIXED, Route::FixedHistory, Outcome::Pass),
            unit(RANDOM, Route::RandomSeed, Outcome::Pass),
        ]
    }

    /// The units of a mutant run: the passing ones, with `change` applied to
    /// the one named `name`.
    fn with(name: &str, change: impl Fn(&mut UnitRecord)) -> Vec<UnitRecord> {
        let mut units = passing();
        change(
            units
                .iter_mut()
                .find(|unit| unit.unit == name)
                .expect("the unit exists"),
        );

        units
    }

    fn class_of(ending: Ending, units: Vec<UnitRecord>) -> Judged {
        let baseline = Baseline {
            properties: Vec::new(),
            units: passing(),
            seconds: 1,
            files: 1,
            failed_files: 0,
            records: PathBuf::new(),
        };
        let mutant = Mutant {
            id: "m00000000".to_string(),
            name: "src/slug.rs:1:1: replace slugify -> String with String::new()".to_string(),
            file: "src/slug.rs".to_string(),
            line: 1,
            function: Some("slugify".to_string()),
            change: "replace slugify -> String with String::new()".to_string(),
            owners: vec!["slug-text".to_string()],
            author: None,
        };
        let records: Vec<Record> = units.into_iter().map(Record::Unit).collect();

        classify(mutant, ending, &records, &baseline)
    }

    #[test]
    fn a_law_verdict_in_a_unit_that_replays_kills() {
        let judged = class_of(
            Ending::Tested,
            with(CAMPAIGN, |unit| {
                unit.outcome = Outcome::Violation;
                unit.law = Some("slug text".to_string());
            }),
        );

        assert_eq!(judged.class, Class::Killed);
        assert_eq!(
            judged.first_law().map(|first| first.law.as_str()),
            Some("slug text")
        );
        assert_eq!(judged.message, None);
    }

    #[test]
    fn a_law_verdict_in_the_random_campaign_alone_is_a_gap() {
        let judged = class_of(
            Ending::Tested,
            with(RANDOM, |unit| {
                unit.outcome = Outcome::Violation;
                unit.law = Some("slug text".to_string());
            }),
        );

        assert_eq!(judged.class, Class::RandomOnlyKill);
        assert_eq!(judged.first_law(), None);
        assert!(judged.message.unwrap().contains("fixed history"));
    }

    #[test]
    fn a_crash_is_a_gap_and_a_law_verdict_beside_it_still_kills() {
        let crash = |unit: &mut UnitRecord| {
            unit.outcome = Outcome::Driver;
            unit.detail = Some("index out of bounds".to_string());
        };

        let crashed = class_of(Ending::Tested, with(CAMPAIGN, crash));
        assert_eq!(crashed.class, Class::Crashed);
        assert!(crashed.message.unwrap().contains("index out of bounds"));

        let mut killed = with(CAMPAIGN, crash);
        let fixed = killed.iter_mut().find(|unit| unit.unit == FIXED).unwrap();
        fixed.outcome = Outcome::Violation;
        fixed.law = Some("slug text".to_string());
        assert_eq!(class_of(Ending::Tested, killed).class, Class::Killed);
    }

    #[test]
    fn a_test_that_ends_before_a_unit_ran_is_a_crash() {
        let mut units = passing();
        units.pop();

        let judged = class_of(Ending::Tested, units);

        assert_eq!(judged.class, Class::Crashed);
        assert!(judged.message.unwrap().contains("random seed"));
    }

    #[test]
    fn a_timeout_without_a_law_verdict_is_a_timeout() {
        assert_eq!(class_of(Ending::Timeout, Vec::new()).class, Class::Timeout);
    }

    #[test]
    fn a_mutant_that_does_not_build_is_not_a_gap() {
        let judged = class_of(Ending::Unviable, Vec::new());

        assert_eq!(judged.class, Class::Unviable);
        assert!(!judged.class.is_gap());
    }

    #[test]
    fn a_reach_failure_alone_is_a_framework_error() {
        let judged = class_of(
            Ending::Tested,
            with(CAMPAIGN, |unit| unit.outcome = Outcome::Reach),
        );

        assert_eq!(judged.class, Class::FrameworkError);
    }

    #[test]
    fn a_changed_trace_that_every_check_accepts_is_not_judged() {
        let judged = class_of(
            Ending::Tested,
            with(CAMPAIGN, |unit| unit.trace = "bb".to_string()),
        );

        assert_eq!(judged.class, Class::NotJudged);
    }

    #[test]
    fn more_work_for_the_same_trace_is_extra_work_and_names_a_bound() {
        let judged = class_of(Ending::Tested, with(CAMPAIGN, |unit| unit.work = 120));

        assert_eq!(judged.class, Class::ExtraWork);
        // Halfway between 1 and the ratio 3.
        assert!(judged.message.unwrap().contains("work: Some(2.0)"));
    }

    #[test]
    fn the_same_trace_for_the_same_work_is_not_observed() {
        let judged = class_of(Ending::Tested, passing());

        assert_eq!(judged.class, Class::NotObserved);
        assert!(judged.class.is_gap());
    }

    #[test]
    fn a_bound_between_two_work_counts_accepts_the_first_and_rejects_the_second() {
        assert_eq!(bound_between(0, 7), "1.0");
        assert_eq!(bound_between(10, 11), "1.0");
        assert_eq!(bound_between(10, 14), "1.2");
        assert_eq!(bound_between(40, 120), "2.0");
    }
}
