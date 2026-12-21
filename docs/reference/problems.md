---
description: Problems you may hit, and what to do about each
---

# Problems you may hit

Open this document when one of these happens. Each entry says what to do, and what to tell the developer.

For the flags, the output, and the classes of the gap check, run `cargo orckales docs gaps`. For the failure messages of the library, run `cargo orckales docs api`.

## Installs

**Cargo says `no such command: orckales`.** The CLI is not installed, or its directory is not on `PATH`. Install it with `cargo install --locked orckales-cli`. The binary is `cargo-orckales`, and cargo puts it in `~/.cargo/bin` by default.

**The gap check says `refused cargo-mutants is not installed`.** Run `cargo install --locked cargo-mutants`, and run the gap check again.

**The gap check says that `orckales-core` writes another evidence protocol.** The library and the CLI come from different releases. Install the `orckales-cli` of the version that the `orckales-core` dependency names: `cargo install --locked orckales-cli --version <version>`.

**The toolchain of the repository is older than Rust 1.85.** The crate `orckales-core` uses the 2024 edition, which an older toolchain cannot build. This is the developer's decision. Tell them that the oracle needs Rust 1.85 or later, and that a newer toolchain builds their own code too. Offer to raise the toolchain and then run their suite, to show whether it still passes. Raise it only after they agree.

**The dependency changes `Cargo.lock`.** The dev-dependency adds `orckales-core`, proptest, proptest-state-machine, serde, and serde_json, with their own dependencies. Tell the developer in one line as you add it.

**Production must count work or report a state.** That needs `orckales-core` in `[dependencies]`, with `default-features = false`, which builds neither proptest nor serde. A new dependency of production is the developer's decision, so ask first. Until they agree, report reach from `reached` or from the driver, and tell them that a mutant which only removes a fast path stays open as a `not-observed` gap.

**An install fails.** Show the error in a line or two, say what you think caused it, and ask before you try anything that changes more than the oracle needs. Once the install works, go on from where you were. The findings and the approved laws still stand, so do not probe or propose again.

**Lint.** The command `cargo orckales lint` needs `cargo-dylint` and `dylint-link`. They come when the setup of the repository is finished, so leave them out of a first session. If the repository's own lint covers the oracle file, run it on the file, correct what it reports there, and leave its configuration as it is.

## Builds

**The compiler says `expected Calibrated<_>, found Property<...>`.** The property has no calibration. Add `.calibrate_trace(...)` or `.calibrate_driver(...)` after the `Property { ... }` value.

**The compiler says that the trait bound `Serialize` is not satisfied.** An observation, or a value given to `differs`, is a type of your own. Build the data with `orckales_core::serde_json::json!`, or derive `Serialize` from the export of `orckales-core`. Put `#[derive(orckales_core::serde::Serialize)]` and `#[serde(crate = "orckales_core::serde")]` on the type. Without that attribute, the compiler says that it cannot find the crate `serde`.

**The package has only a binary target.** A file under `tests/` cannot import from a binary. Make the oracle file a test module inside the crate: `src/<name>_oracle.rs`, declared in `src/main.rs` with `#[cfg(test)] mod <name>_oracle;`. It then sees private items, so keep the model away from them, and tell the developer. Moving the logic into a library target is a production change, and the developer decides it.

**An oracle file in a subdirectory of `tests/` never runs.** Cargo builds `tests/<name>.rs` and `tests/<directory>/main.rs` only. Declare the file as a module in `tests/<directory>/main.rs`, or move it to `tests/<name>_oracle.rs`.

**Two oracle files need the same model or helper.** Each file directly under `tests/` is a crate of its own. Put the shared code in `tests/<directory>/mod.rs`, and declare `mod <directory>;` in each oracle file. A shared file directly under `tests/` would become a test crate itself.

## Runs

**The oracle file does not compile.** The command `cargo test` stops at the build, and the gap check exits with 2 and says `refused the tests of package <package> do not build`. Its `fix` line names the log with the errors. Correct the oracle file, and run again. This is the oracle's own setup, not a finding. Say so in a line.

**A unit named `registration` fails.** The runtime refused the property before any history ran. The `difference:` line names the problem, such as an empty field of the law record, an `owns` entry that is not a `.rs` file, no fixed seed, a declared state that no constructed history enters, or a calibration that selects a history the property does not have. Correct the property. This is setup, not a finding.

**A test panics with `belongs to a generated source, not an enumerated one`.** The methods `runs`, `fixed_seeds`, `bases`, `constructed`, and `fixed` apply to `Histories::generated` only. Remove the call. An enumerated source runs every history.

**The unit `determinism` fails.** The same history gave two different traces, or two different work counts. Find what changes between two runs:

- An observation holds a `HashSet`, or a list made from a `HashMap`. Record a sorted `Vec`, a `BTreeSet`, or a `BTreeMap`.
- Production keeps state from one history to the next: a `static`, a cache, a file, or a counter. Start production from a fresh state in each call of the driver.
- The driver or production reads a clock, a random source, or the environment. Give that value through the history.
- Threads or tasks race. Make the driver control their order.

**Many mutants are `not-judged`, and nothing that the contract promises changed.** The gap check compares a hash of the traces of each unit between the baseline and the mutant. An observation that changes from process to process, such as an address, a temporary path, a time, or a process id, makes a mutant look as if it changed the trace. Remove that value from the trace, or record only what the contract promises about it.

**A failure says `a driver crash`.** Production or the driver panicked, and no law rejected the trace that the panic cut short. When the contract owes or forbids that panic, record it as an observation with `caught`, and let a law decide. When the driver calls production wrongly, correct the driver. That is setup, not a finding.

**A failure says `a model crash`.** The model or the check panicked. Common causes are arithmetic that passes a limit, and a model that expects a whole trace. A driver that panics cuts its trace short, so the model and the check must accept any prefix of a trace.

**A failure says `the campaign stopped`.** The strategy rejected too many values, for example in a `prop_filter`. Build legal values directly, so that the strategy rejects none.

**A failure says `the strategy panicked`.** The code of the strategy panicked while it generated a history, for example a `prop_map` that cuts a text at a fixed index when the text is shorter. No law judged that history. The `difference:` line names the seed and the panic. Correct the strategy, so that it gives a legal history for every value it draws. This is setup, not a finding. When the strategy panics while a failing history shrinks, the report keeps that first failure. Its counterexample may not be the smallest, and the regressions file does not get it. The `replay:` line still repeats it.

**A failure says that a sequence written by hand breaks a precondition.** A `Sequence::new(..)` of a constructed or a fixed history holds a call that the `preconditions` of its `ReferenceStateMachine` forbid in that state. The `difference:` line names the transition and the state. Correct the sequence, or correct `preconditions` when the contract permits the call. This is setup, not a finding.

**A calibration fails with `the history fails before the wrong answer is planted`.** The history that the calibration is bound to fails under the law that the message names, before any wrong answer. On unchanged production during RED, the defect causes it: each calibration bound to a history that the defect breaks fails with it, and it passes after the fix. Check that the message names the adopted law of the defect. If it names another law, the history or the model is wrong, and that is setup.

**A failure says that `work` is declared, but no history counted any work.** Call `orckales_core::work::tick()` where production does the work that the bound limits. Work counts only on the thread that runs the driver, and the same holds for a state probe.

**A run passes or fails as the code of another checkout does.** Two Git worktrees of one repository share a target directory, for example through `CARGO_TARGET_DIR`. Cargo can then take the test binary of the other worktree as fresh, and the run shows nothing about this checkout. Give each worktree a target directory of its own, and run again.

**A passing test prints no `orckales:` lines.** The test runner hides the output of a passing test. Run `cargo test -p <package> -- --nocapture`.

**The random campaign fails, and the next run does not.** The failure printed a `replay:` line with its seed, and it left the history in the regressions file next to the oracle file. Replay it, keep the counterexample as a fixed history with `.fixed(name, history, &[])`, and commit the regressions file. Under the gap check this case is the gap `random-only-kill`, with the same instruction.

## The gap check

**It exits with 2.** The run was refused. Its last lines are `refused`, `fix`, and `done refused`. Do what the `fix` line says.

**It exits with 3.** The tool broke. Report it with the `error.log` that the `done` line names. Leave the oracle as it is.

**The summary says `provisional`, or mutants are `blocked`.** An oracle file fails with no mutant active. The `baseline` lines at the start show each failing unit with its counterexample and its `replay:` line. A blocked mutant waits until one of its owners passes. During a defect fix, this failure is the expected RED.

**A mutant is `timeout`.** The tests of its owners did not end within the limit, which is 5 times the time of the baseline and at least 20 seconds. If the tests are only slow, give a longer limit with `--timeout <seconds>`. If production does not end under the mutant, make the driver bound its run and record that the run did not end, so that a law rejects it. The driver bounds a run by a count, never by the clock:

- When each repetition of the loop calls something that the driver gives production, such as a storage, a clock, or an event source, let the fake count the calls. Past a bound that no legal history reaches, it refuses the call with an error, and the driver records the refusal. For example, a fake storage that refuses the 17th listing of a folder ends each mutant of `while write_files_again(..) > 0 {}` that lists the folder on each pass, and the law on the result of the call rejects the refusal.
- When the loop calls nothing that the driver controls, the driver cannot end it. An example is `while pending() > 0 {}` under the mutant `replace pending -> usize with 1`. A thread with a deadline reads the clock and leaks the thread, and the driver may do neither. Propose to the developer an adjacent form of the code in which each repetition calls a dependency that the driver controls, for example with the loop inside the function that lists the folder. That is a production change, and the developer decides it.

**A mutant is `does-not-apply`.** The check did not run an authored mutant. Its `find` text does not occur exactly once in its `source`, its `source` is no file of the package, or the package does not build with its `replace` text. The message of the gap says which, and a build error is in `authored/<id>/build.log` in the report directory. Correct the file of the mutant, and run it again with `--only authored:<id>`.

**A source file still holds an authored mutant after a run.** The system killed the run before it restored the file. Run the gap check again with the same `--out`. It restores the file first and prints a `note restored` line. The original content is in `journal.json` in the report directory.

**The run takes too long.** Each mutant runs the tests of its owners once. Run named mutants again with `--only <id>`, check one production file with `--source <file>`, check with one property with `--property <id>`, or run more mutants at a time with `--jobs <n>`. A run with `--only`, `--source`, or `--property` is partial, and its output says so. Finish with a run without them. Keep every history and every state. Lower `runs` before you remove a dimension of the grammar, and give the reason, because a lower budget is a weakening.

**A `note` line says `unowned`.** A file that the run checked has code that no property owns, so nothing judged its mutants. Add that code to the `owns` list of the property whose law covers it, or report it as outside the oracle.

**A `note` line says that mutants of code that the features do not build are left out.** A `cfg` attribute takes that code out of the build with the features of this run, so no mutant there can change what runs. To judge that code, run the check with the features that build it, such as `--features passkey` or `--all-features`. A package with code under `feature = "x"` and under `not(feature = "x")` needs a run with each.

**A `note` line says that no mutant is in a function of an `owns` path.** The path after `#` matches no function of that file. Check its spelling against the function, the type, or the module in the source.

**A gap stays `not-observed` although every history gives the same result with and without the mutant.** cargo-mutants can make a change that no history can observe, such as `<` to `<=` where both branches return the same value. First look for a history on which the results differ. If the contract shows that none exists, this is a framework bug. Stop work on that gap, and report the mutant id and the evidence. A form of the code without the redundant decision would remove the mutant, but that is a production change, and the developer decides it. Hiding the code from cargo-mutants is an exit.

## Probes

A probe lives in a scratch package outside the repository. The package depends on the code by path, and each probe is one file in `src/bin/`:

```sh
cd "$(mktemp -d)" && cargo init --vcs none --name probe
```

```toml
[dependencies]
<package> = { path = "<repository>/<package directory>" }
```

```rust
// src/bin/slug_edges.rs
use orckales_demo::slug::slugify;

fn main() {
    for input in ["", "-", "a--b", "Ab C", "é"] {
        println!("{input:?} gives {:?}", slugify(input));
    }
}
```

Run it with `cargo run --quiet --bin slug_edges`. Keep each probe and its output.

**The probe builds other versions of the dependencies than the repository.** A scratch package resolves its own `Cargo.lock`. Copy the `Cargo.lock` of the repository into the scratch package before the first build. Cargo then keeps the locked versions.

**The probe uses another toolchain than the repository.** A `rust-toolchain.toml` applies only inside its own directory tree. Copy it into the scratch package.

**The first build is slow.** The scratch package builds the code and its dependencies again. Use one scratch package for every probe of the session.

**The package has no library target.** A scratch package cannot depend on a binary. Run the binary itself with chosen arguments and input, as a user would, with `cargo run -p <package> -- <arguments>`.

**The probe needs a private item.** A probe sees only the public items of the library. A finding that only an internal call shows may be unreachable, so reproduce it through the public API, and leave the visibility of the item as it is.

**The API is behind a cargo feature.** Enable the feature on the path dependency, with `features = ["<feature>"]`, as the tests of the repository do.

**The API is async.** Add the runtime that the tests of the repository use to the scratch package, and block on each call.

**A probe needs another crate from the repository.** Add the crate to the `[dependencies]` of the scratch package. With the copied `Cargo.lock`, cargo picks the version that the repository uses.
