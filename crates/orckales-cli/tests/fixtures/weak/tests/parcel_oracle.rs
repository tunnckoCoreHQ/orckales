use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_weak::parcel::{BASE, HEAVY, fee, signature};

struct ParcelFee;

impl Oracle for ParcelFee {
    type History = u64;
    type Expected = u64;

    fn model(&self, grams: &u64, _trace: &Trace) -> u64 {
        BASE + grams.saturating_sub(HEAVY)
    }

    // Weak on purpose: the driver records `signature`, and no law compares it.
    fn driver(&self, grams: &u64, observe: &mut Observer) {
        observe.observe("fee", fee(*grams));
        observe.observe("signature", signature(*grams));
    }

    fn check(&self, _grams: &u64, trace: &Trace, expected: &u64) -> Verdict {
        differs("fee", "fee", trace.first("fee"), Some(expected))
    }
}

oracle_property!(
    parcel_fee,
    Property {
        id: "parcel-fee",
        law: Law {
            statement: "fee(grams) is BASE, plus one cent for each gram above HEAVY",
            authority: "the doc comment of `fee` in src/parcel.rs",
            limits: "parcels that are not heavy",
        },
        owns: &["src/parcel.rs#fee", "src/parcel.rs#signature"],
        oracle: ParcelFee,
        // Weak on purpose: no history is a heavy parcel.
        histories: Histories::generated(0..HEAVY)
            .fixed_seeds(&[1])
            .fixed("a letter", 20, &[]),
        work: None,
    }
    .calibrate_trace(
        "no fee",
        "fee",
        HistoryRef::Fixed("a letter"),
        |trace, _| { trace.replace("fee", 0) }
    )
);
