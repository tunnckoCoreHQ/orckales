---
name: orckales
description: Oracle testing for Rust with Orckales. Use to pick the skill, command, or reference document for an oracle task, or to run the gap check or the oracle lints.
---

# Orckales

Orckales tests Rust code against laws. A law is a promise of the code that a reader could check from an observation. An oracle enforces one or more laws with four parts that keep their jobs apart:

- The model predicts the result of a history without production.
- The driver runs the history through real production and records public observations.
- The check compares the observations with the model. Only the check reports a violation.
- A calibration plants a wrong answer that the check must reject.

A property holds the law record (statement, authority, limits), the production code it answers for (`owns`), the histories, and the oracle. The macro `oracle_property!` turns it into one `#[test]`. The runtime builds on proptest, so histories are strategies and failures shrink. The gap check builds on cargo-mutants.

This skill is the entry point. Find the row that fits the task, run its command, read what it prints in full, and follow it.

Every row needs the command `cargo orckales`. When it is missing, install it first:

```sh
cargo install --locked orckales-cli cargo-mutants
```

## Skills

| When | Run |
| --- | --- |
| The repository has no oracle yet, someone asks where an oracle would help, or someone asks to explore an area | `cargo orckales skill explore` |
| You create or change an oracle, or change production code that an oracle owns | `cargo orckales skill design` |
| The repository adopts or upgrades Orckales, or the developer wants to keep the work of a first session | `cargo orckales skill setup` |
| You review oracle work | `cargo orckales skill review` |
| Review findings arrive | `cargo orckales skill evaluate-review` |

A repository with no oracle starts with explore, then setup. Each later oracle or change uses design, then review, then evaluate-review.

## Commands

| Command | What it does |
| --- | --- |
| `cargo test` | Runs every property. A failure prints the law, the minimal counterexample, and a `replay:` line. |
| `PROPTEST_RNG_SEED=<n> cargo test -p <package> -- --exact <test>` | Replays a random campaign. The failure prints this line with its seed. |
| `ORCKALES_RUNS_MULTIPLIER=<n> cargo test` | Runs the random campaign of every property with `<n>` times its run budget. |
| `cargo orckales gaps` | Runs cargo-mutants on the owned code and reports each change that no law rejects. Run `cargo orckales docs gaps` before you run it or read its output. |
| `cargo orckales lint` | Runs the oracle lints through `cargo dylint`. |
| `cargo orckales skill <name>` | Prints one skill. |
| `cargo orckales skill --json` | Prints every skill as one line of JSON each. With a name, it prints that skill only. |
| `cargo orckales skill --write` | Writes a pointer to each skill under `.agents/skills`, and with `--claude` under `.claude/skills` too. It skips the files that exist and names them. |
| `cargo orckales docs` | Lists the reference documents: the name of each one and what it is. |
| `cargo orckales docs <name>` | Prints one reference document. |
| `cargo orckales docs --json` | Prints every reference document as one line of JSON each. With a name, it prints that document only. |

The install lines for the library, `cargo-mutants`, `cargo-llvm-cov`, and the lint tools are under "Install the release" in `cargo orckales skill setup`.

## Reference documents

Print one with `cargo orckales docs <name>`.

| Name | Read it when |
| --- | --- |
| `glossary` | A term is not clear. Each term has one meaning. |
| `checklist` | You need a requirement. It is the complete list, by id. |
| `api` | You write code against `orckales-core`, or need a whole oracle file and where it goes. |
| `gaps` | You run the gap check or read its report. |
| `law-block` | You write or rewrite the law block of an oracle file. |
| `law-worksheet` | You work out a potential law before you propose it. |
| `model-styles` | You choose a style for the model. Each style has an example. |
| `guide` | You need a technique that makes an oracle strong, or must say what an oracle is. |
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

## Rules that hold in every task

- Production output is evidence. The authority of a law is a contract document or a recorded decision.
- The model predicts without production, and only the check judges.
- Close every gap: with an observation, a law, a history, or a work bound, or by removing the code.
- An oracle file holds properties only. Plain tests live in other files.
