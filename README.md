![Orckales: state a law, and prove that your tests enforce it](.github/assets/hero.png)

# Orckales [![license](https://badgen.net/github/license/tunnckoCoreHQ/orckales)](LICENSE) [![docs.rs](https://badgen.net/badge/docs.rs/orckales-core/blue?icon=rust)](https://docs.rs/orckales-core)

[![depot ci](https://badgen.net/github/checks/tunnckoCoreHQ/orckales/master?label=depot%20ci&icon=https://depot.dev/favicon-dark/favicon.svg)](https://github.com/tunnckoCoreHQ/orckales/commits/master)
[![nightly publish](https://badgen.net/github/checks/tunnckoCoreHQ/orckales/master/Release%20%2F%20nightly?label=nightly%20publish)](https://github.com/tunnckoCoreHQ/orckales/releases/tag/nightly)
[![stable publish](https://badgen.net/github/checks/tunnckoCoreHQ/orckales/master/Release%20%2F%20release?label=stable%20publish)](https://github.com/tunnckoCoreHQ/orckales/releases/latest)
[![stable](https://badgen.net/https/github.com/tunnckoCoreHQ/orckales/releases/latest/download/badge.json)](https://crates.io/crates/orckales-cli)
[![nightly](https://badgen.net/https/github.com/tunnckoCoreHQ/orckales/releases/download/nightly/badge.json)](https://github.com/tunnckoCoreHQ/orckales/releases/tag/nightly)

Oracle testing for Rust. You state a law of your code, and Orckales proves that your tests enforce it.

**Thank you, [Depot CI](https://depot.dev/products/ci), for powering our builds, deployments, and publishing.**

A test in Orckales has four parts that keep their jobs apart. A model predicts the result without production. A driver runs real production and records what a caller can see. A check compares the two, and only the check can fail a law. A calibration plants a wrong answer that the check must reject. A gap check then changes your production code, one mutant at a time, and reports each change that no law rejects.

Orckales builds on [proptest](https://github.com/proptest-rs/proptest), [proptest-state-machine](https://crates.io/crates/proptest-state-machine), [cargo-mutants](https://github.com/sourcefrog/cargo-mutants), and [dylint](https://github.com/trailofbits/dylint). It is what [TanStack Oracles](https://github.com/TanStack/oracles) is for TypeScript.

## What it adds to those tools

- **A law record on every property.** The statement, its authority, its limits, and the production code the property owns. A property without one does not run.
- **Calibration.** A planted wrong answer that the check must reject under the named law. A property without a calibration does not compile.
- **Reach.** Declared states that constructed histories must enter, so a law is tested where it matters.
- **Ownership.** The gap check judges a mutant only with the properties that own its code.
- **The law that rejected each mutant.** A panic, a timeout, and a random hit are gaps, not kills.
- **A work bound.** A mutant that only removes a fast path gives the same answers. It still fails, under the law `work bound`.
- **One protocol for agents.** Fixed output lines, exit codes, and one seed for the baseline and every mutant.
- **Agent skills and docs in the binary.** The commands `cargo orckales skill` and `cargo orckales docs` print them, so they match the release in use.

## Install

Install the release from crates.io. Use the same version of `orckales-cli` and `orckales-core`: the gap check refuses a library whose evidence protocol differs from its own.

```sh
cargo install --locked orckales-cli
cargo install --locked cargo-mutants
cargo install --locked cargo-llvm-cov             # optional: the gap check needs it for the class `unreached`
rustup component add llvm-tools-preview           # optional: cargo-llvm-cov needs it
cargo install --locked cargo-dylint dylint-link   # only for `cargo orckales lint`
```

```toml
[dev-dependencies]
orckales-core = "0.1"
```

A merge to `master` that changes the crates publishes a nightly, a prerelease such as `0.2.0-nightly.20261209.40`. Cargo picks a nightly only by its exact version: `cargo install --locked orckales-cli --version 0.2.0-nightly.20261209.40`, with `orckales-core = "=0.2.0-nightly.20261209.40"`.

## A property

This is `tests/slug_oracle.rs` for a function `slugify`. The whole file is in [examples/demo](examples/demo/tests/slug_oracle.rs).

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

The command `cargo test` runs it. A failure prints the law, the minimal counterexample, and the command that replays it. This is the output for a `slugify` that writes one hyphen for each space:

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

## The gap check

```sh
cargo orckales gaps
```

On the demo crate of this repository, every mutant that builds is rejected by a law:

```text
orckales: config package orckales-demo, seed 1869767531, out target/orckales/orckales-demo
orckales: baseline pass tests/memo_oracle.rs: 1 properties, 10 units
orckales: baseline pass tests/slug_oracle.rs: 1 properties, 11 units
orckales: baseline all 2 oracle files pass
orckales: progress 1/27 unviable m034d44c8 replace Memo<K, V>::get -> V with Default::default()
orckales: progress 3/27 killed m5b47d401 replace == with != in Memo<K, V>::get
...
orckales: summary 27 mutants in owned code: 25 killed, 0 gaps, 2 unviable; 0 unowned
orckales: done completed, 0 gaps, report target/orckales/orckales-demo/summary.md
```

The report says which law rejected each mutant first. Four mutants of the demo only remove the fast path of `slugify`, and only the work bound rejects them:

| Property | Law | Mutants |
| --- | --- | --- |
| `memo-remembers` | capacity | 4 |
| `memo-remembers` | remembers | 6 |
| `slug-text` | slug text | 11 |
| `slug-text` | work bound | 4 |

On a weak suite, each gap has a class and one instruction:

```text
orckales: function src/parcel.rs#fee
orckales: gap not-observed L9 ma6b9fea3 replace > with >= in fee
orckales: gap unreached L10 m18e960e2 replace + with * in fee
orckales: function src/parcel.rs#signature
orckales: gap not-judged L18 m928f6cab replace signature -> bool with true
orckales: function src/prices.rs#in_order
orckales: gap extra-work L17 m627fdb14 replace in_order -> bool with false
orckales: function src/reference.rs#width
orckales: gap timeout L4 md431bf90 replace > with >= in width
orckales: gap crashed L5 m5aebd4b2 replace /= with *= in width
orckales: done completed, 18 gaps, report target/orckales/orckales-weak/summary.md
```

cargo-mutants makes the mutants. To add a mutant of your own design, write it as a JSON file that names the source file, the text to find, and the text that replaces it, and give the directory of such files with `--mutants <dir>`. The check applies each one in place, judges it as the others, and restores the file. The flag `--only <id>` runs named mutants again, and the output marks such a run as partial.

The exit code is 0 for a completed run, 1 for gaps with `--deny-gaps`, 2 for a refused run, and 3 for a tool error. The [gap check reference](https://orckales.wgw.lol/docs/reference/gaps) documents every flag, line, class, and file, and `cargo orckales docs gaps` prints the same text.

## Commands

| Command | What it does |
| --- | --- |
| `cargo test` | Runs every property. |
| `cargo orckales gaps` | Finds the owned code that can change with no law rejecting the change. |
| `cargo orckales lint` | Keeps oracle files to properties only: no plain tests, nothing disabled, no raw proptest, a pure model. |
| `cargo orckales skill` | Prints the main agent skill, which names the other skills and the reference documents. |
| `cargo orckales skill <name>` | Prints one skill, such as `explore`, `design`, `setup`, or `review`. |
| `cargo orckales skill --json` | Prints every skill as one line of JSON each. With a name, it prints that skill only. |
| `cargo orckales skill --write` | Writes a pointer to each skill under `.agents/skills`. With `--claude`, under `.claude/skills` too. It skips the files that exist and names them. |
| `cargo orckales docs` | Lists the reference documents: the name of each one and what it is. |
| `cargo orckales docs <name>` | Prints one reference document, such as `api` or `gaps`. |
| `cargo orckales docs --json` | Prints every reference document as one line of JSON each. With a name, it prints that document only. |

## For coding agents

Tell your agent to run `cargo orckales skill`. It prints the entry skill, which sends the agent to the skill for its task: `explore` for a first session in a repository, `setup` to finish setting the repository up, `design` to write or change an oracle, `review` and `evaluate-review` for reviews.

## The workspace

| Path | What it is |
| --- | --- |
| [crates/orckales-core](crates/orckales-core) | The library that oracle files are written with. |
| [crates/orckales-cli](crates/orckales-cli) | The binary `cargo-orckales`, with the skills and the reference documents. |
| [crates/orckales-lints](crates/orckales-lints) | The dylint lints. |
| [examples/demo](examples/demo) | A small crate under oracle tests with no gap. CI keeps it at zero gaps. |
| [docs](docs/index.md) | The product docs: the guide, the reference documents, and the skills. The site and the binary publish them. |
| [site](site) | The site at [orckales.wgw.lol](https://orckales.wgw.lol), built with Blume. |
| [lat.md](lat.md/lat.md) | How Orckales is built, and the decisions behind it. |

## Limits

- Call sequences are sequential. Orckales does not generate concurrent schedules.
- The gap check runs on Unix systems, and CI tests it on Linux.
- The gap check builds the package with its default features.
- Ownership does not follow calls. A helper belongs to a property only when an `owns` entry names its file or its path.

## License

Apache-2.0. The agent skills and the reference documents are adapted from [TanStack Oracles](https://github.com/TanStack/oracles), which is under the MIT License. See [NOTICE](NOTICE).
