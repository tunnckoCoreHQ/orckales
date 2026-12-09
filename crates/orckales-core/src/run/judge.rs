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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verdict::violation;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Fault {
        DriverCrash,
        ModelCrash,
        LawRejects,
        UndeclaredState,
    }

    struct Faulty;

    impl Oracle for Faulty {
        type History = &'static [Fault];
        type Expected = ();

        fn model(&self, history: &Self::History, _trace: &Trace) {
            assert!(!history.contains(&Fault::ModelCrash), "the model crashed");
        }

        fn driver(&self, history: &Self::History, observe: &mut Observer) {
            if history.contains(&Fault::UndeclaredState) {
                observe.reach("undeclared");
            }

            assert!(!history.contains(&Fault::DriverCrash), "the driver crashed");
        }

        fn check(&self, history: &Self::History, _trace: &Trace, _expected: &()) -> Verdict {
            if history.contains(&Fault::LawRejects) {
                return violation("checkpoint", "the law", "the law rejects the history");
            }

            Verdict::Pass
        }
    }

    fn judgment(history: &'static [Fault]) -> Judgment {
        let judge = Judge {
            oracle: &Faulty,
            histories: &Histories::enumerated(vec![history]),
        };

        judge.judge(&history)
    }

    fn failure(history: &'static [Fault]) -> Option<Kind> {
        judgment(history).failure.map(|failure| failure.kind)
    }

    fn the_law() -> Option<Kind> {
        Some(Kind::Law("the law".to_string()))
    }

    #[test]
    fn a_history_with_no_fault_passes() {
        assert_eq!(failure(&[]), None);
    }

    #[test]
    fn the_verdict_of_a_law_comes_before_a_driver_crash_and_a_reach_failure() {
        assert_eq!(failure(&[Fault::LawRejects]), the_law());
        assert_eq!(failure(&[Fault::LawRejects, Fault::DriverCrash]), the_law());
        assert_eq!(
            failure(&[Fault::LawRejects, Fault::UndeclaredState]),
            the_law()
        );
        assert_eq!(
            failure(&[
                Fault::LawRejects,
                Fault::DriverCrash,
                Fault::UndeclaredState
            ]),
            the_law()
        );
    }

    #[test]
    fn a_judgment_keeps_the_crash_that_the_verdict_of_a_law_came_before() {
        let judgment = judgment(&[Fault::LawRejects, Fault::DriverCrash]);

        assert_eq!(judgment.crash.as_deref(), Some("the driver crashed"));
    }

    #[test]
    fn a_driver_crash_comes_before_a_reach_failure() {
        assert_eq!(failure(&[Fault::DriverCrash]), Some(Kind::Driver));
        assert_eq!(
            failure(&[Fault::DriverCrash, Fault::UndeclaredState]),
            Some(Kind::Driver)
        );
    }

    #[test]
    fn a_model_crash_comes_before_the_verdict_of_a_law_and_a_reach_failure() {
        assert_eq!(failure(&[Fault::ModelCrash]), Some(Kind::Model));
        assert_eq!(
            failure(&[Fault::ModelCrash, Fault::LawRejects]),
            Some(Kind::Model)
        );
        assert_eq!(
            failure(&[Fault::ModelCrash, Fault::UndeclaredState]),
            Some(Kind::Model)
        );
    }

    #[test]
    fn a_model_crash_after_a_driver_crash_is_a_driver_crash() {
        assert_eq!(
            failure(&[Fault::ModelCrash, Fault::DriverCrash]),
            Some(Kind::Driver)
        );
        assert_eq!(
            failure(&[
                Fault::ModelCrash,
                Fault::DriverCrash,
                Fault::LawRejects,
                Fault::UndeclaredState
            ]),
            Some(Kind::Driver)
        );
    }

    #[test]
    fn a_state_that_is_not_declared_is_a_reach_failure() {
        assert_eq!(failure(&[Fault::UndeclaredState]), Some(Kind::Reach));
    }
}
