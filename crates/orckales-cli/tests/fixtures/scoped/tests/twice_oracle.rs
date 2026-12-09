use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_scoped::steps::{steps, twice};

struct Twice;

impl Oracle for Twice {
    type History = u64;
    type Expected = u64;

    fn model(&self, number: &u64, _trace: &Trace) -> u64 {
        number + number
    }

    fn driver(&self, number: &u64, observe: &mut Observer) {
        let counted_by_code_this_oracle_does_not_own = steps(*number);

        observe.observe("twice", twice(counted_by_code_this_oracle_does_not_own));
    }

    fn check(&self, _number: &u64, trace: &Trace, expected: &u64) -> Verdict {
        differs("twice", "twice", trace.first("twice"), Some(expected))
    }
}

oracle_property!(
    twice_doubles,
    Property {
        id: "twice-doubles",
        law: Law {
            statement: "twice(number) is number + number",
            authority: "the doc comment of `twice` in src/steps.rs",
            limits: "numbers below 10",
        },
        owns: &["src/steps.rs#twice"],
        oracle: Twice,
        histories: Histories::generated(0u64..10)
            .fixed_seeds(&[1])
            .fixed("zero", 0, &[])
            .fixed("three", 3, &[]),
        work: None,
    }
    .calibrate_trace(
        "one more",
        "twice",
        HistoryRef::Fixed("three"),
        |trace, _| { trace.replace("twice", 7) }
    )
);
