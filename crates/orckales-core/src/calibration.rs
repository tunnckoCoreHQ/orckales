use std::ops::Deref;

use crate::histories::{Constructed, Generated, Histories, Source};
use crate::oracle::Oracle;
use crate::property::Property;
use crate::trace::{Observer, Trace};

/// The one existing history a calibration corrupts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HistoryRef {
    /// A constructed history, by name: its first base.
    Constructed(&'static str),
    /// A fixed history, by name.
    Fixed(&'static str),
    /// An enumerated history, by index.
    Enumerated(usize),
}

pub(crate) enum Selected<'a, H> {
    Constructed(&'a Generated<H>, &'a Constructed<H>),
    Stored(&'a H),
}

impl HistoryRef {
    pub(crate) fn select<H>(self, histories: &Histories<H>) -> Option<Selected<'_, H>> {
        match (&histories.source, self) {
            (Source::Generated(generated), HistoryRef::Constructed(name)) => generated
                .constructed
                .iter()
                .find(|constructed| constructed.name == name)
                .map(|constructed| Selected::Constructed(generated, constructed)),
            (Source::Generated(generated), HistoryRef::Fixed(name)) => generated
                .fixed
                .iter()
                .find(|fixed| fixed.name == name)
                .map(|fixed| Selected::Stored(&fixed.history)),
            (Source::Enumerated(histories), HistoryRef::Enumerated(index)) => {
                histories.get(index).map(Selected::Stored)
            }
            _ => None,
        }
    }
}

type Corrupt<H> = Box<dyn Fn(&Trace, &H) -> Option<Trace>>;
type MutantDriver<H> = Box<dyn Fn(&H, &mut Observer)>;

pub(crate) enum Wrong<H> {
    Corrupt(Corrupt<H>),
    Driver(MutantDriver<H>),
}

pub(crate) struct Calibration<O: Oracle> {
    pub(crate) name: String,
    pub(crate) law: String,
    pub(crate) history: HistoryRef,
    pub(crate) difference: Option<String>,
    pub(crate) wrong: Wrong<O::History>,
}

/// A property with at least one calibration, which is the only kind that
/// runs. For each calibration, the selected history must pass clean, and the
/// check must then reject the wrong answer under exactly the named law.
pub struct Calibrated<O: Oracle> {
    pub(crate) property: Property<O>,
    pub(crate) calibrations: Vec<Calibration<O>>,
}

impl<O: Oracle> Property<O> {
    /// Calibrates the check with a corrupted trace: `corrupt` returns the
    /// altered copy of the clean trace of `history`, or `None` when nothing
    /// applies. Law `law` must reject it.
    pub fn calibrate_trace(
        self,
        name: &str,
        law: &str,
        history: HistoryRef,
        corrupt: impl Fn(&Trace, &O::History) -> Option<Trace> + 'static,
    ) -> Calibrated<O> {
        Calibrated {
            property: self,
            calibrations: Vec::new(),
        }
        .calibrate_trace(name, law, history, corrupt)
    }

    /// Calibrates the check with a mutant driver, such as production set up
    /// wrongly. Law `law` must reject what it records for `history`. A
    /// mutant driver that panics rejects nothing.
    pub fn calibrate_driver(
        self,
        name: &str,
        law: &str,
        history: HistoryRef,
        driver: impl Fn(&O::History, &mut Observer) + 'static,
    ) -> Calibrated<O> {
        Calibrated {
            property: self,
            calibrations: Vec::new(),
        }
        .calibrate_driver(name, law, history, driver)
    }
}

impl<O: Oracle> Calibrated<O> {
    /// One more calibration with a corrupted trace.
    pub fn calibrate_trace(
        self,
        name: &str,
        law: &str,
        history: HistoryRef,
        corrupt: impl Fn(&Trace, &O::History) -> Option<Trace> + 'static,
    ) -> Self {
        self.with(name, law, history, Wrong::Corrupt(Box::new(corrupt)))
    }

    /// One more calibration with a mutant driver.
    pub fn calibrate_driver(
        self,
        name: &str,
        law: &str,
        history: HistoryRef,
        driver: impl Fn(&O::History, &mut Observer) + 'static,
    ) -> Self {
        self.with(name, law, history, Wrong::Driver(Box::new(driver)))
    }

    /// Text that the difference of the last calibration's violation must
    /// contain, so the check rejects the wrong answer for the reason the
    /// calibration names.
    pub fn with_difference(mut self, text: &str) -> Self {
        if let Some(calibration) = self.calibrations.last_mut() {
            calibration.difference = Some(text.to_string());
        }

        self
    }

    fn with(
        mut self,
        name: &str,
        law: &str,
        history: HistoryRef,
        wrong: Wrong<O::History>,
    ) -> Self {
        self.calibrations.push(Calibration {
            name: name.to_string(),
            law: law.to_string(),
            history,
            difference: None,
            wrong,
        });

        self
    }
}

impl<O: Oracle> Deref for Calibrated<O> {
    type Target = Property<O>;

    fn deref(&self) -> &Property<O> {
        &self.property
    }
}
