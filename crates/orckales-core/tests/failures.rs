//! What a failing unit tells: the law, the minimal counterexample, the
//! replay command, and the report that `run` panics with.

#![cfg(feature = "oracle")]

mod support;

use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Site, Trace, Verdict, caught, run,
    violation,
};

use support::{SITE, doubling, doubling_property, hosted, off_by_one, unit, units};

hosted!(
    keeps_100_and_above,
    doubling(|x| if x >= 100 { x } else { x * 2 })
);

#[test]
fn a_violation_shrinks_to_the_minimal_history_and_names_its_replay() {
    let units = units("keeps_100_and_above", &[]);

    let fixed = unit(&units, "fixed seed 1");
    assert_eq!(fixed.outcome.law(), Some("doubles"));
    assert_eq!(fixed.checkpoint.as_deref(), Some("result"));
    assert_eq!(fixed.history.as_deref(), Some("100"));
    assert_eq!(
        fixed.replay.as_deref(),
        Some("cargo test -p pkg -- --exact oracles::doubling")
    );

    let random = unit(&units, "random seed");
    assert_eq!(random.history.as_deref(), Some("100"));
    assert_eq!(
        random.replay.as_deref(),
        Some("PROPTEST_RNG_SEED=11 cargo test -p pkg -- --exact oracles::doubling")
    );
}

const TWO_LAWS_SEEDS: [u64; 8] = [1, 2, 3, 4, 5, 6, 7, 8];

struct TwoLaws;

impl Oracle for TwoLaws {
    type History = u32;
    type Expected = ();

    fn model(&self, _history: &u32, _trace: &Trace) {}

    fn driver(&self, history: &u32, observe: &mut Observer) {
        observe.observe("number", history);
    }

    fn check(&self, _history: &u32, trace: &Trace, _expected: &()) -> Verdict {
        match trace
            .first("number")
            .and_then(|number| number.as_u64())
            .unwrap_or(0)
        {
            0 => Verdict::Pass,
            1..500 => violation("number", "small", "the number is small"),
            _ => violation("number", "big", "the number is big"),
        }
    }
}

hosted!(
    two_laws,
    Property {
        id: "two-laws",
        law: Law {
            statement: "only 0 is legal",
            authority: "the test",
            limits: "none",
        },
        owns: &["src/lib.rs"],
        oracle: TwoLaws,
        histories: Histories::generated(0u32..1000)
            .fixed_seeds(&TWO_LAWS_SEEDS)
            .fixed("zero", 0, &[]),
        work: None,
    }
    .calibrate_driver(
        "a big number",
        "big",
        HistoryRef::Fixed("zero"),
        |_, observe| observe.observe("number", 900),
    )
);

#[test]
fn shrinking_keeps_the_law_that_failed_first() {
    let units = units("two_laws", &[]);
    let minimal: Vec<(&str, &str)> = TWO_LAWS_SEEDS
        .iter()
        .map(|seed| unit(&units, &format!("fixed seed {seed}")))
        .map(|unit| {
            (
                unit.outcome.law().unwrap(),
                unit.history.as_deref().unwrap(),
            )
        })
        .collect();

    assert!(
        minimal
            .iter()
            .all(|pair| *pair == ("big", "500") || *pair == ("small", "1"))
    );
    assert!(minimal.contains(&("big", "500")), "{minimal:?}");
}

#[test]
fn run_panics_with_the_law_record_and_the_replay() {
    let panic = caught(|| {
        run(
            doubling(|x| if x >= 100 { x } else { x * 2 }),
            Site {
                package: "pkg",
                module: "oracles",
                test: "doubling",
                file: "nowhere.rs",
            },
        )
    })
    .unwrap_err();

    for line in [
        "oracle property \"doubling\" failed in",
        "statement: production(x) is x + x",
        "authority: the test suite of orckales-core",
        "limits: inputs below 1000",
        "failing: fixed seed 1 (fixed seed)",
        "failure: law \"doubles\"",
        "checkpoint: result",
        "observed: 100",
        "owed: 200",
        "counterexample: 100",
        "replay: cargo test -p pkg -- --exact doubling",
    ] {
        assert!(panic.contains(line), "no line \"{line}\" in:\n{panic}");
    }
}

#[test]
fn run_names_the_route_of_a_unit_that_runs_no_history() {
    let mut no_owner = doubling_property(|x| x * 2);
    no_owner.owns = &[];

    let panic = caught(|| run(off_by_one(no_owner), SITE)).unwrap_err();

    assert!(
        panic.contains("failing: registration (no history)"),
        "{panic}"
    );
}
