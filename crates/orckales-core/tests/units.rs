//! A property runs as units: which units run, in which order, and what a
//! property, a history, and a setting must meet before a unit passes.

#![cfg(feature = "oracle")]

mod support;

use std::ffi::OsStr;
use std::sync::atomic::{AtomicU64, Ordering};

use orckales_core::evidence::{Outcome, Route};
use orckales_core::{
    Calibrated, Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, caught,
    run, violation,
};

use support::{
    RUNS_MULTIPLIER_ENV, SITE, doubling, doubling_property, failed, hosted, off_by_one, unit, units,
};

hosted!(correct, doubling(|x| x * 2));

#[test]
fn a_correct_property_passes_every_unit() {
    let units = units("correct", &[]);

    let names: Vec<&str> = units.iter().map(|unit| unit.unit.as_str()).collect();
    assert_eq!(
        names,
        [
            "fixed seed 1",
            "fixed seed 2",
            "constructed: zero",
            "fixed: seven",
            "random seed",
            "calibration: off by one",
            "determinism",
        ]
    );
    assert!(failed(&units).is_empty(), "{:?}", failed(&units));

    assert_eq!(unit(&units, "fixed seed 1").route, Route::FixedSeed);
    assert_eq!(unit(&units, "fixed seed 1").histories, 50);
    assert_eq!(unit(&units, "constructed: zero").histories, 5);
    assert_eq!(unit(&units, "constructed: zero").reach["zero"], 5);
    assert_eq!(unit(&units, "fixed: seven").work, 7);
}

#[test]
fn a_property_without_its_record_does_not_run() {
    let mut no_authority = doubling_property(|x| x * 2);
    no_authority.law.authority = " ";
    let mut no_owner = doubling_property(|x| x * 2);
    no_owner.owns = &[];
    let mut not_a_file = doubling_property(|x| x * 2);
    not_a_file.owns = &["double"];
    let mut unreached = doubling_property(|x| x * 2);
    unreached.histories = Histories::generated(0u32..1000)
        .fixed_seeds(&[1])
        .state("zero")
        .fixed("seven", 7, &[]);
    let mut no_fixed_seed = doubling_property(|x| x * 2);
    no_fixed_seed.histories = Histories::generated(0u32..1000).fixed("seven", 7, &[]);
    let mut loose_bound = doubling_property(|x| x * 2);
    loose_bound.work = Some(0.5);
    let unknown_history = doubling_property(|x| x * 2).calibrate_trace(
        "off by one",
        "doubles",
        HistoryRef::Fixed("eight"),
        |trace, _| trace.replace("result", 15),
    );

    let cases = [
        (off_by_one(no_authority), "`law.authority` is empty"),
        (off_by_one(no_owner), "`owns` is empty"),
        (
            off_by_one(not_a_file),
            "`owns` entry \"double\" is not a source file",
        ),
        (
            off_by_one(unreached),
            "no constructed history enters the declared state \"zero\"",
        ),
        (off_by_one(no_fixed_seed), "no fixed seed"),
        (
            off_by_one(loose_bound),
            "a work bound is a finite number of at least 1",
        ),
        (
            unknown_history,
            "selects Fixed(\"eight\"), which is not a history of this property",
        ),
    ];
    for (property, problem) in cases {
        let report = caught(|| run(property, SITE)).unwrap_err();

        assert!(report.contains("failed in 1 of 1 units"), "{report}");
        assert!(
            report.contains("failing: registration (no history)"),
            "{report}"
        );
        assert!(report.contains("failure: a framework error"), "{report}");
        assert!(report.contains(problem), "{report}");
    }
}

hosted!(constructed_outside_its_state, {
    let mut property = doubling_property(|x| x * 2);
    property.histories = Histories::generated(0u32..1000)
        .fixed_seeds(&[1])
        .state("zero")
        .constructed("zero", &["zero"], |_| 3)
        .fixed("seven", 7, &[]);

    off_by_one(property)
});

#[test]
fn a_constructed_history_must_enter_its_states() {
    let units = units("constructed_outside_its_state", &[]);
    let constructed = unit(&units, "constructed: zero");

    assert_eq!(constructed.outcome, Outcome::Reach);
    assert_eq!(constructed.history.as_deref(), Some("3"));
    assert!(
        constructed
            .detail
            .as_deref()
            .unwrap()
            .contains("did not enter \"zero\" on base 0")
    );
}

static CALLS: AtomicU64 = AtomicU64::new(0);

struct Counting;

impl Oracle for Counting {
    type History = u32;
    type Expected = ();

    fn model(&self, _history: &u32, _trace: &Trace) {}

    fn driver(&self, _history: &u32, observe: &mut Observer) {
        observe.observe("calls", CALLS.fetch_add(1, Ordering::SeqCst));
    }

    fn check(&self, _history: &u32, trace: &Trace, _expected: &()) -> Verdict {
        match trace.first("calls").and_then(|calls| calls.as_u64()) {
            Some(u64::MAX) => violation("calls", "counts", "the count is at its limit"),
            _ => Verdict::Pass,
        }
    }
}

hosted!(
    counting,
    Property {
        id: "counting",
        law: Law {
            statement: "nothing",
            authority: "the test",
            limits: "none",
        },
        owns: &["src/lib.rs"],
        oracle: Counting,
        histories: Histories::enumerated(vec![1, 2]),
        work: None,
    }
    .calibrate_trace(
        "at the limit",
        "counts",
        HistoryRef::Enumerated(0),
        |trace, _| trace.replace("calls", u64::MAX),
    )
);

#[test]
fn a_trace_that_changes_between_runs_fails_determinism() {
    let units = units("counting", &[]);
    let determinism = unit(&units, "determinism");

    assert_eq!(unit(&units, "enumerated").route, Route::Case);
    assert_eq!(determinism.outcome, Outcome::Framework);
    assert!(
        determinism
            .detail
            .as_deref()
            .unwrap()
            .contains("two different traces")
    );
}

fn enumerated(histories: Vec<u32>) -> Calibrated<support::Doubling> {
    let mut property = doubling_property(|x| x * 2);
    property.histories = Histories::enumerated(histories).state("zero");

    property.calibrate_trace(
        "off by one",
        "doubles",
        HistoryRef::Enumerated(1),
        |trace, _| trace.replace("result", 1),
    )
}

hosted!(enumerated_without_zero, enumerated(vec![1, 2, 3]));
hosted!(enumerated_with_zero, enumerated(vec![0, 1, 2, 3]));

#[test]
fn an_enumerated_source_must_enter_every_declared_state() {
    let missing = units("enumerated_without_zero", &[]);
    assert_eq!(unit(&missing, "enumerated").outcome, Outcome::Reach);

    let entered = units("enumerated_with_zero", &[]);
    assert!(failed(&entered).is_empty(), "{:?}", failed(&entered));
    assert_eq!(unit(&entered, "enumerated").histories, 4);
}

#[test]
fn the_runs_multiplier_lengthens_the_random_campaign_only() {
    let multiplied = |text: &str| units("correct", &[(RUNS_MULTIPLIER_ENV, OsStr::new(text))]);

    let longer = multiplied("3");
    assert!(failed(&longer).is_empty(), "{:?}", failed(&longer));
    assert_eq!(unit(&longer, "random seed").histories, 150);
    assert_eq!(unit(&longer, "fixed seed 1").histories, 50);

    for text in ["0", "-2", "1.5", "three", ""] {
        let refused = multiplied(text);

        assert_eq!(refused.len(), 1);
        assert_eq!(refused[0].unit, "registration");
        assert_eq!(refused[0].outcome, Outcome::Framework);
        assert_eq!(
            refused[0].detail.as_deref(),
            Some(
                format!(
                    "`ORCKALES_RUNS_MULTIPLIER` is \"{text}\"; it must be a whole number above zero"
                )
                .as_str()
            )
        );
    }
}
