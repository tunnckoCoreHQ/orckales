use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_scoped::steps::steps;

struct Steps;

impl Oracle for Steps {
    type History = u64;
    type Expected = u64;

    fn model(&self, number: &u64, _trace: &Trace) -> u64 {
        *number
    }

    fn driver(&self, number: &u64, observe: &mut Observer) {
        observe.observe("steps", steps(*number));
    }

    fn check(&self, _number: &u64, trace: &Trace, expected: &u64) -> Verdict {
        differs("steps", "steps", trace.first("steps"), Some(expected))
    }
}

oracle_property!(
    steps_count,
    Property {
        id: "steps-count",
        law: Law {
            statement: "steps(number) is number",
            authority: "the doc comment of `steps` in src/steps.rs",
            limits: "numbers below 10",
        },
        // `steps` calls `is_zero`, so this property answers for `is_zero` too.
        owns: &["src/steps.rs#steps"],
        oracle: Steps,
        histories: Histories::generated(0u64..10)
            .fixed_seeds(&[1])
            .fixed("zero", 0, &[])
            .fixed("three", 3, &[]),
        work: None,
    }
    .calibrate_trace(
        "one more",
        "steps",
        HistoryRef::Fixed("three"),
        |trace, _| { trace.replace("steps", 4) }
    )
);
