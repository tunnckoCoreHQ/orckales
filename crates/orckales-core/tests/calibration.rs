//! A calibration passes only when the named law rejects the wrong answer.

#![cfg(feature = "oracle")]

mod support;

use orckales_core::evidence::Route;
use orckales_core::{HistoryRef, Trace, caught, run};

use support::{SITE, doubling_property, failed, hosted, unit, units};

#[test]
fn a_calibration_fails_when_the_check_does_not_reject_the_wrong_answer() {
    let seven = HistoryRef::Fixed("seven");
    let accepted = doubling_property(|x| x * 2).calibrate_trace(
        "the same result twice",
        "doubles",
        seven,
        |trace, _| {
            let mut observations = trace.observations().to_vec();
            observations.push(observations[0].clone());

            Some(Trace::new(observations))
        },
    );
    let other_law =
        doubling_property(|x| x * 2).calibrate_trace("off by one", "halves", seven, |trace, _| {
            trace.replace("result", 15)
        });
    let not_applied = doubling_property(|x| x * 2).calibrate_trace(
        "no such checkpoint",
        "doubles",
        seven,
        |trace, _| trace.replace("nothing", 15),
    );
    let crashed =
        doubling_property(|x| x * 2).calibrate_driver("a crash", "doubles", seven, |_, _| {
            panic!("the mutant driver crashed")
        });
    let other_reason = doubling_property(|x| x * 2)
        .calibrate_trace("off by one", "doubles", seven, |trace, _| {
            trace.replace("result", 15)
        })
        .with_difference("no result was observed");

    let cases = [
        (accepted, "the check accepted the wrong answer"),
        (
            other_law,
            "law \"halves\" must reject the wrong answer, but it failed with law \"doubles\"",
        ),
        (not_applied, "the corruption did not apply"),
        (
            crashed,
            "the mutant driver panicked, and a crash is not a rejection",
        ),
        (other_reason, "does not contain \"no result was observed\""),
    ];
    for (property, problem) in cases {
        let report = caught(|| run(property, SITE)).unwrap_err();

        assert!(report.contains("failed in 1 of 7 units"), "{report}");
        assert!(
            report.contains("failure: a calibration failure"),
            "{report}"
        );
        assert!(report.contains(problem), "{report}");
    }
}

hosted!(
    triples,
    doubling_property(|x| x * 2)
        .calibrate_driver(
            "triples",
            "doubles",
            HistoryRef::Fixed("seven"),
            |history, observe| observe.observe("result", history.saturating_mul(3)),
        )
        .with_difference("differs from the owed value")
);

#[test]
fn a_mutant_driver_calibrates_the_check() {
    let units = units("triples", &[]);

    assert!(failed(&units).is_empty(), "{:?}", failed(&units));
    assert_eq!(
        unit(&units, "calibration: triples").route,
        Route::Calibration
    );
}
