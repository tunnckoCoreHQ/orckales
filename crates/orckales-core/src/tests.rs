use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use proptest::prelude::*;
use proptest_state_machine::ReferenceStateMachine;
use serde_json::{Value, json};

use crate::evidence::{self, Fnv1a, Outcome, Record, Route, UnitRecord, WORK_BOUND};
use crate::run::{Settings, Site, execute};
use crate::{
    Calibrated, Histories, HistoryRef, Law, Observer, Oracle, Property, Sequence, Trace, Verdict,
    differs, float, sequences, violation, work,
};

const SITE: Site = Site {
    package: "pkg",
    module: "pkg::oracles",
    test: "doubling",
    file: "src/oracles.rs",
};

struct Doubling {
    production: fn(u32) -> u32,
}

impl Oracle for Doubling {
    type History = u32;
    type Expected = u32;

    fn model(&self, history: &u32, _trace: &Trace) -> u32 {
        history + history
    }

    fn driver(&self, history: &u32, observe: &mut Observer) {
        work::add(u64::from(*history));
        if *history == 0 {
            observe.reach("zero");
        }

        observe.observe("result", (self.production)(*history));
    }

    fn check(&self, _history: &u32, trace: &Trace, expected: &u32) -> Verdict {
        match trace.first("result") {
            Some(result) => differs("result", "doubles", result, expected),
            None => violation("result", "doubles", "no result was observed"),
        }
    }
}

fn doubling_histories() -> Histories<u32> {
    Histories::generated(0u32..1000)
        .runs(50)
        .fixed_seeds(&[1, 2])
        .state("zero")
        .constructed("zero", &["zero"], |_| 0)
        .fixed("seven", 7, &[])
}

fn doubling_property(production: fn(u32) -> u32) -> Property<Doubling> {
    Property {
        id: "doubling",
        law: Law {
            statement: "production(x) is x + x",
            authority: "the test suite of orckales-core",
            limits: "inputs below 1000",
        },
        owns: &["src/lib.rs#double"],
        oracle: Doubling { production },
        histories: doubling_histories(),
        work: None,
    }
}

fn doubling(production: fn(u32) -> u32) -> Calibrated<Doubling> {
    doubling_property(production).calibrate_trace(
        "off by one",
        "doubles",
        HistoryRef::Fixed("seven"),
        |trace, _| trace.replace("result", 15),
    )
}

fn settings() -> Settings {
    Settings {
        seed: Some(11),
        runs_multiplier: None,
        evidence: true,
        baseline: None,
    }
}

fn units<O: Oracle>(property: &Calibrated<O>, settings: &Settings) -> Vec<UnitRecord> {
    let mut units = Vec::new();
    execute(property, &SITE, settings, &mut |record| {
        if let Record::Unit(unit) = record {
            units.push(unit);
        }
    });

    units
}

fn unit<'a>(units: &'a [UnitRecord], name: &str) -> &'a UnitRecord {
    units
        .iter()
        .find(|unit| unit.unit == name)
        .unwrap_or_else(|| panic!("no unit \"{name}\""))
}

fn failed(units: &[UnitRecord]) -> Vec<&UnitRecord> {
    units
        .iter()
        .filter(|unit| unit.outcome != Outcome::Pass)
        .collect()
}

#[test]
fn a_correct_property_passes_every_unit() {
    let units = units(&doubling(|x| x * 2), &settings());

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
fn a_run_writes_the_law_record_first() {
    let mut records = Vec::new();
    execute(&doubling(|x| x * 2), &SITE, &settings(), &mut |record| {
        records.push(record)
    });

    let Record::Property(property) = &records[0] else {
        panic!("the first record is {:?}", records[0]);
    };
    assert_eq!(property.id, "doubling");
    assert_eq!(property.test, "oracles::doubling");
    assert_eq!(property.statement, "production(x) is x + x");
    assert_eq!(property.owns, ["src/lib.rs#double"]);
    assert_eq!(property.states, ["zero"]);

    let line = format!("{}{}", evidence::MARKER, evidence::json(&records[0]));
    assert_eq!(evidence::parse(&line).as_ref(), Some(&records[0]));
    assert_eq!(
        evidence::read(&format!("test x ... \n{line}\nok\n")),
        [records[0].clone()]
    );
}

#[test]
fn a_violation_shrinks_to_the_minimal_history_and_names_its_replay() {
    let units = units(&doubling(|x| if x >= 100 { x } else { x * 2 }), &settings());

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

#[test]
fn shrinking_keeps_the_law_that_failed_first() {
    let seeds = [1, 2, 3, 4, 5, 6, 7, 8];
    let property = Property {
        id: "two-laws",
        law: Law {
            statement: "only 0 is legal",
            authority: "the test",
            limits: "none",
        },
        owns: &["src/lib.rs"],
        oracle: TwoLaws,
        histories: Histories::generated(0u32..1000)
            .fixed_seeds(&seeds)
            .fixed("zero", 0, &[]),
        work: None,
    }
    .calibrate_driver(
        "a big number",
        "big",
        HistoryRef::Fixed("zero"),
        |_, observe| observe.observe("number", 900),
    );

    let units = units(&property, &settings());
    let minimal: Vec<(&str, &str)> = seeds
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
fn a_property_without_its_record_does_not_run() {
    let mut no_authority = doubling(|x| x * 2);
    no_authority.property.law.authority = " ";
    let mut no_owner = doubling(|x| x * 2);
    no_owner.property.owns = &[];
    let mut not_a_file = doubling(|x| x * 2);
    not_a_file.property.owns = &["double"];
    let mut unreached = doubling(|x| x * 2);
    unreached.property.histories = Histories::generated(0u32..1000)
        .fixed_seeds(&[1])
        .state("zero")
        .fixed("seven", 7, &[]);
    let mut no_fixed_seed = doubling(|x| x * 2);
    no_fixed_seed.property.histories = Histories::generated(0u32..1000).fixed("seven", 7, &[]);
    let mut loose_bound = doubling(|x| x * 2);
    loose_bound.property.work = Some(0.5);
    let unknown_history = doubling_property(|x| x * 2).calibrate_trace(
        "off by one",
        "doubles",
        HistoryRef::Fixed("eight"),
        |trace, _| trace.replace("result", 15),
    );

    let cases = [
        (no_authority, "`law.authority` is empty"),
        (no_owner, "`owns` is empty"),
        (not_a_file, "`owns` entry \"double\" is not a source file"),
        (
            unreached,
            "no constructed history enters the declared state \"zero\"",
        ),
        (no_fixed_seed, "no fixed seed"),
        (loose_bound, "a work bound is a finite number of at least 1"),
        (
            unknown_history,
            "selects Fixed(\"eight\"), which is not a history of this property",
        ),
    ];
    for (property, problem) in cases {
        let units = units(&property, &settings());

        assert_eq!(units.len(), 1);
        assert_eq!(units[0].unit, "registration");
        assert_eq!(units[0].route, Route::NoHistory);
        assert_eq!(units[0].outcome, Outcome::Framework);
        assert!(
            units[0].detail.as_deref().unwrap().contains(problem),
            "{:?}",
            units[0].detail
        );
    }
}

#[test]
fn a_constructed_history_must_enter_its_states() {
    let mut property = doubling(|x| x * 2);
    property.property.histories = Histories::generated(0u32..1000)
        .fixed_seeds(&[1])
        .state("zero")
        .constructed("zero", &["zero"], |_| 3)
        .fixed("seven", 7, &[]);

    let units = units(&property, &settings());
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
        let units = units(&property, &settings());
        let failed = failed(&units);

        assert_eq!(failed.len(), 1, "{failed:?}");
        assert_eq!(failed[0].outcome, Outcome::Calibration);
        assert!(
            failed[0].detail.as_deref().unwrap().contains(problem),
            "{:?}",
            failed[0].detail
        );
    }
}

#[test]
fn a_mutant_driver_calibrates_the_check() {
    let property = doubling_property(|x| x * 2)
        .calibrate_driver(
            "triples",
            "doubles",
            HistoryRef::Fixed("seven"),
            |history, observe| observe.observe("result", history.saturating_mul(3)),
        )
        .with_difference("differs from the owed value");

    let units = units(&property, &settings());

    assert!(failed(&units).is_empty(), "{:?}", failed(&units));
    assert_eq!(
        unit(&units, "calibration: triples").route,
        Route::Calibration
    );
}

struct Lenient;

impl Oracle for Lenient {
    type History = u32;
    type Expected = ();

    fn model(&self, _history: &u32, _trace: &Trace) {}

    fn driver(&self, history: &u32, observe: &mut Observer) {
        observe.observe("input", history);
        assert!(*history < 100, "production panicked at {history}");
    }

    fn check(&self, _history: &u32, trace: &Trace, _expected: &()) -> Verdict {
        match trace.first("input").and_then(|input| input.as_u64()) {
            Some(u64::MAX) => violation("input", "bounded", "the input is at its limit"),
            _ => Verdict::Pass,
        }
    }
}

#[test]
fn a_crash_is_a_driver_failure_unless_a_law_rejects_the_cut_trace() {
    let rejected = units(
        &doubling(|x| if x >= 100 { panic!("overflow") } else { x * 2 }),
        &settings(),
    );
    let campaign = unit(&rejected, "fixed seed 1");

    assert_eq!(campaign.outcome.law(), Some("doubles"));
    assert_eq!(campaign.history.as_deref(), Some("100"));

    let property = Property {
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
    );
    let crashed = units(&property, &settings());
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

#[test]
fn a_trace_that_changes_between_runs_fails_determinism() {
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
    let property = Property {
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
    );

    let units = units(&property, &settings());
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

#[test]
fn an_enumerated_source_must_enter_every_declared_state() {
    let enumerated = |histories: Vec<u32>| {
        let mut property = doubling_property(|x| x * 2);
        property.histories = Histories::enumerated(histories).state("zero");

        property.calibrate_trace(
            "off by one",
            "doubles",
            HistoryRef::Enumerated(1),
            |trace, _| trace.replace("result", 1),
        )
    };

    let missing = units(&enumerated(vec![1, 2, 3]), &settings());
    assert_eq!(unit(&missing, "enumerated").outcome, Outcome::Reach);

    let entered = units(&enumerated(vec![0, 1, 2, 3]), &settings());
    assert!(failed(&entered).is_empty(), "{:?}", failed(&entered));
    assert_eq!(unit(&entered, "enumerated").histories, 4);
}

fn records<O: Oracle>(property: &Calibrated<O>) -> Vec<Record> {
    let mut records = Vec::new();
    execute(property, &SITE, &settings(), &mut |record| {
        records.push(record)
    });

    records
}

fn baseline_file<O: Oracle>(directory: &tempfile::TempDir, property: &Calibrated<O>) -> PathBuf {
    let path = directory.path().join("baseline.jsonl");
    std::fs::write(&path, evidence::baseline_text(&records(property))).unwrap();

    path
}

#[test]
fn a_baseline_file_gives_back_its_records() {
    let records = records(&doubling(|x| x * 2));

    let text = evidence::baseline_text(&records);

    assert_eq!(text.lines().count(), records.len());
    assert!(!text.contains(evidence::MARKER));
    assert_eq!(evidence::baseline_records(&text), Ok(records));
    assert_eq!(evidence::baseline_records(""), Ok(Vec::new()));
}

#[test]
fn a_baseline_line_that_is_not_a_record_is_an_error_that_names_the_line() {
    let records = records(&doubling(|x| x * 2));
    let damaged = format!("{}\nnot a record", evidence::baseline_text(&records[..1]));

    let problem = evidence::baseline_records(&damaged).unwrap_err();

    assert!(problem.starts_with("line 2 is not a record: "), "{problem}");
}

const PASS_OF_PROTOCOL_1: &str = r#"{"kind":"unit","property":"cart-total","package":"orckales-calls","unit":"fixed: no price","route":"fixed history","outcome":"pass","law":null,"checkpoint":null,"detail":null,"history":null,"replay":null,"histories":1,"work":1,"trace":"5f2014687b00cace","reach":{}}"#;
const VIOLATION_OF_PROTOCOL_1: &str = r#"{"kind":"unit","property":"label-text","package":"orckales-weak","unit":"fixed: the first parcel","route":"fixed history","outcome":"violation","law":"label text","checkpoint":"label","detail":"the observed value differs from the owed value: observed \"parcel-1\", owed \"PARCEL-1\"","history":"1","replay":"cargo test -p orckales-weak -- --exact label_text","histories":1,"work":0,"trace":"763021be16fe9f07","reach":{}}"#;

#[test]
fn a_unit_record_keeps_the_fields_outcome_and_law_that_protocol_1_wrote() {
    let cases = [
        (PASS_OF_PROTOCOL_1, Outcome::Pass),
        (
            VIOLATION_OF_PROTOCOL_1,
            Outcome::Violation {
                law: "label text".to_string(),
            },
        ),
    ];

    for (line, outcome) in cases {
        let records = evidence::baseline_records(line).unwrap();
        let [Record::Unit(unit)] = records.as_slice() else {
            panic!("the line is one unit record: {records:?}");
        };

        assert_eq!(unit.outcome, outcome);
        assert_eq!(evidence::baseline_text(&records), line);
    }
}

#[test]
fn a_line_whose_outcome_and_law_disagree_is_not_a_record() {
    let a_violation_with_no_law =
        VIOLATION_OF_PROTOCOL_1.replace(r#""law":"label text""#, r#""law":null"#);
    let a_violation_without_the_field =
        VIOLATION_OF_PROTOCOL_1.replace(r#""law":"label text","#, "");
    let a_pass_with_a_law = PASS_OF_PROTOCOL_1.replace(r#""law":null"#, r#""law":"label text""#);
    let cases = [
        (a_violation_with_no_law, "a violation names no law"),
        (a_violation_without_the_field, "a violation names no law"),
        (a_pass_with_a_law, "only a violation names a law"),
    ];

    for (line, reason) in cases {
        let on_an_evidence_line = format!("{}{line}", evidence::MARKER);
        assert_eq!(evidence::parse(&on_an_evidence_line), None, "{line}");

        let problem = evidence::baseline_records(&line).unwrap_err();
        assert!(problem.contains(reason), "{problem}");
    }
}

#[test]
fn a_mutant_run_with_a_damaged_baseline_is_refused() {
    let directory = tempfile::tempdir().unwrap();
    let mut property = doubling(|x| x * 2);
    property.property.work = Some(1.5);
    let baseline = baseline_file(&directory, &property);
    let damaged = format!("{}\n{{", std::fs::read_to_string(&baseline).unwrap());
    std::fs::write(&baseline, damaged).unwrap();
    let mutant_run = Settings {
        seed: Some(11),
        runs_multiplier: None,
        evidence: true,
        baseline: Some(baseline),
    };

    let units = units(&property, &mutant_run);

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

#[test]
fn a_route_says_whether_a_failure_repeats_and_whether_its_units_judge_a_mutant() {
    let rules = [
        (Route::FixedSeed, "fixed seed", true, true),
        (Route::FixedHistory, "fixed history", true, true),
        (Route::Case, "case", true, true),
        (Route::RandomSeed, "random seed", false, true),
        (Route::Calibration, "calibration", true, false),
        (Route::NoHistory, "no history", true, false),
    ];

    for (route, name, replays, judges_mutants) in rules {
        assert_eq!(route.name(), name);
        assert_eq!(serde_json::to_value(route).unwrap(), name);
        assert_eq!(route.replays(), replays, "{name}");
        assert_eq!(route.judges_mutants(), judges_mutants, "{name}");
    }
}

fn fnv1a(writes: &[&[u8]]) -> u64 {
    let mut hash = Fnv1a::default();
    for bytes in writes {
        hash.write(bytes);
    }

    hash.finish()
}

#[test]
fn the_hash_is_fnv_1a_of_64_bits_over_every_write_in_order() {
    assert_eq!(fnv1a(&[]), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a(&[b"a"]), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a(&[b"foobar"]), 0x8594_4171_f739_67e8);

    assert_eq!(fnv1a(&[b"foo", b"bar"]), fnv1a(&[b"foobar"]));
    assert_ne!(fnv1a(&[b"bar", b"foo"]), fnv1a(&[b"foobar"]));
}

#[test]
fn a_trace_hash_keeps_its_value_between_releases() {
    let units = units(&doubling(|x| x * 2), &settings());

    assert_eq!(unit(&units, "fixed: seven").trace, "261b08642507ba86");
    assert_eq!(unit(&units, "constructed: zero").trace, "2dfd3a58f78cfa8d");
}

#[test]
fn an_owns_entry_is_a_file_and_an_optional_path_in_it() {
    assert_eq!(evidence::owns_entry("src/slug.rs"), ("src/slug.rs", None));
    assert_eq!(
        evidence::owns_entry("src/memo.rs#Memo::get"),
        ("src/memo.rs", Some("Memo::get"))
    );
    assert_eq!(
        evidence::owns_entry("src/a.rs#b#c"),
        ("src/a.rs", Some("b#c"))
    );
    assert_eq!(evidence::owns_entry("src/a.rs#"), ("src/a.rs", Some("")));
}

#[test]
fn a_mutant_that_only_does_more_work_fails_under_the_work_bound() {
    let directory = tempfile::tempdir().unwrap();
    let mut property = doubling(|x| x * 2);
    property.property.work = Some(1.5);
    let baseline = baseline_file(&directory, &property);
    let mutant_run = Settings {
        seed: Some(11),
        runs_multiplier: None,
        evidence: true,
        baseline: Some(baseline),
    };

    let same = units(&property, &mutant_run);
    assert!(failed(&same).is_empty(), "{:?}", failed(&same));
    assert!(same.iter().all(|unit| unit.route != Route::Calibration));

    property.property.oracle = Doubling {
        production: |x| {
            work::add(u64::from(x));
            x * 2
        },
    };
    let slower = units(&property, &mutant_run);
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
fn a_work_bound_over_histories_that_count_no_work_is_refused() {
    let property = Property {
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
    );

    let units = units(&property, &settings());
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

struct StackCalls;

#[derive(Clone, Debug, PartialEq)]
enum Call {
    Push(u8),
    Pop,
}

impl ReferenceStateMachine for StackCalls {
    type State = usize;
    type Transition = Call;

    fn init_state() -> BoxedStrategy<usize> {
        Just(0).boxed()
    }

    fn transitions(depth: &usize) -> BoxedStrategy<Call> {
        if *depth == 0 {
            return any::<u8>().prop_map(Call::Push).boxed();
        }

        prop_oneof![any::<u8>().prop_map(Call::Push), Just(Call::Pop)].boxed()
    }

    fn apply(depth: usize, call: &Call) -> usize {
        match call {
            Call::Push(_) => depth + 1,
            Call::Pop => depth - 1,
        }
    }

    fn preconditions(depth: &usize, call: &Call) -> bool {
        *call != Call::Pop || *depth > 0
    }
}

struct StackOrder {
    broken: bool,
}

impl Oracle for StackOrder {
    type History = Sequence<StackCalls>;
    type Expected = Vec<u8>;

    fn model(&self, history: &Self::History, _trace: &Trace) -> Vec<u8> {
        let mut stack = Vec::new();
        let mut popped = Vec::new();
        for call in history.transitions() {
            match call {
                Call::Push(number) => stack.push(*number),
                Call::Pop => popped.extend(stack.pop()),
            }
        }

        popped
    }

    fn driver(&self, history: &Self::History, observe: &mut Observer) {
        let mut stack: Vec<u8> = Vec::new();
        for call in history.steps() {
            match call {
                Call::Push(number) => stack.push(*number),
                Call::Pop if self.broken && stack.len() >= 3 => {
                    observe.observe("pop", stack.remove(0));
                }
                Call::Pop => observe.observe("pop", stack.pop()),
            }
        }
    }

    fn check(&self, _history: &Self::History, trace: &Trace, expected: &Vec<u8>) -> Verdict {
        differs("pop", "last in, first out", trace.at("pop"), expected)
    }
}

fn stack_order(broken: bool) -> Calibrated<StackOrder> {
    Property {
        id: "stack-order",
        law: Law {
            statement: "pop returns the number pushed last",
            authority: "the test suite of orckales-core",
            limits: "sequences of at most 20 calls",
        },
        owns: &["src/stack.rs#Stack"],
        oracle: StackOrder { broken },
        histories: Histories::generated(sequences::<StackCalls>(1..20))
            .fixed_seeds(&[1])
            .fixed(
                "push then pop",
                Sequence::new(0, vec![Call::Push(4), Call::Pop]),
                &[],
            ),
        work: None,
    }
    .calibrate_trace(
        "another number",
        "last in, first out",
        HistoryRef::Fixed("push then pop"),
        |trace, history| trace.replace("pop", history.transitions().len()),
    )
}

#[test]
fn a_call_sequence_shrinks_to_the_shortest_legal_failure() {
    let correct = units(&stack_order(false), &settings());
    assert!(failed(&correct).is_empty(), "{:?}", failed(&correct));

    let broken = units(&stack_order(true), &settings());
    let campaign = unit(&broken, "fixed seed 1");

    assert_eq!(campaign.outcome.law(), Some("last in, first out"));

    let history = campaign.history.as_deref().unwrap();
    assert_eq!(history.matches("Push").count(), 3, "{history}");
    assert_eq!(history.matches("Pop").count(), 1, "{history}");
}

#[test]
fn run_panics_with_the_law_record_and_the_replay() {
    let panic = crate::caught(|| {
        crate::run(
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
    let mut no_owner = doubling(|x| x * 2);
    no_owner.property.owns = &[];

    let panic = crate::caught(|| crate::run(no_owner, SITE)).unwrap_err();

    assert!(
        panic.contains("failing: registration (no history)"),
        "{panic}"
    );
}

#[test]
fn a_mutant_run_over_a_failing_call_sequence_reports_the_law() {
    let directory = tempfile::tempdir().unwrap();
    let baseline = baseline_file(&directory, &stack_order(false));
    let mutant_run = Settings {
        seed: Some(11),
        runs_multiplier: None,
        evidence: true,
        baseline: Some(baseline),
    };

    let broken = units(&stack_order(true), &mutant_run);

    for campaign in ["fixed seed 1", "random seed"] {
        let campaign = unit(&broken, campaign);
        assert_eq!(
            campaign.outcome.law(),
            Some("last in, first out"),
            "{campaign:?}"
        );
    }
}

#[test]
fn a_float_is_compared_by_its_bit_pattern() {
    let passes = |actual: Value, expected: Value| {
        differs("number", "exact", actual, expected) == Verdict::Pass
    };

    assert!(passes(float(f64::NAN), float(-f64::NAN)));
    assert!(passes(float(f64::INFINITY), float(f64::INFINITY)));
    assert!(passes(float(-0.0), float(-0.0)));
    assert!(passes(json!({ "sum": [-0.0] }), json!({ "sum": [-0.0] })));

    assert!(!passes(float(0.0), float(-0.0)));
    assert!(!passes(json!({ "sum": [0.0] }), json!({ "sum": [-0.0] })));
    assert!(!passes(float(f64::NAN), Value::Null));
    assert!(!passes(float(f64::NAN), float(f64::INFINITY)));
    assert!(!passes(float(f64::INFINITY), float(f64::NEG_INFINITY)));
    assert!(!passes(json!(1), json!(1.0)));

    let trace = |zero: f64| {
        let mut observer = Observer::default();
        observer.observe("zero", zero);

        observer.into_trace()
    };
    assert_eq!(trace(-0.0), trace(-0.0));
    assert_ne!(trace(0.0), trace(-0.0));
}

#[test]
fn a_type_derives_serialize_through_the_export() {
    #[derive(crate::serde::Serialize)]
    #[serde(crate = "crate::serde")]
    struct Seen {
        key: u8,
        loaded: bool,
    }
    let seen = Seen {
        key: 4,
        loaded: true,
    };

    assert_eq!(
        differs("seen", "exact", seen, json!({ "key": 4, "loaded": true })),
        Verdict::Pass
    );
}

#[test]
fn a_sequence_written_by_hand_owes_the_preconditions_of_its_grammar() {
    let mut property = stack_order(false);
    property.property.histories = Histories::generated(sequences::<StackCalls>(1..20))
        .fixed_seeds(&[1])
        .constructed("pop first", &[], |_| Sequence::new(0, vec![Call::Pop]))
        .fixed(
            "push then pop",
            Sequence::new(0, vec![Call::Push(4), Call::Pop]),
            &[],
        )
        .fixed(
            "pop twice",
            Sequence::new(0, vec![Call::Push(4), Call::Pop, Call::Pop]),
            &[],
        );

    let units = units(&property, &settings());
    let failed = failed(&units);

    // The forbidden call reaches neither the driver nor the model, so no law
    // judges it, and the legal history after it still passes.
    let names: Vec<&str> = failed.iter().map(|unit| unit.unit.as_str()).collect();
    assert_eq!(names, ["constructed: pop first", "fixed: pop twice"]);
    assert!(failed.iter().all(|unit| unit.outcome == Outcome::Framework));
    assert!(
        failed[1]
            .detail
            .as_deref()
            .unwrap()
            .contains("transition 3 of 3, Pop, is not legal in the state 0"),
        "{:?}",
        failed[1].detail
    );
}

#[test]
fn the_runs_multiplier_lengthens_the_random_campaign_only() {
    let multiplied = |text: &str| Settings {
        runs_multiplier: Some(text.to_string()),
        ..settings()
    };

    let longer = units(&doubling(|x| x * 2), &multiplied("3"));
    assert!(failed(&longer).is_empty(), "{:?}", failed(&longer));
    assert_eq!(unit(&longer, "random seed").histories, 150);
    assert_eq!(unit(&longer, "fixed seed 1").histories, 50);

    for text in ["0", "-2", "1.5", "three", ""] {
        let refused = units(&doubling(|x| x * 2), &multiplied(text));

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
