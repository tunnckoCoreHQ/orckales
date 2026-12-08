---
updated: 2026-12-09
---

# Project Structure

> Last updated: 2026-12-09

The repository is a Cargo workspace. The published crates are under `crates/`, and a small crate under oracle tests is under `examples/`. Two packages stay outside the workspace on purpose: the lints, which need a nightly toolchain, and the weak fixture, which the gap check tests run on alone.

## Directory Tree

```
orckales/
├── Cargo.toml                      # The workspace: members, shared version and license
├── rust-toolchain.toml             # The stable toolchain of the workspace
├── crates/
│   ├── orckales-core/              # The library that oracle files are written with
│   │   └── src/
│   │       ├── lib.rs              # Public exports, features, `oracle_property!`
│   │       ├── oracle.rs           # The `Oracle` trait: model, driver, check, reached
│   │       ├── property.rs         # `Property`, `Law`, and the rules a property must meet
│   │       ├── histories.rs        # `Histories`: generated and enumerated sources, states
│   │       ├── calibration.rs      # `Calibrated`, `HistoryRef`, the calibrate methods
│   │       ├── sequence.rs         # `Sequence` and `sequences`, on proptest-state-machine
│   │       ├── trace.rs            # `Observer`, `Trace`, `Observation`, `float`, `caught`
│   │       ├── verdict.rs          # `Verdict`, `Violation`, `differs`, `violation`
│   │       ├── ambient.rs          # `work::tick`, `work::add`, `probe`, for production code
│   │       ├── evidence.rs         # The evidence records and their line format
│   │       ├── run.rs              # The runtime: units, shrinking, the failure report
│   │       └── tests.rs            # The tests of the runtime
│   ├── orckales-cli/               # The binary `cargo-orckales`
│   │   ├── src/
│   │   │   ├── main.rs             # The commands
│   │   │   ├── skill.rs            # `skill`: print, `--json`, `--write`
│   │   │   ├── docs.rs             # `docs`: list, print, `--json`
│   │   │   ├── document.rs         # What `skill` and `docs` share: a document and its output
│   │   │   ├── lint.rs             # `lint`: runs `cargo dylint` with the oracle lints
│   │   │   └── gaps/               # `gaps`: the gap check
│   │   │       ├── mod.rs          # Arguments, the order of the run, exit codes
│   │   │       ├── protocol.rs     # The output lines and the ways a run stops
│   │   │       ├── process.rs      # Child processes, process groups, signals
│   │   │       ├── workspace.rs    # The package under check, from `cargo metadata`
│   │   │       ├── baseline.rs     # The tests with no mutant active
│   │   │       ├── subjects.rs     # The mutants and the properties that own them
│   │   │       ├── campaign.rs     # One run of cargo-mutants, read as it goes
│   │   │       ├── authored.rs     # The authored mutants: their files, their places, their runs
│   │   │       ├── journal.rs      # The patch of one source file, and its restore
│   │   │       ├── classify.rs     # The class of each mutant
│   │   │       ├── coverage.rs     # The coverage of the owner tests, for the class `unreached`
│   │   │       └── report.rs       # `results.json`, `summary.md`, the last lines
│   │   ├── skills/                 # The agent skills, built into the binary
│   │   ├── references/             # The reference documents, built into the binary
│   │   └── tests/
│   │       ├── skill.rs            # `skill` through the real binary
│   │       ├── docs.rs             # `docs` through the real binary
│   │       ├── gaps.rs             # `gaps` through the real binary, on the weak fixture
│   │       ├── lint.rs             # `lint` through the real binary (ignored by default)
│   │       └── fixtures/
│   │           ├── weak/           # A crate whose oracles are weak on purpose
│   │           ├── authored/       # A crate with authored mutants in `mutants/`, one for each way one ends
│   │           ├── outside/        # A crate that does not build in a copy, with `greeting.txt`
│   │           └── unreached/      # A crate whose histories leave one branch out, with one authored mutant of it
│   └── orckales-lints/             # The dylint library, outside the workspace
│       ├── rust-toolchain.toml     # The nightly toolchain of the lints
│       ├── src/lib.rs              # The four lints
│       └── ui/                     # One UI test and its expected output for each lint
├── examples/demo/                  # A crate under oracle tests with no gap
├── docs/                           # This documentation and the ADRs
├── GLOSSARY.md                     # A link to `crates/orckales-cli/references/glossary.md`
└── .circleci/config.yml            # CI
```

## Key Files

| File | Role |
| --- | --- |
| `crates/orckales-core/src/run.rs` | Runs a property: the units, their order, shrinking, calibration, determinism, the work bound |
| `crates/orckales-core/src/evidence.rs` | The contract between the library and the binary: `Record`, `PROTOCOL`, `MARKER` |
| `crates/orckales-cli/src/gaps/mod.rs` | The order of a gap check and its exit codes |
| `crates/orckales-cli/src/gaps/classify.rs` | Which class a mutant gets, and the message of each gap |
| `crates/orckales-cli/src/gaps/journal.rs` | The only code that changes a source file of the package under check, and the code that restores it |
| `crates/orckales-cli/src/skill.rs` | The list of skills in the binary |
| `crates/orckales-cli/src/docs.rs` | The list of reference documents in the binary |
| `crates/orckales-cli/references/glossary.md` | The terms. The root `GLOSSARY.md` links to it |
| `crates/orckales-lints/src/lib.rs` | What an oracle file is, and the four lints |
| `examples/demo/tests/slug_oracle.rs` | A whole property over a pure function, with a work bound |
| `examples/demo/tests/memo_oracle.rs` | A whole property over call sequences |

## Module Boundaries

- `orckales-core` depends on no other crate of the workspace.
- `orckales-cli` depends on `orckales-core` with the `evidence` feature only. It reads records, and it never runs an oracle.
- `orckales-lints` depends on neither. It finds oracle files by their text.
- `examples/demo` and the fixtures under `crates/orckales-cli/tests/fixtures` depend on `orckales-core` by path. The production code of the demo uses it with `default-features = false`.
- In `orckales-cli/src/gaps`, only `protocol.rs` prints output lines, and only `process.rs` starts long child processes. Only `journal.rs` writes to a source file of the package under check.
- Every command of `orckales-cli` names its exit codes with the constants of `gaps/protocol.rs`. `skill.rs` and `docs.rs` print through `document.rs`, which ends the command with the exit code 141 when the reader of the output is gone.

## Changes Log

- 2026-12-08: Initial documentation
- 2026-12-08: `docs.rs` and `document.rs` for the `docs` command, and one set of exit code names
- 2026-12-08: `float` in `trace.rs`
- 2026-12-08: Added `authored.rs`, `journal.rs`, and the `authored` fixture
- 2026-12-09: `coverage.rs` for the class `unreached`, and the fixture `unreached`
