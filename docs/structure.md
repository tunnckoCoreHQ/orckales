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
│   │       ├── calibration.rs      # `Calibrated`, `HistoryRef` and the history it selects, the calibrate methods
│   │       ├── sequence.rs         # `Sequence` and `sequences`, on proptest-state-machine
│   │       ├── trace.rs            # `Observer`, `Trace`, `Observation`, `caught`
│   │       ├── verdict.rs          # `Verdict`, `Violation`, `differs`, `violation`
│   │       ├── ambient.rs          # `work::tick`, `work::add`, `probe`, for production code
│   │       ├── evidence.rs         # The evidence records and their line format
│   │       ├── run/                # The runtime, one file for each of its three jobs
│   │       │   ├── mod.rs          # `run`, `Site`, the settings of a run, the kinds of failure
│   │       │   ├── judge.rs        # One history: the driver, the model, the check, and the failure that comes first
│   │       │   ├── units.rs        # The units, their order, shrinking, calibration, determinism, the work bound
│   │       │   └── report.rs       # The evidence records of a run and the failure report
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
│   │   │       ├── protocol.rs     # Each kind of output line, where the lines go, and the ways a run stops
│   │   │       ├── process.rs      # Child processes, process groups, signals
│   │   │       ├── workspace.rs    # The package under check, from `cargo metadata`
│   │   │       ├── out.rs          # The out directory and the name of each file in it
│   │   │       ├── baseline.rs     # The tests with no mutant active
│   │   │       ├── cargo_mutants.rs # cargo-mutants: its commands, its files, its exit codes
│   │   │       ├── source.rs       # The functions, calls, probe calls, and skip attributes of the package
│   │   │       ├── ownership.rs    # Which properties answer for a place in the source
│   │   │       ├── subjects.rs     # The mutants of the checked files, sorted by who judges them
│   │   │       ├── campaign.rs     # One run of cargo-mutants for each owner, read as it goes
│   │   │       ├── classify.rs     # The class of each mutant
│   │   │       └── report.rs       # `results.json`, `summary.md`, the last lines
│   │   ├── clippy.toml             # No `println!` or `print!` in the crate
│   │   ├── skills/                 # The agent skills, built into the binary
│   │   ├── references/             # The reference documents, built into the binary
│   │   └── tests/
│   │       ├── skill.rs            # `skill` through the real binary
│   │       ├── docs.rs             # `docs` through the real binary
│   │       ├── gaps.rs             # `gaps` through the real binary, on the weak fixture
│   │       ├── lint.rs             # `lint` through the real binary (ignored by default)
│   │       └── fixtures/
│   │           ├── weak/           # A crate whose oracles are weak on purpose
│   │           ├── scoped/         # Two properties that reach the same function
│   │           ├── calls/          # Ownership through calls, probe-only code, a skip attribute
│   │           └── outside/        # A crate that does not build in a copy, with `greeting.txt`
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
| `crates/orckales-core/src/run/units.rs` | Runs a property: the units, their order, shrinking, calibration, determinism, the work bound |
| `crates/orckales-core/src/run/judge.rs` | Judges one history, and decides which failure it gets when more than one applies |
| `crates/orckales-core/src/evidence.rs` | The contract between the library and the binary: `Record`, `PROTOCOL`, `MARKER`, the baseline file, the rules of a route and of an `owns` entry, the outcome of a unit with the law of a violation, the name of an outcome in a report, the replay command, and `Fnv1a`, the hash that a trace hash and an id of the gap check come from |
| `crates/orckales-cli/src/gaps/mod.rs` | The order of a gap check and its exit codes |
| `crates/orckales-cli/src/gaps/protocol.rs` | Every output line of the gap check: its kind, its facts, and its text |
| `crates/orckales-cli/src/gaps/classify.rs` | Which class a mutant gets, and the message of each gap |
| `crates/orckales-cli/src/gaps/ownership.rs` | Which properties answer for a mutant, by `owns` entry and by call |
| `crates/orckales-cli/src/gaps/cargo_mutants.rs` | Everything the gap check asks of cargo-mutants and reads from it |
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
- Only `HistoryRef::select` in `calibration.rs` finds the history that a `HistoryRef` names. `property.rs` asks it whether a calibration selects a history, and `run/units.rs` asks it for the history to corrupt.
- In `orckales-core/src/run`, only `judge.rs` calls the model, the driver, and the check of an oracle. `units.rs` runs the units and writes no record. `report.rs` turns a finished unit into its record and into the failure report. `mod.rs` joins the three behind `run`.
- In `orckales-cli/src/gaps`, only `protocol.rs` gives an output line its text. A step makes a `Line` or an `Under` from the facts of the line, and gives it to the `Output` of the run. `StandardOutput` prints the line in the binary, and `Collector` keeps it in a unit test.
- Only `gaps/out.rs` names the files and the directories that a gap check writes in the out directory. The other modules ask `OutDirectory` for each path. The files that cargo-mutants names stay in `cargo_mutants.rs`.
- Only `gaps/process.rs` starts child processes. A child that ends at once goes through `process::output`, so an interrupt is the reason a run stops, and never the failure of the child that the interrupt ended.
- Only `gaps/cargo_mutants.rs` knows the flags, the files, and the exit codes of cargo-mutants. `campaign.rs` decides which mutants each owner tests and when a mutant has every result.
- Only `gaps/ownership.rs` decides which properties answer for a place in the source. `subjects.rs` asks it, and `source.rs` gives it the functions and their calls.
- A file of the package has one name in the gap check, relative to the package. `Workspace::file` in `gaps/workspace.rs` gives it for each `owns` entry and each `--source`, however the path is written.
- Every command of `orckales-cli` names its exit codes with the constants of `gaps/protocol.rs`. `skill.rs` and `docs.rs` print through `document.rs`, which ends the command with the exit code 141 when the reader of the output is gone. `crates/orckales-cli/clippy.toml` makes clippy refuse `println!` and `print!` in the crate, because both panic when that reader is gone.

## Changes Log

- 2026-12-08: Initial documentation
- 2026-12-08: `docs.rs` and `document.rs` for the `docs` command, and one set of exit code names
- 2026-12-09: `cargo_mutants.rs` and `ownership.rs` in the gap check, `source.rs` and the fixtures `scoped` and `calls` in the tree, `clippy.toml` of `orckales-cli`
- 2026-12-09: The runtime is the folder `run/`, with one file for each of its three jobs
- 2026-12-09: `HistoryRef::select` is the one lookup of the history that a `HistoryRef` names
- 2026-12-09: `evidence.rs` owns the rule that only a violation names a law
- 2026-12-09: `evidence.rs` owns `Fnv1a`, the one hash of the trace hashes and of the ids of the gap check
- 2026-12-09: `out.rs` in the gap check, the one owner of the names in the out directory
- 2026-12-09: `protocol.rs` is the one owner of the text of an output line
