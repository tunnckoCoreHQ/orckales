---
updated: 2026-12-09
---

# Orckales

> Last updated: 2026-12-09

Orckales is an oracle testing toolkit for Rust. A test states a law, predicts the result with an independent model, runs real production through a driver, and lets only the check judge. A gap check then changes the production code with cargo-mutants and reports each change that no law rejects. This file covers the purpose, the stack, and the entry points.

## Tech Stack

| Layer | Technology |
| --- | --- |
| Language | Rust, edition 2024, stable toolchain from `rust-toolchain.toml` |
| History generation and shrinking | `proptest` 1.12 |
| Call sequences | `proptest-state-machine` 0.9, sequential only |
| Mutation engine | `cargo-mutants` 27.1, run as a child process |
| Coverage | `cargo-llvm-cov` 0.9, run as a child process, optional |
| Lints | `dylint` 6, on the nightly toolchain that `crates/orckales-lints/rust-toolchain.toml` pins |
| Command line | `clap` 4 |
| CI | Depot CI on Linux, `.depot/workflows/ci.yml` |

## Architecture Style

Orckales is a Cargo workspace with one library, one binary, and one lint library. The library runs inside the tests of the user's package. The binary is a cargo subcommand that runs those tests and cargo-mutants as child processes. The two halves share no memory. They talk through evidence lines that the library writes to stderr and the binary reads from logs.

## Key Concepts

- **law**: the promise that a property enforces. See [GLOSSARY.md](../GLOSSARY.md).
- **oracle**: the model, the driver, and the check of one or more laws. See [GLOSSARY.md](../GLOSSARY.md).
- **history**: the input of one run of an oracle. See [GLOSSARY.md](../GLOSSARY.md).
- **calibration**: a planted wrong answer that the check must reject. See [GLOSSARY.md](../GLOSSARY.md).
- **reach**: the proof that histories enter the declared states. See [GLOSSARY.md](../GLOSSARY.md).
- **gap**: owned production code that can change with no law rejecting the change. See [GLOSSARY.md](../GLOSSARY.md).
- **work bound**: the limit that rejects a change which only does more work. See [GLOSSARY.md](../GLOSSARY.md).

## Entry Points

| Entry Point | File | Purpose |
| --- | --- | --- |
| Library | `crates/orckales-core/src/lib.rs` | The public API and the `oracle_property!` macro |
| Runtime | `crates/orckales-core/src/run/mod.rs` | `run`, which executes one property as units |
| Binary | `crates/orckales-cli/src/main.rs` | `cargo orckales gaps`, `skill`, `docs`, and `lint` |
| Lints | `crates/orckales-lints/src/lib.rs` | The four oracle lints |

## Changes Log

- 2026-12-08: Initial documentation
- 2026-12-08: The binary has the `docs` command
- 2026-12-09: The gap check measures coverage with cargo-llvm-cov
- 2026-12-09: The runtime is the folder `run/`
- 2026-12-09: CI runs on Depot CI
