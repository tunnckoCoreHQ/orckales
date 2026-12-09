//! The work bound of a mutant run, and the baseline file that it needs.

#![cfg(feature = "oracle")]

mod support;

use orckales_core::evidence::{Outcome, Route, WORK_BOUND};
use orckales_core::{Calibrated, Histories, HistoryRef, Law, Property, work};

use support::{
    Doubling, Lenient, baseline_file, doubling_property, failed, hosted, mutant_units, off_by_one,
    unit, units,
};

fn with_work_bound(production: fn(u32) -> u32) -> Calibrated<Doubling> {
    let mut property = doubling_property(production);
    property.work = Some(1.5);

    off_by_one(property)
}

hosted!(bounded, with_work_bound(|x| x * 2));
hosted!(
    bounded_with_more_work,
    with_work_bound(|x| {
        work::add(u64::from(x));
        x * 2
    })
);

#[test]
fn a_mutant_that_only_does_more_work_fails_under_the_work_bound() {
    let directory = tempfile::tempdir().unwrap();
    let baseline = baseline_file(&directory, "bounded");

    let same = mutant_units("bounded", &baseline);
    assert!(failed(&same).is_empty(), "{:?}", failed(&same));
    assert!(same.iter().all(|unit| unit.route != Route::Calibration));

    let slower = mutant_units("bounded_with_more_work", &baseline);
    let campaign = unit(&slower, "fixed seed 1");

    assert_eq!(campaign.outcome.law(), Some(WORK_BOUND));
    assert_eq!(campaign.checkpoint.as_deref(), Some("work"));
    assert_eq!(
        unit(&slower, "fixed: seven").outcome.law(),
        Some(WORK_BOUND)
    );
    assert_eq!(unit(&slower, "constructed: zero").outcome, Outcome::Pass);
}

#[test]
fn a_mutant_run_with_a_damaged_baseline_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    let baseline = baseline_file(&directory, "bounded");
    let damaged = format!("{}\n{{", std::fs::read_to_string(&baseline).unwrap());
    std::fs::write(&baseline, damaged).unwrap();

    let units = mutant_units("bounded", &baseline);

    let [refusal] = units.as_slice() else {
        panic!("one unit refuses the run: {units:?}");
    };
    assert_eq!(refusal.unit, "registration");
    assert_eq!(refusal.route, Route::NoHistory);
    assert_eq!(refusal.outcome, Outcome::Framework);
    let detail = refusal.detail.as_deref().unwrap();
    assert!(detail.contains("cannot read the baseline"), "{detail}");
    assert!(detail.contains("is not a record"), "{detail}");
}

hosted!(
    bound_over_no_work,
    Property {
        id: "no-work",
        law: Law {
            statement: "nothing",
            authority: "the test",
            limits: "none",
        },
        owns: &["src/lib.rs"],
        oracle: Lenient,
        histories: Histories::enumerated(vec![1]),
        work: Some(1.0),
    }
    .calibrate_trace(
        "at the limit",
        "bounded",
        HistoryRef::Enumerated(0),
        |trace, _| trace.replace("input", u64::MAX),
    )
);

#[test]
fn a_work_bound_over_histories_that_count_no_work_is_refused() {
    let units = units("bound_over_no_work", &[]);
    let bound = unit(&units, "work bound");

    assert_eq!(bound.route, Route::NoHistory);
    assert_eq!(bound.outcome, Outcome::Framework);
    assert!(
        bound
            .detail
            .as_deref()
            .unwrap()
            .contains("no history counted any work")
    );
}
