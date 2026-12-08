---
name: orckales
description: Oracle testing for Rust with orckales-core and cargo orckales. Use when you write, change, or review an oracle property, state a law for Rust code, run or read the gap check, or run the oracle lints.
---

# Orckales

Orckales tests Rust code against laws. A law is a promise of the code that a reader could check from an observation. An oracle enforces one or more laws with four parts that keep their jobs apart:

- The model predicts the result of a history without production.
- The driver runs the history through real production and records public observations.
- The check compares the observations with the model. Only the check reports a violation.
- A calibration plants a wrong answer that the check must reject.

A property holds the law record (statement, authority, limits), the production code it answers for (`owns`), the histories, and the oracle. `oracle_property!` turns it into one `#[test]`. The runtime builds on proptest, so histories are strategies and failures shrink. The gap check builds on cargo-mutants.

This skill is the entry point. It names the other skills and the commands. Run the command of the skill that fits the task, and follow what it prints.

## Skills

| Task | Command |
| --- | --- |
| Try Orckales in a repository, or find where an oracle would help. It probes the real API, proposes laws, and builds the first oracle with the developer. | `cargo orckales skill explore` |
| Write a new oracle from approved laws, repair an oracle, or change production code that an oracle owns. | `cargo orckales skill design` |
| Finish setting up a repository: the dependency, the lints, the agent instructions, the skill pointers, and the first gap check. | `cargo orckales skill setup` |
| Review oracle work: does the oracle enforce its law, and is it the right law. | `cargo orckales skill review` |
| Judge the findings of a review, and close each confirmed bug oracle first. | `cargo orckales skill evaluate-review` |

A repository with no oracle starts with explore, then setup. Each later oracle or change uses design, then review, then evaluate-review.

## Commands

| Command | What it does |
| --- | --- |
| `cargo test` | Runs every property. A failure prints the law, the minimal counterexample, and a `replay:` line. |
| `PROPTEST_RNG_SEED=<n> cargo test -p <package> -- --exact <test>` | Replays a random campaign. The failure prints this line with its seed. |
| `ORCKALES_RUNS_MULTIPLIER=<n> cargo test` | Runs the random campaign of every property with `<n>` times its run budget. |
| `cargo orckales gaps` | Runs cargo-mutants on the owned code and reports each change that no law rejects. Run `cargo orckales docs gaps` before you read its output. |
| `cargo orckales lint` | Runs the oracle lints through `cargo dylint`. |
| `cargo orckales skill <name>` | Prints one skill. |
| `cargo orckales skill --json` | Prints every skill as one line of JSON each. With a name, it prints that skill only. |
| `cargo orckales skill --write` | Writes a pointer to each skill under `.agents/skills`, and with `--claude` under `.claude/skills` too. It skips the files that exist and names them. |
| `cargo orckales docs` | Lists the reference documents: the name of each one and what it is. |
| `cargo orckales docs <name>` | Prints one reference document. |
| `cargo orckales docs --json` | Prints every reference document as one line of JSON each. With a name, it prints that document only. |

## Install

Nothing is on crates.io. Install from the repository at the tag of the release:

```sh
cargo install --locked --git https://github.com/tunnckoCoreHQ/orckales --tag v0.1.0 orckales-cli
cargo install --locked cargo-mutants
cargo install --locked cargo-llvm-cov
rustup component add llvm-tools-preview
cargo install --locked cargo-dylint dylint-link
```

The two lines for `cargo-llvm-cov` are optional: the gap check needs it for the class `unreached` only. The last line is for `cargo orckales lint` only. `cargo orckales skill setup` has the `Cargo.toml` lines and where oracle files go.

## Reference documents

| Name | Read it when |
| --- | --- |
| `glossary` | A term is not clear. Each term has one meaning. |
| `checklist` | You need a requirement. It is the complete list, by id. |
| `guide` | You want to know what an oracle is, how to start, and which techniques make an oracle strong. |
| `api` | You write code against `orckales-core`. |
| `gaps` | You run the gap check or read its report. |
| `model-styles` | You choose a style for the model. Each style has an example. |
| `problems` | A command fails, or the tools do something you did not expect. |

Six more documents are cards. A card is a reasoning aid for one uncertainty, and it adds no requirement.

| Name | The uncertainty |
| --- | --- |
| `law-discovery` | What behavior should this code promise? |
| `challenge-review` | Could the implementation, the model, or the law itself be wrong? |
| `mutant-gap-search` | Would a plausible wrong implementation still pass the oracle? |
| `tension-scan` | Do sound obligations conflict under the same conditions? |
| `law-restructuring` | Should these laws be merged, split, replaced, or removed? |
| `design-grammar` | Is this model the smallest one that keeps the law? |

Print one with `cargo orckales docs <name>`.

## Rules that hold in every task

- Production output is evidence, never authority. The authority of a law is a contract document or a recorded decision.
- The model never calls production, and the driver never judges.
- A gap is not accepted. Close it with an observation, a law, a history, or a work bound, or remove the code.
- An oracle file holds properties only. Plain tests live in other files.
