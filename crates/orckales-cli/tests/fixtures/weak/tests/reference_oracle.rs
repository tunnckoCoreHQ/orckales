use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_weak::reference::width;

mod on_purpose {
    use orckales_core::Verdict;

    pub const PASS_WITHOUT_A_WIDTH: Verdict = Verdict::Pass;
}

struct ReferenceWidth;

impl Oracle for ReferenceWidth {
    type History = u64;
    type Expected = usize;

    fn model(&self, number: &u64, _trace: &Trace) -> usize {
        number.to_string().len()
    }

    fn driver(&self, number: &u64, observe: &mut Observer) {
        observe.observe("width", width(*number));
    }

    fn check(&self, _number: &u64, trace: &Trace, expected: &usize) -> Verdict {
        match trace.first("width") {
            Some(width) => differs("width", "width", width, expected),
            None => on_purpose::PASS_WITHOUT_A_WIDTH,
        }
    }
}

oracle_property!(
    reference_width,
    Property {
        id: "reference-width",
        law: Law {
            statement: "width(number) is the count of decimal digits of number",
            authority: "the doc comment of `width` in src/reference.rs",
            limits: "numbers below 100000",
        },
        owns: &["src/reference.rs"],
        oracle: ReferenceWidth,
        histories: Histories::generated(0u64..100_000).fixed_seeds(&[1]).fixed(
            "three digits",
            480,
            &[]
        ),
        work: None,
    }
    .calibrate_trace(
        "one digit more",
        "width",
        HistoryRef::Fixed("three digits"),
        |trace, _| { trace.replace("width", 4) }
    )
);
