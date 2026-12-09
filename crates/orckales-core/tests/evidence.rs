//! The evidence protocol: the records of a run, the baseline file, and the
//! rules that the gap check reads from a record.

#![cfg(feature = "oracle")]

mod support;

use orckales_core::evidence::{self, Fnv1a, Outcome, Record, Route};
use orckales_core::serde_json;

use support::{doubling, hosted, records, unit, units};

hosted!(correct, doubling(|x| x * 2));

#[test]
fn a_run_writes_the_law_record_first() {
    let records = records("correct", &[]);

    let Record::Property(property) = &records[0] else {
        panic!("the first record is {:?}", records[0]);
    };
    assert_eq!(property.id, "doubling");
    assert_eq!(property.test, "oracles::doubling");
    assert_eq!(property.statement, "production(x) is x + x");
    assert_eq!(property.owns, ["src/lib.rs#double"]);
    assert_eq!(property.states, ["zero"]);

    let line = format!(
        "{}{}",
        evidence::MARKER,
        evidence::baseline_text(&records[..1])
    );
    assert_eq!(evidence::parse(&line).as_ref(), Some(&records[0]));
    assert_eq!(
        evidence::read(&format!("test x ... \n{line}\nok\n")),
        [records[0].clone()]
    );
}

#[test]
fn a_baseline_file_gives_back_its_records() {
    let records = records("correct", &[]);

    let text = evidence::baseline_text(&records);

    assert_eq!(text.lines().count(), records.len());
    assert!(!text.contains(evidence::MARKER));
    assert_eq!(evidence::baseline_records(&text), Ok(records));
    assert_eq!(evidence::baseline_records(""), Ok(Vec::new()));
}

#[test]
fn a_baseline_line_that_is_not_a_record_is_an_error_that_names_the_line() {
    let records = records("correct", &[]);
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
    let units = units("correct", &[]);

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
