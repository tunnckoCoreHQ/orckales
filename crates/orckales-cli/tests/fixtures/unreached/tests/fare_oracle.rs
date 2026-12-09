use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_unreached::fare::{DAY, FLAT, LONG, SHORT, STEP, fare};

struct Fare;

impl Oracle for Fare {
    type History = u64;
    type Expected = u64;

    fn model(&self, stops: &u64, _trace: &Trace) -> u64 {
        if *stops > LONG {
            return DAY / 2;
        }

        FLAT + STEP * stops.saturating_sub(SHORT)
    }

    fn driver(&self, stops: &u64, observe: &mut Observer) {
        observe.observe("fare", fare(*stops));
    }

    fn check(&self, _stops: &u64, trace: &Trace, expected: &u64) -> Verdict {
        differs("fare", "fare", trace.first("fare"), Some(expected))
    }
}

// Two properties answer for `fare`. Weak on purpose: no history of either
// is a long ride, so no history reaches the fare of a long ride.

oracle_property!(
    short_fare,
    Property {
        id: "short-fare",
        law: Law {
            statement: "fare(stops) is FLAT for a ride of at most SHORT stops",
            authority: "the doc comment of `fare` in src/fare.rs",
            limits: "rides of fewer than SHORT stops",
        },
        owns: &["src/fare.rs#fare"],
        oracle: Fare,
        // Every history is a short ride, so none reaches the test for a
        // long ride.
        histories: Histories::generated(0..SHORT)
            .fixed_seeds(&[1])
            .fixed("one stop", 1, &[]),
        work: None,
    }
    .calibrate_trace(
        "no fare",
        "fare",
        HistoryRef::Fixed("one stop"),
        |trace, _| { trace.replace("fare", 0) }
    )
);

oracle_property!(
    medium_fare,
    Property {
        id: "medium-fare",
        law: Law {
            statement: "fare(stops) is FLAT and STEP for each stop after SHORT, for a ride of more than SHORT and at most LONG stops",
            authority: "the doc comment of `fare` in src/fare.rs",
            limits: "rides of more than SHORT and fewer than LONG stops",
        },
        owns: &["src/fare.rs#fare"],
        oracle: Fare,
        // Every history reaches the test for a long ride, and none has LONG
        // stops, where `>` and `>=` differ.
        histories: Histories::generated(SHORT + 1..LONG)
            .fixed_seeds(&[1])
            .fixed("five stops", 5, &[]),
        work: None,
    }
    .calibrate_trace(
        "the flat fare",
        "fare",
        HistoryRef::Fixed("five stops"),
        |trace, _| { trace.replace("fare", FLAT) }
    )
);
