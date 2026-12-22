# Overview

Orckales is an oracle testing toolkit for Rust. This page covers the purpose, the stack, the key concepts, and the entry points.

A test states a law, predicts the result with an independent model, runs real production through a driver, and lets only the check judge. A gap check then changes the production code with cargo-mutants and reports each change that no law rejects.

## Tech stack

Orckales is written in Rust and builds on four existing Rust tools. The site is a separate Node project.

| Layer | Technology |
| --- | --- |
| Language | Rust, edition 2024, stable toolchain from [[rust-toolchain.toml]] |
| History generation and shrinking | `proptest` 1.12 |
| Call sequences | `proptest-state-machine` 0.9, sequential only |
| Mutation engine | `cargo-mutants` 27.1, run as a child process |
| Coverage | `cargo-llvm-cov` 0.9, run as a child process, optional |
| Lints | `dylint` 6, on the nightly toolchain that [[crates/orckales-lints/rust-toolchain.toml]] pins |
| Command line | `clap` 4 |
| Docs site | Blume 2, built with pnpm and Node, served as Workers Static Assets on Cloudflare. See [[website]] |
| Knowledge base | lat.md, checked with `lat-core check` |
| CI | Depot CI on Linux, [[.depot/workflows/ci.yml]] and [[.depot/workflows/release.yml]] |

## Architecture style

Orckales is a Cargo workspace with one library, one binary, and one lint library. The two halves share no memory.

The library runs inside the tests of the user's package. The binary is a cargo subcommand that runs those tests and cargo-mutants as child processes. They talk through evidence lines that the library writes to stderr and the binary reads from logs. See [[architecture#Data flow#Evidence]].

## Key concepts

The glossary at [[docs/reference/glossary.md]] owns the definition of each term. This list names the terms that the rest of the vault uses most.

- **law**: the promise that a property enforces.
- **oracle**: the model, the driver, and the check of one or more laws.
- **history**: the input of one run of an oracle.
- **calibration**: a planted wrong answer that the check must reject.
- **reach**: the proof that histories enter the declared states.
- **gap**: owned production code that can change with no law rejecting the change.
- **work bound**: the limit that rejects a change which only does more work.

## Entry points

Each crate has one file where reading starts.

| Entry point | File | Purpose |
| --- | --- | --- |
| Library | [[crates/orckales-core/src/lib.rs]] | The public API and the `oracle_property!` macro |
| Runtime | [[crates/orckales-core/src/run/mod.rs#run]] | Executes one property as units |
| Binary | [[crates/orckales-cli/src/main.rs]] | The commands `gaps`, `skill`, `docs`, and `lint` of `cargo orckales` |
| Lints | [[crates/orckales-lints/src/lib.rs]] | The four oracle lints |
| Site | [[site/blume.config.ts]] | The docs site and its landing page |
