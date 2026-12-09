use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_weak::parcel::{BASE, HEAVY, fee, signature};

mod on_purpose {
    use orckales_weak::parcel::HEAVY;

    pub const SIGNATURE_THAT_NO_LAW_COMPARES: &str = "signature";
    pub const LIGHT_PARCELS_ONLY: std::ops::Range<u64> = 0..HEAVY;
}

struct ParcelFee;

impl Oracle for ParcelFee {
    type History = u64;
    type Expected = u64;

    fn model(&self, grams: &u64, _trace: &Trace) -> u64 {
        BASE + grams.saturating_sub(HEAVY)
    }

    fn driver(&self, grams: &u64, observe: &mut Observer) {
        observe.observe("fee", fee(*grams));
        observe.observe(
            on_purpose::SIGNATURE_THAT_NO_LAW_COMPARES,
            signature(*grams),
        );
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
        histories: Histories::generated(on_purpose::LIGHT_PARCELS_ONLY)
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
