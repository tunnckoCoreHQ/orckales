---
description: A whole oracle file for one function, the four parts of its oracle, and the output of a failure.
---

# Write a property

A property holds a law record, the production code it owns, the histories, and an oracle. This page shows one whole property and what it prints when production breaks the law.

## The oracle file

This is `tests/slug_oracle.rs` for a function `slugify`. The whole file is in the [demo crate](https://github.com/tunnckoCoreHQ/orckales/blob/master/examples/demo/tests/slug_oracle.rs) of the repository.

```rust
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use my_crate::slugify;

struct SlugText;

impl Oracle for SlugText {
    type History = String;
    type Expected = String;

    // The expected slug, written from the contract. It never calls `slugify`.
    fn model(&self, input: &String, _trace: &Trace) -> String {
        input
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_ascii_lowercase)
            .collect::<Vec<_>>()
            .join("-")
    }

    // Real production. It records, and it cannot judge.
    fn driver(&self, input: &String, observe: &mut Observer) {
        observe.observe("slug", slugify(input));
    }

    // The only part that can fail the law.
    fn check(&self, _input: &String, trace: &Trace, expected: &String) -> Verdict {
        differs("slug", "slug text", trace.first("slug"), Some(expected))
    }
}

oracle_property!(
    slug_text,
    Property {
        id: "slug-text",
        law: Law {
            statement: "slugify(input) is the runs of ASCII letters and digits of input, in lower case, joined by single hyphens",
            authority: "the doc comment of `slugify` in src/slug.rs",
            limits: "inputs of at most 16 characters",
        },
        owns: &["src/slug.rs"],
        oracle: SlugText,
        histories: Histories::generated(".{0,16}")
            .fixed_seeds(&[1, 2])
            .fixed("two words", "Two words".to_string(), &[]),
        work: None,
    }
    .calibrate_trace("another slug", "slug text", HistoryRef::Fixed("two words"), |trace, _| {
        trace.replace("slug", "another-slug")
    })
);
```

## The four parts

Each part has one job, and no part does the job of another.

| Part | In the file | Its job |
| --- | --- | --- |
| Model | `model` | Predicts the slug from the contract. It never calls production. |
| Driver | `driver` | Runs `slugify` and records the slug as an observation. It cannot judge. |
| Check | `check` | Compares the observation with the prediction. Only the check can fail the law. |
| Calibration | `calibrate_trace` | Plants a wrong slug in a recorded trace. The check must reject it under the law `slug text`. |

The macro `oracle_property!` turns the property into one `#[test]`. A property without a calibration does not compile.

## A failure

The command `cargo test` runs the property. A failure prints the law, the minimal counterexample, and the command that replays it. This is the output for a `slugify` that writes one hyphen for each space:

```text
oracle property "slug-text" failed in 3 of 6 units
statement: slugify(input) is the runs of ASCII letters and digits of input, in lower case, joined by single hyphens
authority: the doc comment of `slugify` in src/slug.rs
limits: inputs of at most 16 characters

failing: fixed seed 2 (fixed seed)
failure: law "slug text"
checkpoint: slug
difference: the observed value differs from the owed value
observed: "a--a"
owed: "a-a"
counterexample: "A::a"
replay: cargo test -p my-crate -- --exact slug_text

failing: random seed (random seed)
failure: law "slug text"
checkpoint: slug
difference: the observed value differs from the owed value
observed: "a--a"
owed: "a-a"
counterexample: "a::a"
replay: PROPTEST_RNG_SEED=6201460561244291554 cargo test -p my-crate -- --exact slug_text
```

Every failure prints its own `replay:` line. Copy that line before you change anything.

## Next

Run [the gap check](gap-check.md) to find the code of `slugify` that no law judges. The [API reference](../reference/api.md) has every type, method, and macro, and [Model styles](../reference/model-styles.md) has one example of each style of model.
