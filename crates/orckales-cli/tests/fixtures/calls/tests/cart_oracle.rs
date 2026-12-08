use orckales_calls::cart::total;
use orckales_core::proptest::prelude::*;
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};

struct Total;

impl Oracle for Total {
    type History = Vec<u64>;
    type Expected = u64;

    fn model(&self, prices: &Vec<u64>, _trace: &Trace) -> u64 {
        let mut sum = 0;
        for price in prices {
            sum += price;
        }
        let taxed = sum * 11 / 10;

        taxed / 5 * 5
    }

    fn driver(&self, prices: &Vec<u64>, observe: &mut Observer) {
        observe.observe("total", total(prices));
    }

    fn check(&self, _prices: &Vec<u64>, trace: &Trace, expected: &u64) -> Verdict {
        differs("total", "total", trace.first("total"), Some(expected))
    }
}

oracle_property!(
    cart_total,
    Property {
        id: "cart-total",
        law: Law {
            statement: "total(prices) is the sum with a tenth of tax, down to a multiple of 5",
            authority: "the doc comment of `total` in src/cart.rs",
            limits: "at most 5 prices that are multiples of 10 below 1000",
        },
        // One function. The check follows its calls to `subtotal`, `tax`,
        // and `round`.
        owns: &["src/cart.rs#total"],
        oracle: Total,
        histories: Histories::generated(prop::collection::vec(
            (0u64..100).prop_map(|n| n * 10),
            0..6
        ))
        .fixed_seeds(&[1])
        .fixed("no price", vec![], &[])
        .fixed("two prices", vec![100, 100], &[]),
        work: None,
    }
    .calibrate_trace(
        "no tax",
        "total",
        HistoryRef::Fixed("two prices"),
        |trace, _| { trace.replace("total", 200) }
    )
);
