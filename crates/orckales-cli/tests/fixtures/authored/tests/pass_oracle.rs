use orckales_authored::fare::CAP;
use orckales_authored::pass::pass;
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};

struct PassPrice;

impl Oracle for PassPrice {
    type History = u64;
    type Expected = u64;

    // Wrong on purpose: production counts three rides for a day, so this
    // property fails with no mutant active, and it judges no mutant.
    fn model(&self, days: &u64, _trace: &Trace) -> u64 {
        days * CAP * 4
    }

    fn driver(&self, days: &u64, observe: &mut Observer) {
        observe.observe("pass", pass(*days));
    }

    fn check(&self, _days: &u64, trace: &Trace, expected: &u64) -> Verdict {
        differs("pass", "pass price", trace.first("pass"), Some(expected))
    }
}

oracle_property!(
    pass_price,
    Property {
        id: "pass-price",
        law: Law {
            statement: "pass(days) is four times CAP for each day",
            authority: "the doc comment of `pass` in src/pass.rs",
            limits: "passes for fewer than 30 days",
        },
        owns: &["src/pass.rs"],
        oracle: PassPrice,
        histories: Histories::generated(1u64..30)
            .fixed_seeds(&[1])
            .fixed("a day", 1, &[]),
        work: None,
    }
    .calibrate_trace(
        "a free pass",
        "pass price",
        HistoryRef::Fixed("a day"),
        |trace, _| { trace.replace("pass", 0) }
    )
);
