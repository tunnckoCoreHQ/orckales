//! Which failure a history gets when more than one applies.

#![cfg(feature = "oracle")]

mod support;

use orckales_core::evidence::{Outcome, UnitRecord};
use orckales_core::proptest::strategy::Just;
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, violation,
};

use support::{Lenient, doubling, hosted, unit, units};

hosted!(
    panics_from_100,
    doubling(|x| if x >= 100 { panic!("overflow") } else { x * 2 })
);

hosted!(
    lenient,
    Property {
        id: "lenient",
        law: Law {
            statement: "nothing",
            authority: "the test",
            limits: "none",
        },
        owns: &["src/lib.rs"],
        oracle: Lenient,
        histories: Histories::generated(0u32..1000)
            .fixed_seeds(&[1])
            .fixed("one", 1, &[]),
        work: None,
    }
    .calibrate_trace(
        "at the limit",
        "bounded",
        HistoryRef::Fixed("one"),
        |trace, _| trace.replace("input", u64::MAX),
    )
);

#[test]
fn a_crash_is_a_driver_failure_unless_a_law_rejects_the_cut_trace() {
    let rejected = units("panics_from_100", &[]);
    let campaign = unit(&rejected, "fixed seed 1");

    assert_eq!(campaign.outcome.law(), Some("doubles"));
    assert_eq!(campaign.history.as_deref(), Some("100"));

    let crashed = units("lenient", &[]);
    let campaign = unit(&crashed, "fixed seed 1");

    assert_eq!(campaign.outcome, Outcome::Driver);
    assert_eq!(campaign.history.as_deref(), Some("100"));
    assert!(
        campaign
            .detail
            .as_deref()
            .unwrap()
            .contains("production panicked at 100")
    );
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    DriverCrash,
    ModelCrash,
    LawRejects,
    UndeclaredState,
}

type Faults = &'static [Fault];

const NO_FAULT: Faults = &[];

/// Each set of faults that a test of this file asks about. The property
/// `faulty` runs each one as the fixed history of that name.
const FAULTS: [Faults; 13] = [
    NO_FAULT,
    &[Fault::LawRejects],
    &[Fault::LawRejects, Fault::DriverCrash],
    &[Fault::LawRejects, Fault::UndeclaredState],
    &[
        Fault::LawRejects,
        Fault::DriverCrash,
        Fault::UndeclaredState,
    ],
    &[Fault::DriverCrash],
    &[Fault::DriverCrash, Fault::UndeclaredState],
    &[Fault::ModelCrash],
    &[Fault::ModelCrash, Fault::LawRejects],
    &[Fault::ModelCrash, Fault::UndeclaredState],
    &[Fault::ModelCrash, Fault::DriverCrash],
    &[
        Fault::ModelCrash,
        Fault::DriverCrash,
        Fault::LawRejects,
        Fault::UndeclaredState,
    ],
    &[Fault::UndeclaredState],
];

struct Faulty;

impl Oracle for Faulty {
    type History = Faults;
    type Expected = ();

    fn model(&self, history: &Faults, _trace: &Trace) {
        assert!(!history.contains(&Fault::ModelCrash), "the model crashed");
    }

    fn driver(&self, history: &Faults, observe: &mut Observer) {
        observe.observe("rejected", history.contains(&Fault::LawRejects));
        if history.contains(&Fault::UndeclaredState) {
            observe.reach("undeclared");
        }

        assert!(!history.contains(&Fault::DriverCrash), "the driver crashed");
    }

    fn check(&self, _history: &Faults, trace: &Trace, _expected: &()) -> Verdict {
        match trace
            .first("rejected")
            .and_then(|rejected| rejected.as_bool())
        {
            Some(true) => violation("rejected", "the law", "the law rejects the history"),
            _ => Verdict::Pass,
        }
    }
}

fn name(faults: Faults) -> String {
    format!("{faults:?}")
}

hosted!(faulty, {
    let mut histories = Histories::generated(Just(NO_FAULT)).fixed_seeds(&[1]);
    for faults in FAULTS {
        histories = histories.fixed(&name(faults), faults, &[]);
    }

    Property {
        id: "faulty",
        law: Law {
            statement: "no history is rejected",
            authority: "the test",
            limits: "none",
        },
        owns: &["src/lib.rs"],
        oracle: Faulty,
        histories,
        work: None,
    }
    .calibrate_trace(
        "a rejected history",
        "the law",
        HistoryRef::Fixed("[]"),
        |trace, _| trace.replace("rejected", true),
    )
});

fn failure(units: &[UnitRecord], faults: Faults) -> Outcome {
    unit(units, &format!("fixed: {}", name(faults)))
        .outcome
        .clone()
}

fn the_law() -> Outcome {
    Outcome::Violation {
        law: "the law".to_string(),
    }
}

#[test]
fn a_history_with_no_fault_passes() {
    let units = units("faulty", &[]);

    assert_eq!(failure(&units, NO_FAULT), Outcome::Pass);
}

#[test]
fn the_verdict_of_a_law_comes_before_a_driver_crash_and_a_reach_failure() {
    let units = units("faulty", &[]);

    assert_eq!(failure(&units, &[Fault::LawRejects]), the_law());
    assert_eq!(
        failure(&units, &[Fault::LawRejects, Fault::DriverCrash]),
        the_law()
    );
    assert_eq!(
        failure(&units, &[Fault::LawRejects, Fault::UndeclaredState]),
        the_law()
    );
    assert_eq!(
        failure(
            &units,
            &[
                Fault::LawRejects,
                Fault::DriverCrash,
                Fault::UndeclaredState
            ]
        ),
        the_law()
    );
}

#[test]
fn a_driver_crash_comes_before_a_reach_failure() {
    let units = units("faulty", &[]);

    assert_eq!(failure(&units, &[Fault::DriverCrash]), Outcome::Driver);
    assert_eq!(
        failure(&units, &[Fault::DriverCrash, Fault::UndeclaredState]),
        Outcome::Driver
    );
}

#[test]
fn a_model_crash_comes_before_the_verdict_of_a_law_and_a_reach_failure() {
    let units = units("faulty", &[]);

    assert_eq!(failure(&units, &[Fault::ModelCrash]), Outcome::Model);
    assert_eq!(
        failure(&units, &[Fault::ModelCrash, Fault::LawRejects]),
        Outcome::Model
    );
    assert_eq!(
        failure(&units, &[Fault::ModelCrash, Fault::UndeclaredState]),
        Outcome::Model
    );
}

#[test]
fn a_model_crash_after_a_driver_crash_is_a_driver_crash() {
    let units = units("faulty", &[]);

    assert_eq!(
        failure(&units, &[Fault::ModelCrash, Fault::DriverCrash]),
        Outcome::Driver
    );
    assert_eq!(
        failure(
            &units,
            &[
                Fault::ModelCrash,
                Fault::DriverCrash,
                Fault::LawRejects,
                Fault::UndeclaredState
            ]
        ),
        Outcome::Driver
    );
}

#[test]
fn a_state_that_is_not_declared_is_a_reach_failure() {
    let units = units("faulty", &[]);

    assert_eq!(failure(&units, &[Fault::UndeclaredState]), Outcome::Reach);
}
