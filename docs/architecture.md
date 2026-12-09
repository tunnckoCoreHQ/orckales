---
updated: 2026-12-09
---

# Architecture

> Last updated: 2026-12-09

Orckales has two halves that run in different processes. The library runs oracle properties inside `cargo test`. The binary runs the gap check around `cargo test` and cargo-mutants. This file covers how a property runs, how the gap check runs, and what the two halves send to each other.

## System Overview

A user writes an oracle file with `orckales-core` and declares each property with `oracle_property!`, which expands to one `#[test]`. `cargo test` runs the property as units and fails with the law, the minimal counterexample, and a replay command.

`cargo orckales gaps` runs the same tests once with no mutant active, then lets cargo-mutants change the production code one mutant at a time, with the same seed. For each mutant it reads which units failed and why, and it gives the mutant a class. With `--mutants`, it then applies each authored mutant to its source file in the package, one at a time, runs the tests of the owners itself, and restores the file.

## Component Map

| Component | Location | Responsibility |
| --- | --- | --- |
| Oracle API | `crates/orckales-core/src/{oracle,property,histories,calibration,sequence,trace,verdict}.rs` | The types a property is written with |
| Runtime | `crates/orckales-core/src/run/` | Judges each history, runs a property as units, and writes the records and the failure report |
| Ambient counters | `crates/orckales-core/src/ambient.rs` | Work counts and state probes that production code reports |
| Evidence | `crates/orckales-core/src/evidence.rs` | The records of a run, as JSON lines |
| Gap check | `crates/orckales-cli/src/gaps/` | Baseline, mutant selection, the cargo-mutants run, the authored mutants, classes, coverage, the report |
| Skills | `crates/orckales-cli/src/skill.rs` | Prints the skills built into the binary, and writes pointers to them |
| Reference documents | `crates/orckales-cli/src/docs.rs` | Lists and prints the reference documents built into the binary |
| Lint runner | `crates/orckales-cli/src/lint.rs` | Starts `cargo dylint` with the oracle lints |
| Lints | `crates/orckales-lints/src/lib.rs` | Four pre-expansion lints for oracle files |

## Data Flow

### One property under `cargo test`

```
oracle_property!(name, property)
  → run(property, site)                         crates/orckales-core/src/run/mod.rs
    → registration: the record, the histories, and the calibrations are valid
    → fixed seed <n>        one proptest campaign for each fixed seed
    → constructed: <name>   the constructed history over each base, with reach
    → fixed: <name>         each fixed history
    → random seed           one campaign with a new seed or PROPTEST_RNG_SEED,
                            its run budget times ORCKALES_RUNS_MULTIPLIER
    → calibration: <name>   the clean run, then the wrong answer
    → determinism           sampled histories run twice
  ← panic with the law record and each failing unit
```

For one history, `Judge` in `run/judge.rs` opens the ambient window, calls `driver`, closes the window, then calls `model` and `check`. A driver panic cuts the trace. A law that rejects the cut trace is the failure. A cut trace that every law accepts is a driver crash. A `Sequence` written by hand that breaks a precondition of its state machine refuses every read with a panic and leaves a note for the thread. `judge_with` in `run/judge.rs` takes that note and fails the history with a framework error, whatever the driver and the check did.

### The gap check

```
cargo orckales gaps                              crates/orckales-cli/src/gaps/mod.rs
  → Workspace::locate      cargo metadata        workspace.rs
  → OutDirectory::prepare  the file lock on <out>/lock, then the files of the run before are removed   out.rs
  → journal::recover       restores the source file that a killed run left with an authored mutant in it
  → authored::load         --mutants: one authored mutant from each `*.json` file
  → baseline::run          cargo test --tests, ORCKALES_EVIDENCE=1, PROPTEST_RNG_SEED=<seed>
      ← evidence lines on stderr → baseline.jsonl
  → subjects::collect      cargo mutants --list --json                       cargo_mutants.rs
                           the functions and calls of the package           source.rs
                           the owners of each mutant: by `owns`, by call     ownership.rs
                           the place and the owners of each authored mutant, then --only
  → campaign::run          one `cargo mutants` for each owner that judges: --re <its mutants> -- --exact <its test>
                           with ORCKALES_BASELINE=<baseline.jsonl>
      ← mutants/<n>/mutants.out/outcomes.json and one log for each mutant, read as they appear
  → authored::run          for each authored mutant: journal, patch in place, cargo test --no-run,
                           cargo test -- --exact <test> for each owner, restore
      ← authored/<id>/build.log and test-<n>.log
  → classify               one class for each mutant and for each `excluded` entry
  → coverage::reclassify   only when a mutant is `not-observed`: one `cargo llvm-cov` for each of its owners, -- --exact <its test>
                           with no mutant active, ORCKALES_EVIDENCE=1, PROPTEST_RNG_SEED=<seed>
      ← coverage/<n>/lcov.info: the mutant becomes `unreached` when its line has no hit for every owner
  → report::finish         results.json, summary.md, the summary and gap lines
```

### An authored mutant in place

cargo-mutants builds its mutants in a copy of the package. The check applies an authored mutant to the package itself, so the source file is wrong while the mutant runs. Three parts keep that safe:

- `journal::Applied` writes `<out>/journal.json` with the path and the original content before it changes the file. It writes the content back when `restore` is called, and when it is dropped: an error, a signal, a reader that went away, and a panic all leave through its `Drop`.
- `journal::recover` runs at the start of every run. A journal that it finds is from a run that the system killed, and it restores that file first.
- `OutDirectory::prepare` takes the file lock on `<out>/lock`, which keeps a second run from the same report directory, and so from the same journal. The kernel releases the lock when the process ends.

The build and the tests of an authored mutant use `Run::cargo_test`, the command of the baseline, in the target directory of the workspace. The restore is a plain write, so the file gets a new modification time and cargo builds it again.

### Evidence

With `ORCKALES_EVIDENCE` set, `run` writes one `Record::Property` and one `Record::Unit` for each unit to stderr, each on a line that starts with `orckales-evidence: `. Each line is one write, so lines of parallel tests do not mix. libtest does not capture these writes, so they reach the log of a passing test too. A unit record holds the outcome, the work count, and a hash of every trace. Only a violation names a law: `Outcome::Violation` holds it, and a line whose fields `outcome` and `law` disagree is not a record.

With `ORCKALES_BASELINE` set, the run is a mutant run. It reads the baseline work counts for the work bound, it skips the calibration and determinism units, and each campaign stops at its first failure. `evidence.rs` owns the baseline file: `baseline_text` writes it for the binary and `baseline_records` reads it for the library. A line that is not a record fails the unit `registration`, so a damaged file cannot turn the work bound off without a word.

## Key Abstractions

### `Oracle`

- **What**: the trait with `model`, `driver`, `check`, and `reached`.
- **Where**: `crates/orckales-core/src/oracle.rs`
- **Used by**: every oracle file, and `run/judge.rs`.
- **Why it matters**: the signatures keep the jobs apart. The driver gets an `Observer` and returns nothing, so it cannot judge. Only `check` returns a `Verdict`.

### `Calibrated`

- **What**: a `Property` with at least one calibration. `oracle_property!` takes this type only.
- **Where**: `crates/orckales-core/src/calibration.rs`
- **Used by**: `run` and every oracle file.
- **Why it matters**: a property without a calibration does not compile as an oracle property.

### `Judge`

- **What**: the judgment of one history: its trace, its work, the states it entered, and at most one failure.
- **Where**: `crates/orckales-core/src/run/judge.rs`
- **Used by**: every unit in `run/units.rs`, for the driver of the oracle, for a mutant driver, and for a corrupted trace.
- **Why it matters**: one place decides which failure a history gets. A model crash after a driver crash is a driver crash. The verdict of a law comes before a driver crash, and a driver crash comes before a reach failure.

### Unit

- **What**: one named part of a run of a property, with a route that says whether a failure in it replays. The units `registration` and `work bound` run no history, and their route is `no history`.
- **Where**: `Unit` in `crates/orckales-core/src/run/units.rs`, `UnitRecord` and `Route` in `crates/orckales-core/src/evidence.rs`
- **Used by**: the failure report and the gap check.
- **Why it matters**: the gap check compares each unit of a mutant run with the unit of the same name in the baseline.

### `Ownership`

- **What**: which properties answer for a place in the source. A property answers for the functions that its `owns` entries name, and for every function that those reach through calls.
- **Where**: `crates/orckales-cli/src/gaps/ownership.rs`
- **Used by**: `subjects.rs`, for each mutant and for each `mutants::skip` attribute.
- **Why it matters**: a mutant with no owner is not judged, and a mutant with two owners waits for the run of each.

### `Class`

- **What**: what the gap check concludes about one mutant, or about owned code that a `mutants::skip` attribute hides from the check.
- **Where**: `crates/orckales-cli/src/gaps/classify.rs`
- **Used by**: `campaign.rs`, `authored.rs`, `coverage.rs`, and `report.rs`.
- **Why it matters**: only `killed` and `unviable` are not gaps. The order of the tests in `gap` decides the class when more than one applies. `coverage.rs` then decides between `not-observed` and `unreached`.

### `Line` and `Output`

- **What**: `Line` has one variant for each kind of output line of the gap check, and the variant holds the facts of the line. `Under` is a line of a failing unit under its `baseline fail` line. `Output` is where the lines go: `StandardOutput` in the binary, and `Collector` in a unit test.
- **Where**: `crates/orckales-cli/src/gaps/protocol.rs`
- **Used by**: each step of the gap check that tells the user something, through the `output` of `Run`.
- **Why it matters**: `protocol.rs` is the only place that gives a line its kind and its form. The cause and the correction of a refusal, and the message of an error, are sentences that the step writes in a `Stop`. The tests of `protocol.rs` compare the kinds of `Line` with the table of output lines in `crates/orckales-cli/references/gaps.md`, so a kind that only one of the two has fails `cargo test`.

### `OutDirectory`

- **What**: the report directory of a gap check, locked for the run, with one method for each file and each directory of the baseline, the copy check, the runs of cargo-mutants, and the report.
- **Where**: `crates/orckales-cli/src/gaps/out.rs`
- **Used by**: `mod.rs`, `baseline.rs`, `campaign.rs`, `cargo_mutants.rs`, `authored.rs`, `coverage.rs`, and `report.rs`.
- **Why it matters**: `OutDirectory::prepare` takes the lock of the directory, then removes the files of the run before it by the same names. A new run keeps the directory `build`, the file `lock`, and a journal that waits for its restore.

## External Dependencies

| Dependency | Purpose | Integration Point |
| --- | --- | --- |
| proptest | Strategies, the runner, shrinking, regression files | `crates/orckales-core/src/run/units.rs`, `histories.rs` |
| proptest-state-machine | Legal call sequences and their shrinking | `crates/orckales-core/src/sequence.rs` |
| cargo-mutants | The mutants, their builds, and their test runs | `crates/orckales-cli/src/gaps/cargo_mutants.rs` |
| cargo-llvm-cov | The line coverage of the owner tests. Optional: without it no mutant is `unreached` | `crates/orckales-cli/src/gaps/coverage.rs` |
| dylint | Loading and running the lint library | `crates/orckales-cli/src/lint.rs`, `crates/orckales-lints/` |

## Architectural Decisions

- **Existing engines**: Orckales builds on proptest, proptest-state-machine, cargo-mutants, and dylint. See [ADR-0001](adr/0001-build-on-existing-rust-tools.md).
- **What kills a mutant**: only a law's verdict in a unit that replays. See [ADR-0002](adr/0002-only-a-law-verdict-that-replays-kills-a-mutant.md).
- **Calibration at compile time**: calibrations are methods that turn a `Property` into a `Calibrated`. See [ADR-0003](adr/0003-calibrations-are-methods-on-the-property.md).
- **Skills and reference documents in the binary**: both are part of `cargo-orckales`, each has its own command, and `skill --write` writes pointers. See [ADR-0006](adr/0006-skills-and-reference-documents-have-a-command-each.md).
- **Oracle files by content**: a file is an oracle file when it declares a property. See [ADR-0005](adr/0005-an-oracle-file-is-known-by-its-content.md).

## Changes Log

- 2026-12-08: Initial documentation
- 2026-12-08: The reference documents have their own command, by ADR-0006
- 2026-12-08: A hand-written `Sequence` that breaks a precondition fails its history as a framework error
- 2026-12-08: `ORCKALES_RUNS_MULTIPLIER` multiplies the run budget of the random campaign
- 2026-12-08: The gap check runs authored mutants in place, with a journal and a lock on the report directory
- 2026-12-08: `cargo_mutants.rs` and `ownership.rs` in the gap check, one run for each owner, and the baseline file under `evidence.rs`
- 2026-12-09: The gap check measures coverage with cargo-llvm-cov, for the class `unreached`
- 2026-12-09: The runtime as the folder `run/`, the route `no history`, the law of a violation in `Outcome`, the class `excluded`, and `OutDirectory`, `Line`, and `Output` in the key abstractions
- 2026-12-09: `OutDirectory::prepare` takes the lock of the report directory, and `Line` has the notes of the journal and of coverage
- 2026-12-09: Releases go to crates.io, so the decision on git-tag releases is gone, and the ADR on the commands of skills and reference documents is ADR-0006
