use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_scoped::zero::is_zero;

struct Zero;

impl Oracle for Zero {
    type History = u64;
    type Expected = bool;

    fn model(&self, number: &u64, _trace: &Trace) -> bool {
        *number < 1
    }

    fn driver(&self, number: &u64, observe: &mut Observer) {
        observe.observe("zero", is_zero(*number));
    }

    fn check(&self, _number: &u64, trace: &Trace, expected: &bool) -> Verdict {
        differs("zero", "zero", trace.first("zero"), Some(expected))
    }
}

oracle_property!(
    zero_is_zero,
    Property {
        id: "zero-is-zero",
        law: Law {
            statement: "is_zero(number) is true for 0 only",
            authority: "the doc comment of `is_zero` in src/zero.rs",
            limits: "numbers below 10",
        },
        owns: &["src/zero.rs"],
        oracle: Zero,
        histories: Histories::generated(0u64..10)
            .fixed_seeds(&[1])
            .fixed("zero", 0, &[])
            .fixed("one", 1, &[]),
        work: None,
    }
    .calibrate_trace("not zero", "zero", HistoryRef::Fixed("zero"), |trace, _| {
        trace.replace("zero", false)
    })
);
