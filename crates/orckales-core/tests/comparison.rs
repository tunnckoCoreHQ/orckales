//! How `differs` and a trace compare values.

#![cfg(feature = "oracle")]

use orckales_core::serde_json::{Value, json};
use orckales_core::{Observation, Trace, Verdict, differs, float};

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
        Trace::new(vec![Observation {
            checkpoint: "zero".to_string(),
            value: json!(zero),
        }])
    };
    assert_eq!(trace(-0.0), trace(-0.0));
    assert_ne!(trace(0.0), trace(-0.0));
}

#[test]
fn a_type_derives_serialize_through_the_export() {
    #[derive(orckales_core::serde::Serialize)]
    #[serde(crate = "orckales_core::serde")]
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
