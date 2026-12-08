# orckales-core

The library of [Orckales](https://github.com/tunnckoCoreHQ/orckales), the oracle testing toolkit for Rust.

An oracle property states a law, predicts the result with an independent model, runs real production through a driver, and lets only the check judge. The runtime builds on `proptest`: histories are strategies, failures shrink to a minimal counterexample, and each failure prints the command that replays it.

```toml
[dev-dependencies]
orckales-core = { git = "https://github.com/tunnckoCoreHQ/orckales", tag = "v0.1.0" }
```

```rust
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};

struct Doubles;

impl Oracle for Doubles {
    type History = u32;
    type Expected = u32;

    fn model(&self, input: &u32, _trace: &Trace) -> u32 {
        input + input
    }

    fn driver(&self, input: &u32, observe: &mut Observer) {
        observe.observe("result", my_crate::double(*input));
    }

    fn check(&self, _input: &u32, trace: &Trace, expected: &u32) -> Verdict {
        differs("result", "doubles", trace.first("result"), Some(expected))
    }
}

oracle_property!(
    doubles,
    Property {
        id: "doubles",
        law: Law {
            statement: "double(x) is x + x",
            authority: "the doc comment of `double` in src/lib.rs",
            limits: "inputs below 1000",
        },
        owns: &["src/lib.rs#double"],
        oracle: Doubles,
        histories: Histories::generated(0u32..1000).fixed_seeds(&[1]).fixed("seven", 7, &[]),
        work: None,
    }
    .calibrate_trace("one more", "doubles", HistoryRef::Fixed("seven"), |trace, _| {
        trace.replace("result", 15)
    })
);
```

What the library adds to proptest:

- A law record on every property: the statement, its authority, its limits, and the production code it owns.
- Calibration: a planted wrong answer that the check must reject under the named law. A property without one does not compile.
- Reach: declared states that constructed histories must enter.
- A work bound: a change that only removes a fast path fails under the law `work bound`.
- Evidence records that `cargo orckales gaps` reads to name the law that rejected each mutant.

The full reference is `cargo orckales skill api`, from the `orckales-cli` crate of the same repository.

## License

Apache-2.0.
