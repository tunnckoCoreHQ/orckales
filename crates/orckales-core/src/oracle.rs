//! The parts of an oracle that judge production: model, driver, and check.

use std::fmt::Debug;

use crate::trace::{Observer, Trace};
use crate::verdict::Verdict;

/// The model, driver, and check of one or more laws. The parts keep their
/// jobs apart: the model never runs production, the driver never judges, and
/// only the check reports a violation.
pub trait Oracle {
    /// Starting conditions plus a sequence of actions or inputs.
    type History: Clone + Debug + 'static;
    /// What the model predicts for a history.
    type Expected;

    /// The expected result of `history`, without production. A model of an
    /// environment the driver observes may read the inputs the driver
    /// recorded in `trace`, never what production showed. It must accept any
    /// prefix of a trace: a driver that panics cuts its trace short.
    fn model(&self, history: &Self::History, trace: &Trace) -> Self::Expected;

    /// Runs `history` through the real production entry point and records
    /// public observations.
    fn driver(&self, history: &Self::History, observe: &mut Observer);

    /// Compares the observations with the model at each checkpoint.
    fn check(&self, history: &Self::History, trace: &Trace, expected: &Self::Expected) -> Verdict;

    /// The declared states `history` entered. By default, the states the
    /// driver reported with [`Observer::reach`].
    fn reached(
        &self,
        _history: &Self::History,
        trace: &Trace,
        _expected: &Self::Expected,
    ) -> Vec<String> {
        trace.reached()
    }
}
