---
name: orckales-setup
description: Finish setting up a Rust repository for oracles with Orckales. Install the release, add the oracle lints, write the agent instructions, make the oracle skills findable by coding agents, and run the first oracle through the gap check. Use when the developer wants to keep the work of a first session (a commit, or a pull request), when a repository adopts Orckales, or when it upgrades the installed release. Its install, file-placement, and first-oracle sections also cover the minimal setup that a first session needs.
---

# Finish setting up a repository for oracles

You are setting up oracle testing in this repository. Do the steps in order. Ask the developer before each step that writes outside the repository. When no developer is available, choose the default this skill gives, record each choice in your report, and continue. That default covers setup questions only. Potential laws have no default. Propose them, report them, and stop.

This skill has two uses. A first session, which `cargo orckales skill explore` runs, uses four parts of it: step 2 without the lint tools, the part of step 3 on where oracle files go, the oracle file in step 6, and the commands in step 7. Finishing the setup uses all of it. That usually starts after a first session, when the developer wants to keep the work as a commit or a pull request. If there is no oracle yet, run `cargo orckales skill explore` first.

Setup ends when one oracle passes on production and the gap check leaves no gap open in that oracle's own contract, unless the developer decides otherwise. A stated limit does not close a gap. Setup does not end when the tools are installed.

## 1. Read the repository

Find out, and tell the developer:

- Whether the repository is one package or a workspace. For a workspace, ask which package to start in. Every command below takes `-p <package>`.
- The Rust toolchain: `rust-toolchain.toml`, the `rust-version` field, and the version that CI uses. `orckales-core` uses the 2024 edition, so it needs Rust 1.85 or later. If the repository pins an older toolchain, tell the developer, and do not change it. With no developer present, report the mismatch as a blocker.
- Where production source lives, usually `src/`, and where the tests are.
- The features that the code under test needs. The gap check has no feature flag and builds the package with its default features. An oracle behind another feature is not judged there, so report it.
- How the repository checks its code: `cargo fmt`, `cargo clippy`, and the commands that CI runs.
- Whether `rustup` is installed and the machine has network access. The oracle lints need both (step 3).
- Whether git ignores `target/`. The gap check writes its report under `target/orckales/`.
- Which coding agents the developer works with. Look for `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, and `.codex/`, and ask.

## 2. Install the release

Nothing is on crates.io. Install from the Orckales repository at the tag of the release. Add the library to the package that holds the code under test:

```toml
[dev-dependencies]
orckales-core = { git = "https://github.com/tunnckoCoreHQ/orckales", tag = "v0.1.0" }
```

Install the commands. They go to cargo's bin directory, outside the repository, and each one takes a few minutes to build:

```sh
cargo install --locked --git https://github.com/tunnckoCoreHQ/orckales --tag v0.1.0 orckales-cli
cargo install --locked cargo-mutants
cargo install --locked cargo-llvm-cov             # optional: the gap check needs it for the class `unreached`
rustup component add llvm-tools-preview           # optional: cargo-llvm-cov needs it
cargo install --locked cargo-dylint dylint-link   # only for `cargo orckales lint`
```

Tell the developer the versions installed: `cargo orckales --version` and `cargo mutants --version`.

- The new dependency changes `Cargo.lock`. Keep the change with the oracle.
- `orckales-core` exports the `proptest`, `proptest_state_machine`, `serde`, and `serde_json` that it runs on. Write strategies, state machines, and observations with those exports, such as `orckales_core::proptest::prelude::*`, also when the repository has its own proptest. Then the oracle uses the versions that the runtime uses.
- Production code depends on `orckales-core` only when it counts work or reports a state (`cargo orckales skill design`, steps 5 and 8). That line turns the default features off, so it builds neither proptest nor serde. It adds a call to production code, so ask the developer first:

  ```toml
  [dependencies]
  orckales-core = { git = "https://github.com/tunnckoCoreHQ/orckales", tag = "v0.1.0", default-features = false }
  ```

**To upgrade,** change the tag in every `Cargo.toml` line and in the `cargo install` command, to the same new tag. The gap check refuses a library whose evidence protocol differs from its own. Then replace the block of step 4, and rerun the gap check (step 7). To refresh the pointers of step 5, delete the pointer files that `--write` wrote and run it again, because it skips a file that exists.

## 3. Configure

Each `oracle_property!` is one `#[test]`, so `cargo test` and CI run the oracles with the rest of the suite. There is no test config to add.

**Where oracle files go.** An oracle file is a Rust file in which a line starts with `oracle_property!` or `orckales_core::oracle_property!`. Name it `tests/<subject>_oracle.rs` by convention, and put it under `tests/`, because an integration test sees only the public API:

- `tests/slug_oracle.rs` is a test target by itself. Its property `slug_text` is the test `slug_text`.
- `tests/oracles/slug.rs` is a module. Declare it in `tests/oracles/main.rs` with `mod slug;`. All the modules there build into one test target, and the test is `slug::slug_text`.
- A law about a private item needs an oracle inside the crate, in a file of its own such as `src/slug_oracle.rs`, declared with `#[cfg(test)] mod slug_oracle;`.

The oracle lints apply to oracle files only, and they know one by that line, not by its name. Keep each property in a file apart from production code and from plain tests, or the lints report those tests. The gap check finds a property by running the tests of the package, so it finds one in any test target.

When the random campaign of a property fails, proptest writes a regressions file next to the oracle file, such as `tests/slug_oracle.proptest-regressions`, and later runs replay it first. Commit it with the oracle, and check that `.gitignore` does not exclude it.

**Lint.** `cargo orckales lint [-p <package>] [--manifest-path <path>]` runs the oracle lints through `cargo dylint`. The first run fetches the lints from the Orckales repository and builds them with a pinned nightly toolchain. Each lint is forbidden, so an `#[allow]` in the code cannot silence it.

| Lint | Reports, in an oracle file |
| --- | --- |
| `orckales_unit_test` | A plain test, such as a `#[test]` function. An oracle file holds properties only. |
| `orckales_disabled` | `#[ignore]` or `#[should_panic]`. |
| `orckales_raw_proptest` | `proptest! { }`, `prop_state_machine! { }`, or a hand-made `TestRunner`. Generated tests go through `oracle_property!`, which carries the law record, the calibrations, and reach. |
| `orckales_impure_model` | A clock, randomness, a sleep, or the environment inside `model`, `check`, or `reached` of an `impl Oracle`. |

Check that the lints are live once an oracle file exists. Add a plain `#[test] fn live() {}` to it, run the command, and confirm an `orckales_unit_test` error. Then remove the test. Before the first oracle file exists, do this check after step 6.

If the lints cannot run here, for example with no `rustup` or no network, lint is an environment limit. Report it with the reason, and do not work around it.

Keep the repository's own checks as they are. If `cargo fmt` or `cargo clippy` covers the oracle files, match its style.

## 4. Write the agent instructions

Add this block to whichever instruction file the repository uses: `AGENTS.md` or `CLAUDE.md`. If neither exists, create `AGENTS.md`. On an upgrade, replace everything between the markers and keep the rest of the file.

```md
<!-- BEGIN orckales (template 1) -->

## Oracle tests

This repository tests its design with Orckales. An oracle captures the code's design as laws and enforces them against an independent model. Work oracle first, production second.

**Who owns what.** The laws belong to the people who maintain this repository: what the code promises, the authority for each promise, and its limits. Propose a law, but do not adopt or change one without their approval. The production code that the oracles own is yours. Whenever you change it, write the fast, small version, as an optimizing compiler for the oracle would. Anything that keeps every oracle passing is allowed, so a big refactor is fine when it makes the code better. The oracle is the review. Keep the change in proportion to the task. Improve the code that the work touches, and when you see a larger win elsewhere, offer it.

**How the work goes.**

- **Probe first.** Before you propose anything, call the real code with small programs and show what they print. Every law and every finding comes with a probe that can be rerun.
- **Propose the laws, then build only the approved ones.** Each law is a "For every ..." sentence with where its promise is written: the docs, a test, or a maintainer's decision. A question that nobody has decided is fine. State it as a limit.
- **Red first, like TDD, but the oracle goes red.** A bug becomes a law and a history that fail on the unchanged code. Then fix production at once, and show the run going green.
- **Never weaken or quarantine an oracle.** No `#[ignore]`, no `#[should_panic]`, no loosened expectation, no `#[mutants::skip]`, and no switch that turns a check off.
- **Build the strongest model the laws need.** Compare every observable result they speak about. The model states the rule a user relies on, never the code's algorithm, even when the docs describe that algorithm. Give each law a calibration: a wrong answer that the check must reject.
- **Run the properties with `cargo test`, then run the gap check.** A failure prints the law, the smallest counterexample, and a `replay:` line. The gap check can take minutes. Start it in the background with its output in a log at a path of its own, never a fixed path under `/tmp`, and read the new lines every few seconds. Act on a failing baseline first. Stop a run only by the process ID you recorded, never by name.
- **Green is not done.** A gap is a change to the owned code that no law notices. There are no equivalent mutants, so never call one equivalent. Widen the histories or the check until the oracle sees it, and keep going until a bug or a design question turns up.
- **Report classes of bugs.** Give the rule broken, and the measured share of generated inputs that break it. Never call one minor.

**Skills.** Each command prints a skill. Read what it prints in full, and follow it.

- To explore an area of the code or the whole repository, find where an oracle would help, or propose a new one: `cargo orckales skill explore`.
- Before you create or change an oracle, or change production code that an oracle owns: `cargo orckales skill design`.
- Before you review oracle work: `cargo orckales skill review`.
- Before you act on review findings: `cargo orckales skill evaluate-review`.
- Run `cargo orckales lint` after you edit an oracle file. Fix every report.
- Oracle files: `<oracle file glob>`. Gap check: `<gap check command>`.

<!-- END orckales -->
```

If lint is an environment limit (step 3), replace the lint line with "Lint: not available here (<the reason>)." Fill in the two placeholders in step 7, once their values exist. A run that stops before step 7 leaves them in place, and its report says so.

In a workspace, put the block in the instruction file that the developer's agents read for the chosen package, and write the gap check command with its `-p <package>`.

## 5. Make the skills findable

The skills are part of the `cargo-orckales` binary, so an agent finds them through a pointer: a small skill file that says which command prints the real one. Offer the developer these choices. They can pick both.

| Choice | Writes | Use when |
| --- | --- | --- |
| **Instructions only** | Step 4's block | The developer's agents read the repository's instruction file. This is always done. |
| **Repository pointers** | A pointer skill per skill in `.agents/skills/`, and with `--claude` in `.claude/skills/` too | Everyone who clones the repository gets the skills. Commit them. |

Before you write repository pointers, check that git does not ignore their directories (`git check-ignore .agents/skills .claude/skills`). If one is ignored, tell the developer. They can commit the pointers in the other directory, or add an exception to `.gitignore`.

Write the pointers from the root of the repository:

```sh
cargo orckales skill --write            # .agents/skills/
cargo orckales skill --write --claude   # .agents/skills/ and .claude/skills/
```

The command prints `wrote <path>` or `skipped <path> (exists)` for each file. It never overwrites, so show the developer each skipped file and ask what to do with it. A pointer carries the skill's name and description and the command that prints it. It reads the installed release, so it does not go stale when the release changes.

## 6. Build the first oracle

Usually the oracle exists from the first session. Keep it, and continue with its gap check. If there is none, build it from the potential laws that the developer approved. Run `cargo orckales skill design`, and follow it from its first step.

This is one complete oracle file, for a function `slugify` whose doc comment promises the slug text. Use it for the shape of the parts. The design skill has the rules for each part.

```rust
//! This oracle owns the text that `slugify(input)` returns, checked on the
//! returned `String`. It owns `src/slug.rs`.
//!
//! ```text
//! slugify("Hello, World!")   // "hello-world", the words in lower case joined by "-"
//! slugify("--a--")           // "a", with no hyphen at an edge
//! slugify("already-a-slug")  // "already-a-slug"
//! ```
//!
//! The rest of the law block follows here, as the design skill describes it.

use my_crate::slug::slugify;
use orckales_core::proptest::prelude::*;
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};

const ALREADY_A_SLUG: &str = "already a slug";

struct SlugText;

impl Oracle for SlugText {
    type History = String;
    type Expected = String;

    /// The words of the input, joined by hyphens. It never calls `slugify`.
    fn model(&self, input: &String, _trace: &Trace) -> String {
        words(input).join("-")
    }

    /// Calls the real `slugify` and records what a caller gets.
    fn driver(&self, input: &String, observe: &mut Observer) {
        observe.observe("slug", slugify(input));
    }

    /// Compares the recorded slug with the model's. A trace with no slug
    /// differs too.
    fn check(&self, _input: &String, trace: &Trace, expected: &String) -> Verdict {
        differs("slug", "slug text", trace.first("slug"), Some(expected))
    }

    /// The declared states that this input entered.
    fn reached(&self, input: &String, _trace: &Trace, expected: &String) -> Vec<String> {
        if !input.is_empty() && input == expected {
            return vec![ALREADY_A_SLUG.to_string()];
        }

        Vec::new()
    }
}

/// The words of `input`: its runs of ASCII letters and digits, in lower case.
fn words(input: &str) -> Vec<String> {
    input
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

/// Inputs near the edges of a slug, then any text.
fn inputs() -> impl Strategy<Value = String> {
    prop_oneof!["[a-z0-9-]{0,12}", ".{0,16}"]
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
        histories: Histories::generated(inputs())
            .fixed_seeds(&[1, 2])
            .state(ALREADY_A_SLUG)
            .constructed("the words of the base as a slug", &[ALREADY_A_SLUG], |base| {
                let mut words = words(base);
                words.push("post".to_string());
                words.join("-")
            }),
        work: None,
    }
    .calibrate_trace(
        "another slug",
        "slug text",
        HistoryRef::Constructed("the words of the base as a slug"),
        |trace, _| trace.replace("slug", "another-slug"),
    )
);
```

- `oracle_property!(name, property)` declares one `#[test]` named `name`. If the gap check refuses with "has no oracle property", no test of the package declares one. That is a setup failure.
- A property runs only with a calibration. A `Property` with no `.calibrate_trace(...)` or `.calibrate_driver(...)` does not compile into a test.
- `id` is the property's stable name in failures and in the gap check. Each property of a package needs its own.
- An `owns` entry is a file of the property's own package, relative to that package, or a path in it, such as `src/memo.rs#Memo::get`. A path entry owns the functions whose path holds it. It does not follow calls, so a helper needs its own entry, or own the file. For a first oracle, own only the code that its laws cover.
- Only a law's verdict kills a mutant. A plain test in an oracle file kills nothing, and the lints report it. A mutant that makes production panic is a `crashed` gap until a law rejects what the driver recorded.

A first session fixes each bug the developer confirms right away, oracle first, and runs the gap check only when its oracle passes. When you finish the setup, do this instead. If the first oracle fails on unchanged production under an adopted law, it found a defect. The RED is the finding, so report it with its `replay:` line, and tell the developer. Never weaken the oracle to make it pass. While a unit of that oracle fails, the unit judges nothing, and the gap check's result is provisional. Follow the defect path in step 7 of `cargo orckales skill design` for the fix, then run the gap check again for a full result.

## 7. Run the gap check

Run `cargo orckales docs gaps` once and read it. It has every flag, output line, class, report file, and exit code. This step says how to run the check and what to act on first.

**Run the properties first.** `cargo test -p <package>` runs them all, and `cargo test -p <package> -- --exact <test>` runs one. A failure prints the law record, and for each failing unit its law, its checkpoint, the observed and the owed value, the smallest counterexample, and a `replay:` line. Add `-- --nocapture` to see one line per unit with its reach counts. Only this run tries a new random seed each time and writes the regressions file. The gap check does neither, because it runs the baseline and every mutant with one fixed seed.

**Then start the gap check in the background.** It builds and tests the package once for each mutant, so a run can take minutes, and your shell may hand you its output only when it ends. Send the output to a log, and record the process ID:

```sh
LOG=$(mktemp "${TMPDIR:-/tmp}/orckales-gaps-$(basename "$PWD").XXXXXX")
cargo orckales gaps -p <package> > "$LOG" 2>&1 &
PID=$!
```

Every few seconds, read the lines that are new since you last looked, for example with `tail -n +<next line> "$LOG"`. The log holds protocol lines only. Each starts with `orckales: <kind>`, and detail lines are indented under the line they belong to. If your shell does not keep variables between commands, write the path and the process ID to a file in the probe's scratch directory, never to a shared fixed path.

**Act on results as they arrive,** in this order:

1. A `baseline fail` line, or a `blocked` line. Fix that oracle first. The indented lines give the failing unit, its law, its counterexample, and its `replay:` line. A failing unit judges nothing, a mutant whose owners all fail is blocked, and the result is provisional.
2. A `progress` line whose class is not `killed` or `unviable`. That mutant is a gap. Start on the first gaps while the run goes on.
3. The `done` line, which ends every run. After `done completed, <n> gaps, report <path>`, read `summary.md` at that path. It lists each gap under its function, with its owners and the one thing to do.

Stop the run early only when it is clearly wrong, for example a gap count far beyond what the oracle owns. Stop it by the process ID you recorded (`kill "$PID"`), and it ends with `done stopped`. Never stop it by name (`pkill -f orckales`, `killall`). That kills every matching process on the machine, including other people's and other agents' runs.

Other agents may run the gap check on the same machine at the same time. Give each run's log a path of its own, as above, and never a fixed path under `/tmp`. Two runs on one package of one checkout also share the report directory, `target/orckales/<package>/`, and the check refuses the second run while the first one runs. Give a second run its own directory with `--out <dir>`. A run with `--mutants` changes source files of the package while it runs, so never start a second check on that checkout, and do not build, test, or edit the package until its `done` line.

**Read the exit code.**

- **0.** The run completed. Work from its report. Gaps may remain.
- **1.** The run completed with gaps, and `--deny-gaps` was given. That flag is for CI. Offer the developer a CI job with it, and add one only if they agree.
- **2.** Refused. The run prints `refused <cause>` and one `fix <directive>`. Do what the `fix` line says, then run again.
- **3.** An error in a tool. The run prints `error <message>`, and `error.log` in the report directory has the output. Report it with that file, and do not change the oracle to get around it.
- **130 or 143.** A signal stopped the run.

**Narrow a run while you iterate.** `--only <id>` runs the named mutants again, `--source <file>` checks one production file, and `--property <id>` judges with one property. Each makes a partial run, and the `config` line, the `summary` line, and the report say so. Run the full check before you call gaps closed.

Each gap comes with one instruction. Follow it, and follow step 8 of `cargo orckales skill design` for what a gap means. There are no equivalent mutants and no exits. A surviving mutant shows only that the current histories did not expose that code. If you believe the code is dead, first rule out a missing history, observation, or law, as that step says. Removing it is a production change, so tell the developer, and rerun the properties and the gap check. If a gap can be neither killed nor removed, stop work on that gap and report its id and evidence to the developer.

A gap can also be a gap-check bug. The check reports a change as unnoticed, but the same change applied by hand to a copy of the code makes the oracle fail. Show the developer the evidence. If they agree, report it at https://github.com/tunnckoCoreHQ/orckales/issues with that evidence, and go on. Do not rewrite production or the oracle to make it go away.

Now fill in the two placeholders in the instruction block: the oracle file glob and the gap check command you ran.

## 8. Report

Tell the developer:

- what was installed, with the release tag and the versions, and where the repository changed
- which pointers were written, and where
- the first oracle's law and its result
- the gap check's totals, and every gap left, grouped as:
  - open because the inputs that expose it lie outside the law's stated limits. Name those inputs, and recommend widening the grammar and the law. The developer decides. Do not count these as closed.
  - allowed alternatives, apart from the kills (step 8 of `cargo orckales skill design`)
  - limits of the gap check or of this environment, such as lint that cannot run here
  - unowned code in the checked files, and other contracts that a whole-file `owns` entry pulled in, listed as outside this oracle's scope
  - every other gap, with its instruction
- any defect the oracle found, with its witness

Do not call setup done while a gap is open in the oracle's own contract, unless the developer decides otherwise.
