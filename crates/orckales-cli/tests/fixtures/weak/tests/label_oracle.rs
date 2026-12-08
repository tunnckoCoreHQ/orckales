use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_weak::label::label;

struct LabelText;

impl Oracle for LabelText {
    type History = u64;
    type Expected = String;

    // Wrong on purpose: production writes the word in lower case, so this
    // property fails with no mutant active, and it judges no mutant.
    fn model(&self, id: &u64, _trace: &Trace) -> String {
        format!("PARCEL-{id}")
    }

    fn driver(&self, id: &u64, observe: &mut Observer) {
        observe.observe("label", label(*id));
    }

    fn check(&self, _id: &u64, trace: &Trace, expected: &String) -> Verdict {
        differs("label", "label text", trace.first("label"), Some(expected))
    }
}

oracle_property!(
    label_text,
    Property {
        id: "label-text",
        law: Law {
            statement: "label(id) is PARCEL- and the id",
            authority: "the doc comment of `label` in src/label.rs",
            limits: "ids below 1000",
        },
        owns: &["src/label.rs"],
        oracle: LabelText,
        histories: Histories::generated(0u64..1000).fixed_seeds(&[1]).fixed(
            "the first parcel",
            1,
            &[]
        ),
        work: None,
    }
    .calibrate_trace(
        "no label",
        "label text",
        HistoryRef::Fixed("the first parcel"),
        |trace, _| { trace.replace("label", "") }
    )
);

// Wrong on purpose: an oracle file holds properties only, and `cargo orckales
// lint` must reject this test.
#[test]
fn a_plain_test_in_an_oracle_file() {
    assert_eq!(label(7), "parcel-7");
}
