use std::collections::BTreeSet;
use std::panic::{self, AssertUnwindSafe};

use crate::ambient;
use crate::histories::Histories;
use crate::oracle::Oracle;
use crate::sequence;
use crate::trace::{Observer, Trace, panic_text};
use crate::verdict::Verdict;

use super::{Failure, Kind};

pub(crate) struct Judgment {
    pub(crate) trace: Trace,
    pub(crate) work: u64,
    pub(crate) entered: BTreeSet<String>,
    pub(crate) failure: Option<Failure>,
    pub(crate) crash: Option<String>,
}

impl Judgment {
    pub(crate) fn first_not_entered<'a>(&self, enters: &'a [String]) -> Option<&'a String> {
        enters.iter().find(|state| !self.entered.contains(*state))
    }
}

pub(crate) struct Judge<'a, O: Oracle> {
    pub(crate) oracle: &'a O,
    pub(crate) histories: &'a Histories<O::History>,
}

impl<O: Oracle> Judge<'_, O> {
    pub(crate) fn judge(&self, history: &O::History) -> Judgment {
        self.judge_with(history, &|history, observer| {
            self.oracle.driver(history, observer)
        })
    }

    pub(crate) fn judge_with(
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

    pub(crate) fn judge_trace(&self, history: &O::History, trace: &Trace) -> Option<Failure> {
        self.appraise(history, trace, None).0
    }

    fn appraise(
        &self,
        history: &O::History,
        trace: &Trace,
        crash: Option<String>,
    ) -> (Option<Failure>, BTreeSet<String>) {
        let oracle = self.oracle;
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
        let histories = self.histories;

        histories
            .states
            .iter()
            .chain(&histories.measured)
            .any(|declared| declared == state)
    }
}
