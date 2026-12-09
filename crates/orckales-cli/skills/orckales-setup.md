---
name: orckales-setup
description: Set up a Rust repository for oracles with Orckales. Use when a repository adopts or upgrades Orckales, or the developer wants to keep the work of a first session.
---

# Finish setting up a repository for oracles

You set up oracle testing in this repository. Setup ends when one oracle passes on production and the gap check leaves no gap open in that oracle's own contract, unless the developer decides otherwise. Installed tools alone are not a finished setup, and a stated limit does not close a gap.

Do the steps in order. Each step ends with a line that starts with "Done when". Go on only when that line is true.

- **Ask first** before each step that writes outside the repository.
- **With no developer present,** take the default that the step gives, record each choice in your report, and continue. That default covers setup questions only. Potential laws have no default: propose them, report them, and stop.
- **With no oracle yet,** run `cargo orckales skill explore` first. Setup usually starts after a first session, when the developer wants to keep the work as a commit or a pull request.
- **In a first session,** `cargo orckales skill explore` uses step 2 only, without the lint tools.

## 1. Read the repository

Find out, and tell the developer:

- Whether the repository is one package or a workspace. For a workspace, ask which package to start in. Every command below takes `-p <package>`.
- The Rust toolchain: `rust-toolchain.toml`, the `rust-version` field, and the version that CI uses. `orckales-core` uses the 2024 edition, so it needs Rust 1.85 or later. If the repository pins an older toolchain, tell the developer, and leave the pin as it is. With no developer present, report the mismatch as a blocker.
- Where production source lives, usually `src/`, and where the tests are.
- The features that the code under test needs. The gap check builds the package with its default features unless a flag says otherwise. Report an oracle that sits behind another feature.
- How the repository checks its code: `cargo fmt`, `cargo clippy`, and the commands that CI runs.
- Whether `rustup` is installed and the machine has network access. The oracle lints need both (step 3).
- Whether git ignores `target/`. The gap check writes its report under `target/orckales/`.
- Which coding agents the developer works with. Look for `AGENTS.md`, `CLAUDE.md`, `.agents/`, `.claude/`, and `.codex/`, and ask.

**Done when** the developer has each of these eight facts, and you know the package to start in.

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

- The new dependency changes `Cargo.lock`. Keep the change with the oracle.
- Production code depends on `orckales-core` only when it counts work or reports a state. That line turns the default features off, so it builds neither proptest nor serde. It adds a call to production code, so ask the developer first:

  ```toml
  [dependencies]
  orckales-core = { git = "https://github.com/tunnckoCoreHQ/orckales", tag = "v0.1.0", default-features = false }
  ```

- If an install fails, the toolchain is older than Rust 1.85, or the package does not build with the new dependency, run `cargo orckales docs problems`.

**To upgrade,** change the tag in every `Cargo.toml` line and in the `cargo install` command, to the same new tag. The gap check refuses a library whose evidence protocol differs from its own. Then replace the block of step 4, and rerun the gap check (step 7). To refresh the pointers of step 5, delete the pointer files that `--write` wrote and run it again, because it skips a file that exists.

**Done when** `cargo orckales --version` and `cargo mutants --version` print a version, the package builds with the dependency, and the developer has both versions.

## 3. Configure

Each `oracle_property!` is one `#[test]`, so `cargo test` and CI run the oracles with the rest of the suite. There is no test config to add. The rules for where an oracle file goes are under "A whole oracle file" in `cargo orckales docs api`.

When the random campaign of a property fails, proptest writes a regressions file next to the oracle file, such as `tests/slug_oracle.proptest-regressions`. Commit it with the oracle, and check that `.gitignore` does not exclude it.

**Lint.** `cargo orckales lint [-p <package>] [--manifest-path <path>]` runs the oracle lints through `cargo dylint`. The first run fetches the lints from the Orckales repository and builds them with a pinned nightly toolchain. Each lint is forbidden, so an `#[allow]` in the code cannot silence it. The lints report four things in an oracle file: a plain test, `#[ignore]` or `#[should_panic]`, a raw proptest campaign, and a clock, randomness, a sleep, or the environment inside `model`, `check`, or `reached`.

Check that the lints are live once an oracle file exists. Add a plain `#[test] fn live() {}` to it, run the command, and confirm an `orckales_unit_test` error. Then remove the test. Before the first oracle file exists, do this check after step 6.

If the lints cannot run here, for example with no `rustup` or no network, lint is an environment limit. Report it with the reason, and work without it.

Keep the repository's own checks as they are. If `cargo fmt` or `cargo clippy` covers the oracle files, match its style.

**Done when** the live check showed an `orckales_unit_test` error and the test is removed again, or lint is reported as an environment limit with its reason.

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

**Done when** the instruction file holds the block between its markers.

## 5. Make the skills findable

The skills are part of the `cargo-orckales` binary, so an agent finds them through a pointer: a small skill file that says which command prints the real one. Step 4's block is one pointer, and it is always there. Offer the developer repository pointers too: a pointer skill for each skill in `.agents/skills/`, and with `--claude` in `.claude/skills/` as well. Everyone who clones the repository then gets the skills.

Before you write repository pointers, check that git does not ignore their directories (`git check-ignore .agents/skills .claude/skills`). If one is ignored, tell the developer. They can commit the pointers in the other directory, or add an exception to `.gitignore`.

Write the pointers from the root of the repository, and commit them:

```sh
cargo orckales skill --write            # .agents/skills/
cargo orckales skill --write --claude   # .agents/skills/ and .claude/skills/
```

The command prints `wrote <path>` or `skipped <path> (exists)` for each file. It never overwrites, so show the developer each skipped file and ask what to do with it.

**Done when** the developer chose, and each pointer they chose is written, or its skipped file is shown to them.

## 6. Build the first oracle

Usually the oracle exists from the first session. Keep it, and go on to step 7. If there is none, build it from the potential laws that the developer approved: run `cargo orckales skill design`, and follow it from its first step. For a first oracle, own only the code that its laws cover.

If the first oracle fails on unchanged production under an adopted law, it found a defect. The RED is the finding, so report it with its `replay:` line, and tell the developer. The oracle stays as strong as it is. Follow "To fix a defect" in `cargo orckales skill design` for the fix. While a unit of that oracle fails, the unit judges nothing, and the gap check's result is provisional.

**Done when** one oracle passes on production with `cargo test -p <package>`, and the lints of step 3 are live.

## 7. Run the gap check

Run `cargo orckales docs gaps` once and read it. It has every flag, output line, class, report file, and exit code.

1. **Run the properties first.** `cargo test -p <package>` runs them all, and `cargo test -p <package> -- --exact <test>` runs one. Add `-- --nocapture` to see one line per unit with its reach counts. Only this run tries a new random seed each time and writes the regressions file.
2. **Start the gap check in the background,** and act on its lines as they arrive, as "In the background" in that document says.
3. **Read the exit code.** The table is under "Exit codes" there. On 2, do what the `fix` line says, then run again. On 3, report the error with `error.log`, and leave the oracle as it is. Exit 1 needs `--deny-gaps`, which is for CI: offer the developer a CI job with it, and add one only if they agree.
4. **Close each gap** as "Close every gap" in `cargo orckales skill design` says. There are no equivalent mutants and no exits. Removing dead code is a production change, so tell the developer, and rerun the properties and the gap check.
5. **Report a gap-check bug.** A gap can be a bug of the gap check: it reports a change as unnoticed, but the same change applied by hand to a copy of the code makes the oracle fail. Show the developer the evidence. If they agree, report it at https://github.com/tunnckoCoreHQ/orckales/issues with that evidence, and go on. Production and the oracle stay as they are.
6. **Fill in the two placeholders** in the instruction block: the oracle file glob and the gap check command you ran.

**Done when** a full run ends with `done completed`, each gap in the oracle's own contract is closed or the developer decided on it, and the instruction block has no placeholder left.

## 8. Report

Tell the developer:

- what was installed, with the release tag and the versions, and where the repository changed
- which pointers were written, and where
- the first oracle's law and its result
- the gap check's totals, and every gap left, grouped as:
  - open because the inputs that expose it lie outside the law's stated limits. Name those inputs, and recommend widening the grammar and the law. The developer decides. These gaps are open, not closed.
  - allowed alternatives, apart from the kills
  - limits of the gap check or of this environment, such as lint that cannot run here
  - unowned code in the checked files, and other contracts that a whole-file `owns` entry pulled in, listed as outside this oracle's scope
  - every other gap, with its instruction
- any defect the oracle found, with its witness

**Done when** the report has each item, and it calls setup done only if no gap is open in the oracle's own contract, or the developer decided otherwise.
