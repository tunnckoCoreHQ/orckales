# Architecture

Orckales has two halves that run in different processes. This page covers how a property runs, how the gap check runs, and what the two halves send to each other.

The library runs oracle properties inside `cargo test`. The binary runs the gap check around `cargo test` and cargo-mutants.

## System overview

A user writes an oracle file with `orckales-core` and declares each property with `oracle_property!`. The macro expands to one `#[test]`.

The command `cargo test` runs the property as units, and a failure prints the law, the minimal counterexample, and a replay command.

The command `cargo orckales gaps` runs the same tests once with no mutant active. It then lets cargo-mutants change the production code one mutant at a time, with the same seed. For each mutant it reads which units failed and why, and it gives the mutant a class. With `--mutants`, it then applies each authored mutant to its source file in the package, one at a time, runs the tests of the owners itself, and restores the file.

## Component map

Each component has one location and one responsibility.

| Component | Location | Responsibility |
| --- | --- | --- |
| Oracle API | The files `oracle`, `property`, `histories`, `calibration`, `sequence`, `trace`, and `verdict` in [[crates/orckales-core/src]] | The types a property is written with |
| Runtime | [[crates/orckales-core/src/run]] | Judges each history, runs a property as units, and writes the records and the failure report |
| Ambient counters | [[crates/orckales-core/src/ambient.rs]] | Work counts and state probes that production code reports |
| Evidence | [[crates/orckales-core/src/evidence.rs]] | The records of a run, as JSON lines |
| Gap check | [[crates/orckales-cli/src/gaps]] | Baseline, mutant selection, the cargo-mutants run, the authored mutants, classes, coverage, the report |
| Skills | [[crates/orckales-cli/src/skill.rs]] | Prints the skills built into the binary, and writes pointers to them |
| Reference documents | [[crates/orckales-cli/src/docs.rs]] | Lists and prints the reference documents built into the binary |
| Lint runner | [[crates/orckales-cli/src/lint.rs]] | Starts `cargo dylint` with the oracle lints |
| Lints | [[crates/orckales-lints/src/lib.rs]] | Four pre-expansion lints for oracle files |
| Product documents | [[docs]] | The guide, the reference documents, and the skills. The binary embeds them, and the site publishes them. See [[website]] |

## Data flow

Data moves in one direction through each half. The two halves meet only in the evidence lines.

### One property under cargo test

The function [[crates/orckales-core/src/run/mod.rs#run]] executes one property as a fixed order of units, and it panics with the law record and each failing unit.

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

For one history, [[crates/orckales-core/src/run/judge.rs#Judge]] opens the ambient window, calls `driver`, closes the window, then calls `model` and `check`. A driver panic cuts the trace. A law that rejects the cut trace is the failure. A cut trace that every law accepts is a driver crash.

A [[crates/orckales-core/src/sequence.rs#Sequence]] written by hand that breaks a precondition of its state machine refuses every read with a panic and leaves a note for the thread. The method `judge_with` of [[crates/orckales-core/src/run/judge.rs#Judge]] takes that note and fails the history with a framework error, whatever the driver and the check did.

A panic of the strategy is no verdict either. The method `campaign` and the function `sample` of [[crates/orckales-core/src/run/units.rs]] catch it and fail the unit with a framework error that names the seed. When a history failed first and the strategy panics while proptest shrinks it, that first failure stays the failure.

### The gap check

The function [[crates/orckales-cli/src/gaps/mod.rs#run]] runs the steps of a gap check in this order.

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
                           cargo tree: the features of the run              workspace.rs
                           leaves out probe-only code and code that a `cfg` attribute takes out of that build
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

The gap check applies an authored mutant to the package itself, so the source file is wrong while the mutant runs. cargo-mutants builds its own mutants in a copy of the package.

Three parts keep the change in place safe:

- The type [[crates/orckales-cli/src/gaps/journal.rs#Applied]] writes `<out>/journal.json` with the path and the original content before it changes the file. It writes the content back when `restore` is called, and when it is dropped: an error, a signal, a reader that went away, and a panic all leave through its `Drop`.
- The function [[crates/orckales-cli/src/gaps/journal.rs#recover]] runs at the start of every run. A journal that it finds is from a run that the system killed, and it restores that file first.
- The method [[crates/orckales-cli/src/gaps/out.rs#OutDirectory#prepare]] takes the file lock on `<out>/lock`, which keeps a second run from the same report directory, and so from the same journal. The kernel releases the lock when the process ends.

The build and the tests of an authored mutant use the method `cargo_test` of [[crates/orckales-cli/src/gaps/mod.rs#Run]], the command of the baseline, in the target directory of the workspace. The restore is a plain write, so the file gets a new modification time and cargo builds it again.

### Evidence

The library writes one evidence line for each record of a run, and the binary reads the lines from the logs. [[crates/orckales-core/src/evidence.rs]] owns the format.

With `ORCKALES_EVIDENCE` set, `run` writes one `Record::Property` and one `Record::Unit` for each unit to stderr, each on a line that starts with `orckales-evidence: `. Each line is one write, so lines of parallel tests do not mix. libtest does not capture these writes, so they reach the log of a passing test too. A unit record holds the outcome, the work count, and a hash of every trace. Only a violation names a law: [[crates/orckales-core/src/evidence.rs#Outcome]] holds it, and a line whose fields `outcome` and `law` disagree is not a record.

With `ORCKALES_BASELINE` set, the run is a mutant run. It reads the baseline work counts for the work bound, it skips the calibration and determinism units, and each campaign stops at its first failure. The module `evidence.rs` owns the baseline file: [[crates/orckales-core/src/evidence.rs#baseline_text]] writes it for the binary and [[crates/orckales-core/src/evidence.rs#baseline_records]] reads it for the library. A line that is not a record fails the unit `registration`, so a damaged file cannot turn the work bound off without a word.

## Key abstractions

These are the types that the rest of the code is built around. Each entry says what the type is, who uses it, and why it matters.

### Oracle

The trait [[crates/orckales-core/src/oracle.rs#Oracle]] has the methods `model`, `driver`, `check`, and `reached`.

- **Used by**: every oracle file, and `run/judge.rs`.
- **Why it matters**: the signatures keep the jobs apart. The driver gets an `Observer` and returns nothing, so it cannot judge. Only `check` returns a `Verdict`.

### Calibrated

The type [[crates/orckales-core/src/calibration.rs#Calibrated]] is a `Property` with at least one calibration. The macro `oracle_property!` takes this type only.

- **Used by**: `run` and every oracle file.
- **Why it matters**: a property without a calibration does not compile as an oracle property.

### Judge

The type [[crates/orckales-core/src/run/judge.rs#Judge]] makes the judgment of one history: its trace, its work, the states it entered, and at most one failure.

- **Used by**: every unit in `run/units.rs`, for the driver of the oracle, for a mutant driver, and for a corrupted trace.
- **Why it matters**: one place decides which failure a history gets. A model crash after a driver crash is a driver crash. The verdict of a law comes before a driver crash, and a driver crash comes before a reach failure.

### Unit

A unit is one named part of a run of a property, with a route that says whether a failure in it replays.

The units `registration` and `work bound` run no history, and their route is `no history`. The runtime type is [[crates/orckales-core/src/run/units.rs#Unit]]. The record types are [[crates/orckales-core/src/evidence.rs#UnitRecord]] and [[crates/orckales-core/src/evidence.rs#Route]].

- **Used by**: the failure report and the gap check.
- **Why it matters**: the gap check compares each unit of a mutant run with the unit of the same name in the baseline.

### Ownership

The type [[crates/orckales-cli/src/gaps/ownership.rs#Ownership]] says which properties answer for a place in the source.

A property answers for the functions that its `owns` entries name, and for every function that those reach through calls.

A call reaches every function that its path can name, because the check reads the source and knows no types: `Type::from(value)` reaches the `from` of each `From` impl of `Type`. A qualified call `<Type as Trait<Argument>>::method` names the impl itself, so [[crates/orckales-cli/src/gaps/source.rs#Source#reached]] follows it only to the impls whose first trait argument has a name in common with `Argument`. When no impl does, it follows the call to every function of the name, so a path that the check cannot match never loses an owner.

- **Used by**: `subjects.rs`, for each mutant and for each `mutants::skip` attribute.
- **Why it matters**: a mutant with no owner is not judged, and a mutant with two owners waits for the run of each.

### Class

The type [[crates/orckales-cli/src/gaps/classify.rs#Class]] is what the gap check concludes about one mutant, or about owned code that a `mutants::skip` attribute hides from the check.

- **Used by**: `campaign.rs`, `authored.rs`, `coverage.rs`, and `report.rs`.
- **Why it matters**: only `killed` and `unviable` are not gaps. The order of the tests in `gap` decides the class when more than one applies. The module `coverage.rs` then decides between `not-observed` and `unreached`.

### Line and Output

The type [[crates/orckales-cli/src/gaps/protocol.rs#Line]] has one variant for each kind of output line of the gap check, and the variant holds the facts of the line.

The type [[crates/orckales-cli/src/gaps/protocol.rs#Under]] is a line of a failing unit under its `baseline fail` line. The trait [[crates/orckales-cli/src/gaps/protocol.rs#Output]] is where the lines go: [[crates/orckales-cli/src/gaps/protocol.rs#StandardOutput]] in the binary, and [[crates/orckales-cli/src/gaps/protocol.rs#Collector]] in a unit test.

- **Used by**: each step of the gap check that tells the user something, through the `output` of `Run`.
- **Why it matters**: the module `protocol.rs` is the only place that gives a line its kind and its form. The cause and the correction of a refusal, and the message of an error, are sentences that the step writes in a [[crates/orckales-cli/src/gaps/protocol.rs#Stop]]. The tests of `protocol.rs` compare the kinds of `Line` with the table of output lines in [[docs/reference/gaps.md]], so a kind that only one of the two has fails `cargo test`.

### OutDirectory

The type [[crates/orckales-cli/src/gaps/out.rs#OutDirectory]] is the report directory of a gap check, locked for the run.

It has one method for each file and each directory of the baseline, the copy check, the runs of cargo-mutants, and the report.

- **Used by**: `mod.rs`, `baseline.rs`, `campaign.rs`, `cargo_mutants.rs`, `authored.rs`, `coverage.rs`, and `report.rs`.
- **Why it matters**: the method `OutDirectory::prepare` takes the lock of the directory, then removes the files of the run before it by the same names. A new run keeps the directory `build`, the file `lock`, and a journal that waits for its restore.

## External dependencies

Orckales calls four Rust tools and one optional coverage tool. Each has one integration point.

| Dependency | Purpose | Integration point |
| --- | --- | --- |
| proptest | Strategies, the runner, shrinking, regression files | [[crates/orckales-core/src/run/units.rs]], [[crates/orckales-core/src/histories.rs]] |
| proptest-state-machine | Legal call sequences and their shrinking | [[crates/orckales-core/src/sequence.rs]] |
| cargo-mutants | The mutants, their builds, and their test runs | [[crates/orckales-cli/src/gaps/cargo_mutants.rs]] |
| cargo-llvm-cov | The line coverage of the owner tests. Optional: without it no mutant is `unreached` | [[crates/orckales-cli/src/gaps/coverage.rs]] |
| dylint | Loading and running the lint library | [[crates/orckales-cli/src/lint.rs]], [[crates/orckales-lints]] |

## Architectural decisions

The ADRs in [[adr]] hold the decisions. These are the ones that shape this page.

- **Existing engines**: Orckales builds on proptest, proptest-state-machine, cargo-mutants, and dylint. See [[0001-build-on-existing-rust-tools]].
- **What kills a mutant**: only a law's verdict in a unit that replays. See [[0002-only-a-law-verdict-that-replays-kills-a-mutant]].
- **Calibration at compile time**: calibrations are methods that turn a `Property` into a `Calibrated`. See [[0003-calibrations-are-methods-on-the-property]].
- **Skills and reference documents in the binary**: both are part of `cargo-orckales`, each has its own command, and `skill --write` writes pointers. See [[0006-skills-and-reference-documents-have-a-command-each]].
- **Oracle files by content**: a file is an oracle file when it declares a property. See [[0005-an-oracle-file-is-known-by-its-content]].
- **One folder of product documents**: the site and the binary publish the same files in `docs`. See [[0007-the-site-and-the-binary-publish-one-docs-folder]].
