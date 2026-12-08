use orckales_core::proptest::prelude::*;
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_weak::prices::by_price;

struct InOrder;

impl Oracle for InOrder {
    type History = Vec<u64>;
    type Expected = Vec<u64>;

    /// An insertion sort, so that the model shares no code with production.
    fn model(&self, prices: &Vec<u64>, _trace: &Trace) -> Vec<u64> {
        let mut owed: Vec<u64> = Vec::new();
        for price in prices {
            let position = owed
                .iter()
                .position(|kept| kept > price)
                .unwrap_or(owed.len());
            owed.insert(position, *price);
        }

        owed
    }

    fn driver(&self, prices: &Vec<u64>, observe: &mut Observer) {
        observe.observe("prices", by_price(prices));
    }

    fn check(&self, _prices: &Vec<u64>, trace: &Trace, expected: &Vec<u64>) -> Verdict {
        differs("prices", "in order", trace.first("prices"), Some(expected))
    }
}

oracle_property!(
    prices_in_order,
    Property {
        id: "prices-in-order",
        law: Law {
            statement: "by_price(prices) holds the same prices from the lowest to the highest",
            authority: "the doc comment of `by_price` in src/prices.rs",
            limits: "at most 5 prices below 50",
        },
        owns: &["src/prices.rs"],
        oracle: InOrder,
        histories: Histories::generated(prop::collection::vec(0u64..50, 0..6))
            .fixed_seeds(&[1])
            .fixed("a pair in order", vec![1, 3], &[])
            .fixed("a pair out of order", vec![3, 1], &[]),
        // Weak on purpose: production counts the work of a sort, and no work
        // bound limits it.
        work: None,
    }
    .calibrate_trace(
        "the prices as given",
        "in order",
        HistoryRef::Fixed("a pair out of order"),
        |trace, prices| { trace.replace("prices", prices) }
    )
);
