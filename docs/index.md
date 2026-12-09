---
description: Oracle testing for Rust. You state a law of your code, and Orckales proves that your tests enforce it.
sidebar:
  label: Introduction
---

# Orckales

A law is a promise of the code that a reader could check from an observation. An oracle enforces a law with four parts that keep their jobs apart:

- The model predicts the result without production.
- The driver runs real production and records what a caller can see.
- The check compares the two. Only the check can fail a law.
- A calibration plants a wrong answer that the check must reject.

The gap check then changes your production code, one mutant at a time, and reports each change that no law rejects.

## The parts of Orckales

Orckales is one product in three parts.

| Part | What it is |
| --- | --- |
| `orckales-core` | The library that you write an oracle file with. |
| `cargo orckales` | The cargo subcommand: the gap check, the lints, the skills, and the reference documents. |
| `orckales_lints` | The lints that keep an oracle file to properties only. |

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

## Where to go next

| You want to | Read |
| --- | --- |
| Install the tools | [Install](guide/install.md) |
| See a whole property and its failure output | [Write a property](guide/property.md) |
| Find the code that no law judges | [Run the gap check](guide/gap-check.md) |
| Know each command | [Commands](guide/commands.md) |
| Give the work to a coding agent | [Coding agents](guide/agents.md) |
| Learn what an oracle is, and what makes one strong | [Oracle guide](reference/guide.md) |
| Look a term up | [Glossary](reference/glossary.md) |

## Limits

- Call sequences are sequential. Orckales does not generate concurrent schedules.
- The gap check runs on Unix systems, and CI tests it on Linux.
- The gap check builds the package with its default features, unless a flag names other features.
- Ownership does not follow calls. A helper belongs to a property only when an `owns` entry names its file or its path.
