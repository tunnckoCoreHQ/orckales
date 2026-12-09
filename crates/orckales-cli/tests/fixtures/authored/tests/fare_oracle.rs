use orckales_authored::fare::{BASE, CAP, STEP, capped, fare};
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};

struct Fare;

impl Oracle for Fare {
    type History = u64;
    type Expected = u64;

    fn model(&self, stops: &u64, _trace: &Trace) -> u64 {
        let mut cents = BASE;
        for _ in 1..*stops {
            cents += STEP;
        }

        if cents > CAP { CAP } else { cents }
    }

    fn driver(&self, stops: &u64, observe: &mut Observer) {
        observe.observe("fare", fare(*stops));
    }

    fn check(&self, _stops: &u64, trace: &Trace, expected: &u64) -> Verdict {
        differs("fare", "fare", trace.first("fare"), Some(expected))
    }
}

oracle_property!(
    fare_of_ride,
    Property {
        id: "fare-of-ride",
        law: Law {
            statement: "fare(stops) is BASE, plus STEP for each stop after the first, and at most CAP",
            authority: "the doc comment of `fare` in src/fare.rs",
            limits: "rides of fewer than 40 stops",
        },
        // One function. The check follows its call to `capped`.
        owns: &["src/fare.rs#fare"],
        oracle: Fare,
        histories: Histories::generated(0u64..40)
            .fixed_seeds(&[1])
            .fixed("no stop", 0, &[])
            .fixed("a long ride", 30, &[]),
        work: None,
    }
    .calibrate_trace(
        "a free ride",
        "fare",
        HistoryRef::Fixed("a long ride"),
        |trace, _| { trace.replace("fare", 0) }
    )
);

struct Cap;

impl Oracle for Cap {
    type History = u64;
    type Expected = u64;

    fn model(&self, cents: &u64, _trace: &Trace) -> u64 {
        if *cents > CAP { CAP } else { *cents }
    }

    fn driver(&self, cents: &u64, observe: &mut Observer) {
        observe.observe("capped", capped(*cents));
    }

    fn check(&self, _cents: &u64, trace: &Trace, expected: &u64) -> Verdict {
        differs("capped", "cap", trace.first("capped"), Some(expected))
    }
}

oracle_property!(
    cap_holds,
    Property {
        id: "cap-holds",
        law: Law {
            statement: "capped(cents) is cents, and at most CAP",
            authority: "the doc comment of `capped` in src/fare.rs",
            limits: "amounts below 1000 cents",
        },
        owns: &["src/fare.rs#capped"],
        oracle: Cap,
        histories: Histories::generated(0u64..1000).fixed_seeds(&[1]).fixed(
            "above the cap",
            900,
            &[]
        ),
        work: None,
    }
    .calibrate_trace(
        "no cap",
        "cap",
        HistoryRef::Fixed("above the cap"),
        |trace, _| { trace.replace("capped", 900) }
    )
);
