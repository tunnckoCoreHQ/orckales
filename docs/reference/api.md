---
description: "The library: every type, method, and macro"
---

# The orckales-core API

The crate `orckales-core` is the library that oracle files are written with. It re-exports `proptest`, `proptest_state_machine`, `serde`, and `serde_json`, so an oracle file needs no other dependency.

## Add it to a package

Depend on the release from crates.io, at the version of the installed `cargo orckales`.

```toml
[dev-dependencies]
orckales-core = "0.1"
```

Production code that counts work or reports a state needs the two ambient functions only. Add the crate without its default features, which builds neither proptest nor serde:

```toml
[dependencies]
orckales-core = { version = "0.1", default-features = false }
```

| Feature | Builds |
| --- | --- |
| none | `work::tick`, `work::add`, `probe` |
| `evidence` | The evidence records in `orckales_core::evidence`, for tools that read them: `Record`, `PropertyRecord`, `UnitRecord` with its `Route` and its `Outcome`, the number `PROTOCOL` of their format, and the hash `Fnv1a` of a trace. An `Outcome::Violation` holds the law that rejected, and no other outcome names a law. |
| `oracle` (default) | Everything in this document. |

## A whole oracle file

An oracle file is a Rust file in which a line starts with `oracle_property!` or `orckales_core::oracle_property!`. The convention is one integration test file for each oracle, `tests/<subject>_oracle.rs`, because an integration test sees only the public API.

- The file `tests/slug_oracle.rs` is a test target by itself. Its property `slug_text` is the test `slug_text`.
- The file `tests/oracles/slug.rs` is a module. Declare it in `tests/oracles/main.rs` with `mod slug;`. All the modules there build into one test target, and the test is `slug::slug_text`.
- A law about a private item needs an oracle inside the crate, in a file of its own such as `src/slug_oracle.rs`, declared with `#[cfg(test)] mod slug_oracle;`.

The oracle lints apply to oracle files only, and they know one by that line, not by its name. Keep each property in a file apart from production code and from plain tests, or the lints report those tests. The gap check finds a property by running the tests of the package, so it finds one in any test target.

The file opens with its law block, which `cargo orckales docs law-block` describes. Write strategies, state machines, and observations with the `proptest`, `proptest_state_machine`, `serde`, and `serde_json` that `orckales_core` exports, also when the repository has its own proptest. Then the oracle uses the versions that the runtime uses.

```rust
//! This oracle owns the text that `slugify(input)` returns, checked on the
//! returned `String`. It owns `src/slug.rs`.
//!
//! ```text
//! slugify("Hello, World!")   // "hello-world", the words in lower case joined by "-"
//! slugify("--a--")           // "a", with no hyphen at an edge
//! slugify("already-a-slug")  // "already-a-slug"
//! ```
//!
//! The rest of the law block follows here.

use orckales_core::proptest::prelude::*;
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use my_crate::slugify;

const ALREADY_A_SLUG: &str = "already a slug";

struct SlugText;

impl Oracle for SlugText {
    type History = String;
    type Expected = String;

    fn model(&self, input: &String, _trace: &Trace) -> String {
        words(input).join("-")
    }

    fn driver(&self, input: &String, observe: &mut Observer) {
        observe.observe("slug", slugify(input));
    }

    fn check(&self, _input: &String, trace: &Trace, expected: &String) -> Verdict {
        differs("slug", "slug text", trace.first("slug"), Some(expected))
    }

    fn reached(&self, input: &String, _trace: &Trace, expected: &String) -> Vec<String> {
        match !input.is_empty() && input == expected {
            true => vec![ALREADY_A_SLUG.to_string()],
            false => Vec::new(),
        }
    }
}

fn words(input: &str) -> Vec<String> {
    input
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

oracle_property!(
    slug_text,
    Property {
        id: "slug-text",
        law: Law {
            statement: "slugify(input) is the runs of ASCII letters and digits of input, in lower case, joined by single hyphens",
            authority: "the doc comment of `slugify` in src/slug.rs",
            limits: "inputs of at most 16 characters; it says nothing about allocation",
        },
        owns: &["src/slug.rs"],
        oracle: SlugText,
        histories: Histories::generated(".{0,16}")
            .fixed_seeds(&[1, 2])
            .state(ALREADY_A_SLUG)
            .constructed("a slug", &[ALREADY_A_SLUG], |base| {
                let mut words = words(base);
                words.push("post".to_string());
                words.join("-")
            }),
        work: None,
    }
    .calibrate_trace(
        "another slug",
        "slug text",
        HistoryRef::Constructed("a slug"),
        |trace, _| trace.replace("slug", "another-slug"),
    )
);
```

## `Oracle`

```rust
pub trait Oracle {
    type History: Clone + Debug + 'static;
    type Expected;

    fn model(&self, history: &Self::History, trace: &Trace) -> Self::Expected;
    fn driver(&self, history: &Self::History, observe: &mut Observer);
    fn check(&self, history: &Self::History, trace: &Trace, expected: &Self::Expected) -> Verdict;
    fn reached(&self, history: &Self::History, trace: &Trace, expected: &Self::Expected) -> Vec<String>;
}
```

| Method | Job | Rule |
| --- | --- | --- |
| `model` | Predicts the result of the history. | It never calls production. It may read from `trace` the inputs that the driver recorded from an environment, never what production showed. It must accept any prefix of a trace, because a driver that panics cuts its trace short. |
| `driver` | Runs the history through the real production entry point and records public observations. | It returns nothing, so it cannot judge. |
| `check` | Compares the observations with the model at each checkpoint. | It is the only part that reports a violation. Each violation names its law. |
| `reached` | Names the declared states that the history entered. | Optional. The default returns the states that the driver reported with `Observer::reach`. |

The runtime calls the driver first, then the model, then the check.

## `Property` and `Law`

```rust
pub struct Property<O: Oracle> {
    pub id: &'static str,
    pub law: Law,
    pub owns: &'static [&'static str],
    pub oracle: O,
    pub histories: Histories<O::History>,
    pub work: Option<f64>,
}

pub struct Law {
    pub statement: &'static str,
    pub authority: &'static str,
    pub limits: &'static str,
}
```

| Field | Content |
| --- | --- |
| `id` | A stable identifier. Failures and the gap check use it. Each property of a package has its own. |
| `law.statement` | The promise, stated so that a reader could predict an observation. |
| `law.authority` | The contract document and section, or the decision with who made it and when. Production output is evidence, never authority. |
| `law.limits` | What the property does not establish. |
| `owns` | The production code the oracle answers for. An entry is a source file relative to the package (`src/slug.rs`) or a path in one (`src/memo.rs#Memo::get`, `src/memo.rs#Memo`). The gap check judges owned code only. |
| `oracle` | The value that implements `Oracle`. |
| `histories` | The history source and the declared states. |
| `work` | The work bound, a ratio of at least 1, or `None`. Run `cargo orckales docs gaps` for its meaning. |

Every field is required. A property with an empty record field, an empty `owns`, or a `work` below 1 does not run. It fails with the unit `registration`.

One property may enforce more than one law. The check names the law of each violation, and each calibration names the law that must reject it.

## Calibrations

A `Property` does not run. A calibration turns it into a `Calibrated<O>`, which is what `oracle_property!` takes. A property without a calibration does not compile as an oracle property.

```rust
Property { .. }
    .calibrate_trace(name, law, history, |trace, history| -> Option<Trace>)
    .calibrate_driver(name, law, history, |history, observe| { .. })
    .with_difference(text)
```

| Method | Wrong answer |
| --- | --- |
| `calibrate_trace` | A corrupted copy of the clean trace. The closure returns `None` when nothing applies, which fails the calibration. The method `Trace::replace` makes the copy, and it changes the first observation at a checkpoint. The constructor `Trace::new` makes any other copy. |
| `calibrate_driver` | A mutant driver, such as production set up wrongly. The check must reject what it records. A mutant driver that panics rejects nothing. |
| `with_difference` | Text that the difference of the last calibration's violation must contain. |

The argument `history` selects the one existing history that the calibration corrupts:

| `HistoryRef` | History |
| --- | --- |
| `Constructed(name)` | The first base of the constructed history `name`. |
| `Fixed(name)` | The fixed history `name`. |
| `Enumerated(index)` | The enumerated history at `index`. |

For each calibration the runtime first runs the selected history clean, which must pass. The check must then reject the wrong answer under exactly the named law. A rejection under another law fails the calibration.

## `Histories`

A history is the starting conditions plus a sequence of actions or inputs. A source is generated or enumerated.

```rust
Histories::generated(strategy)       // any proptest strategy of O::History
    .runs(100)                       // histories in each campaign
    .fixed_seeds(&[1, 2])            // one fixed-seed campaign for each seed; at least one
    .bases(5)                        // bases for each constructed history
    .state("eviction")               // a declared state; a constructed history must enter it
    .measured("empty input")         // a state that is counted and not required
    .constructed(name, &["eviction"], |base| history)
    .fixed(name, history, &["eviction"])

Histories::enumerated(vec![..])      // every legal history inside stated finite bounds
    .state("eviction")
```

| Kind | Rule |
| --- | --- |
| Declared state | A condition that the laws depend on. In a generated source, a constructed history must name it in `enters`, and every history built from every base must enter it. In an enumerated source, some history must enter it. |
| Measured state | Counted in the output, never required. |
| Constructed history | `build` turns each generated base into a history that enters its states. It is the proof of reach. |
| Fixed history | One named history, such as a regression. It must enter the states it names. It is not reach for a declared state. |

A state that a history enters must be declared or measured. An undeclared state from `reached` or `Observer::reach` is a reach failure. Production can report a state with `orckales_core::probe(state, entered)`, which counts only when the state is declared.

## Call sequences

The type `Sequence<M>` is a history of calls. The parameter `M` is a `proptest_state_machine::ReferenceStateMachine`, which decides which call is legal in which state, so every generated and every shrunk sequence stays legal. Sequences are sequential only.

```rust
type History = Sequence<Calls>;

Histories::generated(sequences::<Calls>(1..40))
```

| Item | Use |
| --- | --- |
| `sequences::<M>(size)` | The strategy of the legal sequences of `size` transitions. |
| `Sequence::new(initial, transitions)` | A sequence written by hand, for a constructed or a fixed history. It owes the preconditions of `M`. |
| `sequence.initial()` | The initial state. |
| `sequence.transitions()` | The transitions, for the model. |
| `sequence.steps()` | The transitions, for the driver. Each one counts as applied when the iterator yields it, so shrinking first drops the ones that never ran. |

The constructor `Sequence::new` checks each transition against `M::preconditions`, in the state that the transitions before it lead to. It does not check the initial state. A sequence that breaks a precondition is not a legal history, and no part of the oracle gets it. Its `initial`, `transitions`, and `steps` panic. The runtime then fails the history with `a framework error`, which is no verdict of a law:

```text
failing: fixed: pop twice (fixed history)
failure: a framework error
difference: a sequence written by hand breaks a precondition of its history grammar: transition 3 of 3, Pop, is not legal in the state 0
counterexample: Sequence { initial: 0, transitions: [Push(4), Pop, Pop] }
```

## Observations

```rust
observe.observe("slug", value);     // any value that serializes to JSON data
observe.observe("mean", float(x));  // an f64 that can be NaN or an infinity
observe.reach("eviction");          // the history entered a declared state

trace.first("slug")                 // Option<&Value>
trace.at("call")                    // Vec<&Value>, in order
trace.observations()                // &[Observation { checkpoint, value }]
trace.replace("slug", wrong)        // Option<Trace>, for a calibration
trace.reached()                     // Vec<String>

Trace::new(observations)            // Trace, from a Vec<Observation>
REACH                               // "reach", the checkpoint of observe.reach
```

A checkpoint is the named point where the contract owes an observable result. Record public facts only: return values, errors, and the results of public read methods.

The constructor `Trace::new(observations)` makes a trace from a list of observations. A calibration needs it for a wrong answer that `Trace::replace` cannot make, because `replace` changes only the first observation at a checkpoint. Copy the clean observations with `trace.observations().to_vec()`, change, add, or remove one, and return `Some(Trace::new(observations))`.

The constant `REACH` is the checkpoint `"reach"`. The call `observe.reach(state)` records the state there, and `trace.reached()` reads it. Use the constant to read or to corrupt those observations, as in `trace.at(REACH)`. Any text that a driver records at that checkpoint counts as a reported state.

The call `float(value)` is the data of an `f64`. JSON has no number for NaN or for an infinity, so a plain `f64` records each of them as `null`. The function `float` records them as the texts `NaN`, `inf`, and `-inf`, and it records every other float as its number, which keeps the sign of zero. Use it for the observed float in the driver and for the owed float in the check. Convert an `f32` with `f64::from`.

A struct or an enum of your own is data when it implements `Serialize`. Derive it from the `serde` that `orckales-core` exports, so the package needs no `serde` dependency of its own. The attribute `#[serde(crate = ..)]` is required. Without it, the derive looks for a crate named `serde` and does not find one.

```rust
use orckales_core::serde::Serialize;

#[derive(Serialize)]
#[serde(crate = "orckales_core::serde")]
struct Seen {
    key: u8,
    loaded: bool,
}
```

The call `caught(|| production())` returns `Result<T, String>` with the message of a panic. Use it in a driver when the contract owes a panic, and record the result as an observation. A panic that the driver does not catch is a driver crash, not a verdict.

## Verdicts

```rust
differs(checkpoint, law, actual, expected)      // Pass when the two serialize to the same data
violation(checkpoint, law, difference)          // a violation with a message
first.and(|| second)                            // the first violation of a chain
```

The function `differs` attaches both values, and a failure prints them as `observed:` and `owed:`. Compare exact values. A check that needs a relation, such as an order or a bound, computes it and returns `violation(..)` with the difference in words.

The function `differs` compares a float by its bit pattern, so `0.0` differs from `-0.0`. Every NaN that `float` recorded is equal to every other NaN. Two traces compare by the same rule. Two values of `Trace` or of `Observation` are equal when their values are the same data. The determinism check uses that comparison, and so does a calibration when it checks that the corrupted trace differs from the clean one.

## Work and probes

```rust
orckales_core::work::tick();           // one unit of work
orckales_core::work::add(units);       // more than one
orckales_core::probe("eviction", was_evicted);
```

Production code calls these. They count only while a history runs, and only on the thread that runs the driver. Outside a history they do nothing. A work count is a number of steps, never a time.

## `oracle_property!`

```rust
oracle_property!(test_name, calibrated_property);
```

It expands to one `#[test] fn test_name()`. The command `cargo test` runs it like any other test.

## What a run does

A property runs as units, in this order. Each unit prints one line: `orckales: <id> | <unit> | <n> histories, work <w>, reach {..}`.

| Unit | Route | What runs |
| --- | --- | --- |
| `registration` | no history | No history. It shows only when the runtime refuses the property, and then no other unit runs. |
| `fixed seed <n>` | fixed seed | One campaign of `runs` generated histories for each fixed seed. |
| `constructed: <name>` | fixed history | The constructed history over each base. Every one must enter its states. |
| `fixed: <name>` | fixed history | The fixed history. |
| `random seed` | random seed | One campaign with a new seed, or with `PROPTEST_RNG_SEED`. It runs `runs` histories, times `ORCKALES_RUNS_MULTIPLIER` when that is set. |
| `enumerated` | case | Every history of an enumerated source. |
| `calibration: <name>` | calibration | The clean run, then the wrong answer. |
| `determinism` | calibration | Sampled histories run twice. The traces and the work counts must be the same. |
| `work bound` | no history | No history. It shows only when the property declares `work`, every other unit passed, and no history counted any work. |

A failing history shrinks, and shrinking keeps the law that failed first. A counterexample of the random campaign is kept in `<oracle file>.proptest-regressions` next to the oracle file. Commit that file.

A failure panics with the law record and, for each failing unit:

```text
oracle property "slug-text" failed in 1 of 9 units
statement: ...
authority: ...
limits: ...

failing: fixed seed 1 (fixed seed)
failure: law "slug text"
checkpoint: slug
difference: the observed value differs from the owed value
observed: "a--b"
owed: "a-b"
counterexample: "a  b"
replay: cargo test -p my-crate -- --exact slug_text
```

The `failure:` line is a law, `a driver crash`, `a model crash`, `a reach failure`, `a calibration failure`, or `a framework error`. When the driver panics and a law rejects the cut trace, the failure is the law.

## Environment

| Variable | Effect |
| --- | --- |
| `PROPTEST_RNG_SEED=<n>` | The seed of the random campaign. A failure of that campaign prints it in its `replay:` line. |
| `ORCKALES_RUNS_MULTIPLIER=<n>` | A whole number above zero. It multiplies the run budget of the random campaign of every property, for a longer campaign with no code change. A fixed-seed campaign keeps its budget, so it runs the same histories on every run. Any other value fails every property in its `registration` unit. |
| `ORCKALES_EVIDENCE` | Set by the gap check. Each property writes its records to stderr on lines that start with `orckales-evidence: `. |
| `ORCKALES_BASELINE` | Set by the gap check in a mutant run. It names the file of baseline records for the work bound. |
