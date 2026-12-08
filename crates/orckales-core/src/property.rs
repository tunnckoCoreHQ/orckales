//! The property: a law record, the code it answers for, and the parts that
//! enforce the law.

use std::collections::BTreeSet;

use crate::calibration::{Calibrated, HistoryRef};
use crate::histories::{Histories, Source};
use crate::oracle::Oracle;

/// A law and where it comes from.
#[derive(Clone, Debug)]
pub struct Law {
    /// The promise, stated so that a reader could predict an observation.
    pub statement: &'static str,
    /// The contract document and section, or the decision with who made it
    /// and when. Production output is evidence, never authority.
    pub authority: &'static str,
    /// What this property does not establish.
    pub limits: &'static str,
}

/// One law and everything that enforces it. Every field is required, so a
/// property cannot exist without its law record.
pub struct Property<O: Oracle> {
    /// A stable identifier, used in failures and in the gap check.
    pub id: &'static str,
    pub law: Law,
    /// The production code this oracle answers for: a source file relative to
    /// the package (`src/slug.rs`), or a function, type, or module in it
    /// (`src/slug.rs#slugify`, `src/memo.rs#Memo`). The gap check judges
    /// owned code only.
    pub owns: &'static [&'static str],
    pub oracle: O,
    pub histories: Histories<O::History>,
    /// The work bound: under the gap check, a mutant whose work in a unit is
    /// more than this many times the unmodified code's work fails under law
    /// `work bound`. A finite number of at least 1.
    pub work: Option<f64>,
}

impl<O: Oracle> Property<O> {
    pub(crate) fn record_problem(&self) -> Option<String> {
        let empty = [
            ("id", self.id),
            ("law.statement", self.law.statement),
            ("law.authority", self.law.authority),
            ("law.limits", self.law.limits),
        ]
        .into_iter()
        .find(|(_, text)| text.trim().is_empty());
        if let Some((field, _)) = empty {
            return Some(format!(
                "`{field}` is empty; a property states its law, its authority, and its limits"
            ));
        }

        if self.owns.is_empty() {
            return Some(
                "`owns` is empty; name the production code this oracle answers for".to_string(),
            );
        }
        if let Some(entry) = self.owns.iter().find(|entry| !owns_entry_is_valid(entry)) {
            return Some(format!(
                "`owns` entry \"{entry}\" is not a source file (`src/x.rs`) or a function in one (`src/x.rs#name`)"
            ));
        }

        match self.work {
            Some(ratio) if !(ratio.is_finite() && ratio >= 1.0) => Some(format!(
                "`work` is {ratio}; a work bound is a finite number of at least 1"
            )),
            _ => None,
        }
    }

    pub(crate) fn histories_problem(&self) -> Option<String> {
        let histories = &self.histories;
        if let Some(state) = histories
            .states
            .iter()
            .find(|state| histories.measured.contains(state))
        {
            return Some(format!("state \"{state}\" is both declared and measured"));
        }

        let known: BTreeSet<&str> = histories
            .states
            .iter()
            .chain(&histories.measured)
            .map(String::as_str)
            .collect();

        let generated = match &histories.source {
            Source::Enumerated(list) if list.is_empty() => {
                return Some("the enumerated source holds no history".to_string());
            }
            Source::Enumerated(_) => return None,
            Source::Generated(generated) => generated,
        };
        if generated.runs == 0 {
            return Some("`runs` is 0; a campaign runs at least one history".to_string());
        }
        if generated.fixed_seeds.is_empty() {
            return Some("no fixed seed; give at least one with `fixed_seeds`".to_string());
        }
        if generated.bases == 0 {
            return Some(
                "`bases` is 0; a constructed history runs over at least one base".to_string(),
            );
        }

        let named = generated
            .constructed
            .iter()
            .map(|history| (&history.name, &history.enters))
            .chain(
                generated
                    .fixed
                    .iter()
                    .map(|history| (&history.name, &history.enters)),
            );
        let mut names = BTreeSet::new();
        for (name, enters) in named {
            if !names.insert(name.as_str()) {
                return Some(format!("two histories are named \"{name}\""));
            }
            if let Some(state) = enters.iter().find(|state| !known.contains(state.as_str())) {
                return Some(format!(
                    "history \"{name}\" enters \"{state}\", which is not a declared or measured state"
                ));
            }
        }

        let constructed: BTreeSet<&str> = generated
            .constructed
            .iter()
            .flat_map(|history| history.enters.iter().map(String::as_str))
            .collect();
        histories
            .states
            .iter()
            .find(|state| !constructed.contains(state.as_str()))
            .map(|state| format!("no constructed history enters the declared state \"{state}\""))
    }
}

impl<O: Oracle> Calibrated<O> {
    /// The first reason this property cannot run, if any.
    pub(crate) fn problem(&self) -> Option<String> {
        self.record_problem()
            .or_else(|| self.histories_problem())
            .or_else(|| self.calibrations_problem())
    }

    fn calibrations_problem(&self) -> Option<String> {
        let mut names = BTreeSet::new();
        for calibration in &self.calibrations {
            if !names.insert(calibration.name.as_str()) {
                return Some(format!(
                    "two calibrations are named \"{}\"",
                    calibration.name
                ));
            }
            if calibration.law.trim().is_empty() {
                return Some(format!("calibration \"{}\" names no law", calibration.name));
            }
            if !self.selects(calibration.history) {
                return Some(format!(
                    "calibration \"{}\" selects {:?}, which is not a history of this property",
                    calibration.name, calibration.history
                ));
            }
        }

        None
    }

    fn selects(&self, history: HistoryRef) -> bool {
        match (&self.histories.source, history) {
            (Source::Generated(generated), HistoryRef::Constructed(name)) => generated
                .constructed
                .iter()
                .any(|constructed| constructed.name == name),
            (Source::Generated(generated), HistoryRef::Fixed(name)) => {
                generated.fixed.iter().any(|fixed| fixed.name == name)
            }
            (Source::Enumerated(list), HistoryRef::Enumerated(index)) => index < list.len(),
            _ => false,
        }
    }
}

fn owns_entry_is_valid(entry: &str) -> bool {
    let (file, function) = match entry.split_once('#') {
        Some((file, function)) => (file, Some(function)),
        None => (entry, None),
    };

    file.ends_with(".rs") && function != Some("")
}
