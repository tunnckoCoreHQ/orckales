---
description: "The gap check: its flags, output lines, classes, files, and exit codes"
---

# The gap check

The command `cargo orckales gaps` answers one question: which owned production code can change while no law rejects the change. It runs cargo-mutants on the code that the properties own, and it runs the authored mutants that `--mutants` gives it. Each mutant runs against the tests of its owners only, with one fixed seed. The result names the law that rejected each mutant, and it names each gap with the one thing to do about it.

A gap is owned production code that a mutant changed while no law rejected the change on a route that replays, or owned code that a `mutants::skip` attribute hides from the check. There is no list of accepted gaps. Close a gap with an observation, a law, a history, or a work bound, or remove the code.

## Run it

```sh
cargo orckales gaps
cargo orckales gaps -p my-package
cargo orckales gaps --source src/slug.rs --property slug-text
cargo orckales gaps --mutants mutants
cargo orckales gaps --mutants mutants --only m18e960e2,authored:forget-the-cap
cargo orckales gaps --deny-gaps
```

It needs `cargo-mutants` on the path: `cargo install --locked cargo-mutants`. It runs on Unix systems, and CI tests it on Linux.

It measures coverage with `cargo-llvm-cov` when that tool is on the path: `cargo install --locked cargo-llvm-cov`, and `rustup component add llvm-tools-preview`. The tool is optional. Without it, no mutant gets the class `unreached`.

| Flag | Meaning | Default |
| --- | --- | --- |
| `--manifest-path <PATH>` | The `Cargo.toml` of the package or of its workspace. | The current directory. |
| `-p`, `--package <NAME>` | The package to check. | The package of the current directory, or the only package. |
| `--source <FILE>` | A production file to check, relative to the package. The paths `src/slug.rs`, `./src/slug.rs`, and the absolute path of that file name the same file. Repeat it for more files. | Every file that a property owns. |
| `--property <ID>` | A property to check with, by id. Repeat it for more properties. | Every property. |
| `--mutants <DIR>` | A directory of authored mutants, one `*.json` file for each. See "Authored mutants". | No authored mutant. |
| `--only <ID>` | A mutant to run again, by the id that a `gap` line or `results.json` gives it. Repeat it, or separate the ids with commas. | Every mutant. |
| `-F`, `--features <FEATURES>` | The features of the package to build with, separated by commas. | The default features. |
| `--all-features` | Build with every feature of the package. | Off. |
| `--no-default-features` | Build without the default features of the package. | Off. |
| `--seed <N>` | The seed of the random campaign, for the baseline and every mutant. | `1869767531` |
| `--out <DIR>` | Where the report goes. | `target/orckales/<package>` |
| `-j`, `--jobs <N>` | How many mutants cargo-mutants tests at a time. With more than 1, each job compiles the dependencies for itself. Authored mutants always run one at a time. | 1 |
| `--timeout <SECONDS>` | The seconds the tests of one mutant may run. | 5 times the baseline, and at least 20. |
| `--deny-gaps` | Exit with 1 when the run completes with gaps. Use it in CI. | Off. |

### In the background

The check builds and tests the package once for each mutant, so a run can take minutes, and a shell may hand you its output only when the run ends. Send the output to a log at a path of its own, and record the process ID:

```sh
LOG=$(mktemp "${TMPDIR:-/tmp}/orckales-gaps-$(basename "$PWD").XXXXXX")
cargo orckales gaps -p <package> > "$LOG" 2>&1 &
PID=$!
```

Every few seconds, read the lines that are new since you last looked, for example with `tail -n +<next line> "$LOG"`. The log holds the output lines only. If your shell does not keep variables between commands, write the path and the process ID to a file in a scratch directory of your own.

Act on the lines as they arrive, in this order:

1. A `baseline fail` line, or a `blocked` line. Correct that oracle first. The indented lines give the failing unit, its law, its counterexample, and its `replay:` line. See "Provisional results".
2. A `progress` line whose class is not `killed` or `unviable`. That mutant is a gap. Start on the first gaps while the run goes on.
3. The `done` line, which ends every run. After `done completed, <n> gaps, report <path>`, read `summary.md` at that path.

Stop a run early only when it is clearly wrong, for example with a gap count far beyond what the oracle owns. Stop it by the process ID you recorded (`kill "$PID"`), and it ends with `done stopped`. Never stop a run by name (`pkill -f orckales`, `killall`). That kills every matching process on the machine, including the runs of other people and other agents.

Other agents may run the check on the same machine at the same time. Give the log of each run a path of its own, never a fixed path under `/tmp`. Two runs on one package of one checkout also share the report directory, and the check refuses the second run while the first one runs. Give a second run its own directory with `--out <dir>`. A run with `--mutants` is the exception: it changes source files of the package, so that checkout takes no second run until the `done` line, as "Authored mutants" says.

The flags `--only`, `--source`, and `--property` make a partial run, and "Partial runs" says how its output shows that. Use one while you iterate, and finish with a full run before you call the gaps closed.

## What it does

1. It takes the lock of the report directory. While a run has the lock, a second run with the same report directory is refused.
2. It restores the source file of a run that was killed while an authored mutant was in the file, when the report directory holds the journal of such a run.
3. It reads the authored mutants of `--mutants`. A file that is not an authored mutant refuses the run.
4. It builds the tests of the package. A build failure refuses the run.
5. It runs the baseline: every test target of the package with no mutant active, with `ORCKALES_EVIDENCE=1` and the seed. Each property writes its law record and one record for each unit.
6. It lists the mutants of the package with cargo-mutants, and it reads the source of the package to find the functions that owned code calls. It keeps the mutants that a property owns. It leaves out the mutants of probe-only code and the mutants of code that the features of the run do not build. It finds the place and the owners of each authored mutant.
7. It runs cargo-mutants once for each property that owns a mutant, with the same seed and with the baseline records. A run gives its mutants the test of that one property and no other test. A test of another oracle cannot decide how a mutant ends, and a test that does not end cannot hide the verdict of another owner. Every run builds in the directory `build`, so the dependencies compile once.
8. It applies each authored mutant in place in the package, one at a time, runs the test of each of its owners, and restores the source file.
9. It classifies each mutant.
10. When a mutant is `not-observed`, it measures the coverage of the owner tests, and each such mutant in code that no history reaches becomes `unreached`. See "Coverage".
11. It writes `results.json` and `summary.md`, and prints the result.

## Ownership

A property answers for the code in its `owns` list. An entry is a source file relative to the package, such as `src/slug.rs`, or a path inside the file, such as `src/memo.rs#Memo::get`, `src/memo.rs#Memo`, or `src/slug.rs#is_slug`.

- A file entry owns every mutant in the file.
- A path entry owns a mutant when the path is a run of whole `::` segments of the function that holds the mutant. Generic parameters do not count: `Memo<K, V>::get` matches `Memo::get`, `Memo`, and `get`. A method of a trait impl is named by its type, so `fmt` of `impl Display for Slug<T>` is `Slug::fmt`. A short path matches wherever it appears: `#get` owns every function named `get` in the file.
- A property that owns a function also owns the functions that the function reaches, in every file of the package. The check follows a reference that names its target by a path: `helper(..)`, `module::helper(..)`, `Self::helper(..)`, `self.helper(..)`, `Type::new(..)`, and a function passed by name. It follows the `use` items of the file.
- A call `Type::from(value)` reaches the `from` of every `From` impl of `Type`, because the check does not know the type of `value`. A qualified call `<Type as From<Argument>>::from(value)` reaches only the impl of `From<Argument>`, when the source has an impl whose trait argument has the same path, after the `use` items. With no such impl, it reaches every `from` of `Type`. The same holds for each generic trait: the first type argument of the trait selects the impl.
- A mutant with more than one owner runs once for each owner. A law verdict of any owner kills it.
- A mutant in a selected file that no property owns is unowned. The check does not judge it. It prints a `note unowned` line and lists the mutant in the report.

The check reads the source and knows no types. It does not follow a method call on a value other than `self`, a trait object, or a macro that builds the call. Name such a function in `owns`. A file that holds a reached function is checked too, and its other functions show as unowned.

## Code that the check leaves out or names

- **Probe-only code.** The arguments of `orckales_core::probe`, `work::add`, and `work::tick` report to the oracle and change no behavior of production. The check judges no mutant inside such a call, and one `note` line gives their count.
- **Code that the features do not build.** A `cfg` attribute that names features, such as `#[cfg(not(feature = "passkey"))]`, takes code out of a build with other features. A mutant there changes nothing that runs, so no law can reject it. The check asks `cargo tree` which features the flags of the run enable for the package. It judges no mutant in a function, an `impl`, a `trait`, or an inline module whose `cfg` attribute those features make false, or in a file whose `#![cfg]` attribute they make false, and one `note` line gives their count. Check that code in a run with the features that build it. A condition that the features do not decide, such as `unix` or `target_arch = "wasm32"`, keeps its code in the check: `#[cfg(all(feature = "s3", unix))]` leaves code out only when `s3` is off.
- **`mutants::skip`.** cargo-mutants makes no mutant of code under this attribute. On owned code the attribute is a gap of class `excluded`, because the check judged nothing there.
- **`.cargo/mutants.toml`.** The check does not read it. A file there cannot take a mutant out of the check.

## Authored mutants

A mutant of cargo-mutants is a small edit, such as a replaced function body or a changed operator. cargo-mutants does not delete a call, change the order of two statements, or write a plausible wrong implementation. An authored mutant is such a change, written as a patch by a person or an agent. Someone other than the author of the oracle writes the most useful ones. Each mutant names its author, and the report shows the name.

The flag `--mutants <DIR>` names a directory. Each `*.json` file in it is one authored mutant: a JSON object with these six text fields and no other field. No field is empty.

```json
{
  "id": "forget-the-cap",
  "source": "src/fare.rs",
  "find": "cents.min(CAP)",
  "replace": "cents",
  "intent": "a ride costs more than the cap",
  "author": "the review of 2026-12-08"
}
```

| Field | Meaning |
| --- | --- |
| `id` | The name of the mutant: letters, digits, `-`, and `_`. The check calls the mutant `authored:<id>`. No two files have the same id. |
| `source` | The file to change, relative to the package. A path that leaves the package is refused. |
| `find` | Text that occurs exactly once in `source`. It can have line breaks. |
| `replace` | The wrong code that takes the place of `find`. It is not the same text as `find`. |
| `intent` | What the mutant gets wrong, on one line. The output lines show it as the change of the mutant. |
| `author` | Who wrote the mutant, on one line. The files `results.json` and `summary.md` show it. |

The place of an authored mutant is the one occurrence of `find`. Its owners are the owners of the function at that place, by the rules of "Ownership". With no owner the mutant is unowned, and a `note unowned` line names it. When every owner fails in the baseline, it is `blocked`. With `--source`, only the authored mutants of the named files run.

cargo-mutants cannot apply a patch, so the check applies each authored mutant itself, after the runs of cargo-mutants:

1. It writes the original content of the source file to `journal.json` in the report directory. Then it writes the file with `replace` in the place of `find`.
2. It builds the tests of the package with the cargo command of the baseline, in the target directory of the package, not in `build`.
3. It runs the test of each owner in a run of its own, with the evidence environment, the seed, and the time limit of the runs of cargo-mutants. The time limit is for each test run, not for the build. After the limit, the check kills the test and its child processes.
4. It writes the original content back to the file and removes the journal. Then it gives the mutant its class from the records of all owners, as it does for a mutant of cargo-mutants.

The source file gets its content back on every way out of the run: its normal end, an error, SIGINT, SIGTERM, a reader of the output that went away, and a failure of the check itself. A run that the system killed cannot restore the file. The journal stays, and the next run with the same report directory restores the file first and prints a `note restored` line. The restored file has a new modification time, so cargo builds it again.

While a run with `--mutants` runs, a source file of the package can hold a mutant. Do not build, test, or edit the package until the `done` line, and do not start a second gap check on it.

An authored mutant that cannot run has the class `does-not-apply`, which is a gap. An authored mutant that does not build is an error of its author, so it is not `unviable`.

| Cause | Correction |
| --- | --- |
| The field `source` is not a text file of the package. | Name a file of the package, relative to the package. |
| The text of `find` does not occur in `source`, or it occurs more than once. | Update `find` so that it occurs exactly once. |
| The tests of the package do not build with the mutant. | Correct `replace`. The build errors are in `authored/<id>/build.log`. |

## Partial runs

The flags `--only`, `--source`, and `--property` restrict a run to a part of the package. Such a run is partial, and its counts are not the result of the package. Four places say so: the `config` line ends with `, partial (<flags>)`, the `summary` line has ` (partial)`, `results.json` has `"partial": true`, and `summary.md` starts with a "Partial run" entry. Finish with a run without the three flags.

The flag `--only` names the mutants to run again, by id: `m` and 8 hex digits, `x` and 8 hex digits, or `authored:<id>`. An authored mutant needs `--mutants` too. An id that is no owned mutant of the selected files refuses the run. The baseline still runs every property. A run with `--only` reports the named mutants only: it prints no `note unowned` line, no note on probe-only code, and no note on code that the features do not build, and its report lists no unowned mutant.

## Output lines

Every line starts with `orckales: <kind>`. The lines of one failing unit are indented under their `baseline fail` line.

| Kind | When | Text |
| --- | --- | --- |
| `config` | First. | `package <name>, seed <n>, out <dir>`, then `, partial (<flags>)` when `--only`, `--source`, or `--property` restricts the run |
| `baseline` | Once for each oracle file, then once for all. | `pass <file>: <n> properties, <u> units`, or `fail <file>: <k> of <n> properties fail`, then `all <n> oracle files pass` or `<k> of <n> oracle files failed (provisional)` |
| `note` | Before the mutants run. | `restored <file> from the journal of a run that did not end`, `unowned <place> L<line> <change>`, an `owns` path that no mutant is in, `<n> mutants of probe-only code are left out`, `<n> mutants of code that the features of this run do not build are left out`, or `cannot read <file> as Rust source, so no call from it is followed: <reason>` |
| `note` | After the last mutant, when coverage cannot run. | `cargo-llvm-cov is not installed`, with the install command, or `the coverage run of <property> failed`, with the path of its log. |
| `excluded` | Before the mutants run. | `<place> L<line> <id> mutants::skip` for an attribute that hides owned code. |
| `blocked` | Before the mutants run. | `<place> L<line> <id> <change>` for a mutant whose owners all fail in the baseline. |
| `progress` | After each mutant. | `<done>/<total> <class> <id> <change>`. The mutants of cargo-mutants and the authored mutants count in one total, and the authored mutants come last. The class is the one before coverage: a mutant that is `not-observed` here can be `unreached` in its `gap` line. |
| `busy` | Every 30 seconds without a result. | `<done>/<total> mutants after <s>s, with the test of <property>` |
| `summary` | After the last mutant. | `<n> mutants in owned code: <k> killed, <g> gaps, <u> unviable; <w> unowned`, then ` (partial)` for a partial run, then ` (provisional)` when an oracle file failed in the baseline |
| `legend` | Once for each class of gap that is present. | `<class>: <what it is and what to do>` |
| `function` | Before the gaps of one place. | `<file>#<function>` |
| `gap` | Once for each gap. | `<class> L<line> <id> <change>` |
| `refused`, `fix` | The run cannot start as asked. | The cause, then the one correction. |
| `error` | A tool failed. | The message. The log is in `error.log`. |
| `done` | Last, always. | `completed, <g> gaps, report <path>`, `refused`, `error, log <path>`, or `stopped (<signal>)` |

The under-lines of a failing baseline unit are `failing: <property> | <unit>`, `law: <law>` or `failure: <kind>`, `difference:`, `counterexample:`, and `replay:`.

A `<place>` is `<file>#<function>`, with the file relative to the package. An `<id>` is `m` and 8 hex digits, and it stays the same between runs while the mutant stays the same. The id of an `excluded` entry starts with `x`. Such an entry is not a mutant, and the totals count it with the mutants.

The `<id>` of an authored mutant is `authored:` and the `id` of its file, and its `<change>` is its `intent`. An authored mutant that has no place in its source has the line 0.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The run completed. It may have found gaps. |
| 1 | The run completed with gaps, and `--deny-gaps` was given. |
| 2 | Refused. The `refused` and `fix` lines say why and what to change. |
| 3 | Error. A tool failed, and `error.log` has its output. |
| 130, 143 | Stopped by SIGINT or SIGTERM. The check stops its child processes first, and it restores a source file that holds an authored mutant. |
| 141 | Stopped because the reader of the output went away, as in `cargo orckales gaps \| head`. The check stops at its next line. It stops its child processes first, and it restores a source file that holds an authored mutant. |

## Classes

A mutant has one class. An `excluded` entry is not a mutant, and its class is `excluded`. Only `killed` and `unviable` are not gaps.

| Class | What happened | What to do |
| --- | --- | --- |
| `killed` | A law rejected the mutant in a unit that replays: a fixed seed, a constructed history, a fixed history, or an enumerated history. | Nothing. |
| `unviable` | A mutant of cargo-mutants did not compile. | Nothing. |
| `not-observed` | No observation changed, and no unit did more work. | Observe the value the code changes in the driver of its owner, and let a law compare it. Where the changed code gives the same result on every history, add a constructed history on which it gives a different one. |
| `unreached` | No history of the owners reaches the code: the line of the mutant has no hit in the coverage of the owner tests. | Add a history that reaches the code: add the missing dimension to the history grammar, or add a constructed history. |
| `not-judged` | An observation changed, and every check accepted it. | Make a law of the owner reject the changed observation. |
| `extra-work` | No observation changed, and a unit did more work. The mutant lost a shortcut. | Declare `work: Some(<ratio>)` on the owner. The message gives a ratio between the two work counts. |
| `random-only-kill` | A law rejected the mutant only in the random campaign. | Keep the counterexample as a fixed history with `.fixed(..)`. |
| `crashed` | Production panicked, or the test process ended, where no law judged it. | Record the panic as an observation with `caught`, and state the law that decides the outcome. |
| `framework-error` | Only a framework check failed, such as reach. It judges no behavior. | State the law that decides the outcome, and let it reject the change. |
| `timeout` | The owner tests did not end in time. | Bound their run, and let a law reject a run that does not end. |
| `blocked` | Every owner fails with no mutant active, so nothing judged the mutant. | Make the owner pass, then check again. |
| `excluded` | A `mutants::skip` attribute hides owned code from cargo-mutants, so no mutant of it was judged. | Remove the attribute. |
| `does-not-apply` | An authored mutant has no place in its source, or the package does not build with it, so nothing judged it. | Correct the file of the mutant. The message says which field. |

For a mutant that ran, the check tests for the classes in this order: a law verdict on a route that replays, a law verdict in the random campaign, a timeout, a crash, a framework failure, a changed trace, more work, and then `not-observed`. Coverage then makes a `not-observed` mutant `unreached` when no history reaches its line.

A crash is a gap and not a kill. A panic says that production stopped. It does not say which promise the mutant broke, and a later change to the panic would go unseen.

The counterexample of a `random-only-kill` is in the log of that mutant in the report directory: under `mutants/<n>/mutants.out/log/`, or under `authored/<id>/` for an authored mutant. It is the `history` field of the `orckales-evidence:` line of the `random seed` unit.

## The work bound

A change that only removes a fast path gives the same observations. The check sees such a change only through work counts.

1. Production counts work with `orckales_core::work::tick()` or `work::add(n)` at the place where the slow path does its work. The count is a number of steps, never a time.
2. The property declares `work: Some(ratio)`, with a ratio of at least 1.
3. In a mutant run, a unit that passes every law fails under the law `work bound` when its work is more than `ratio` times the work of the same unit in the baseline.

The seed is the same in both runs, so the histories are the same, and the counts compare one to one. A property that declares `work` while its histories count no work fails with the unit `work bound`.

## Coverage

A mutant that changed no observation and no work count has one of two causes, and each needs its own correction. No history reaches the code, and the correction is a history. Or a history reaches the code and no observation shows the change, and the correction is an observation. Coverage tells the two apart.

1. The check measures coverage only when at least one mutant is `not-observed`, after every mutant has a class: the mutants of cargo-mutants and the authored mutants. No source file holds a mutant then.
2. It runs `cargo llvm-cov` once for each property that owns such a mutant. A run holds the test of that one property, with no mutant active, with `ORCKALES_EVIDENCE=1` and the seed.
3. A `not-observed` mutant becomes `unreached` when its line has no hit in the coverage of every one of its owners.
4. The mutant stays `not-observed` when a history of one owner reaches its line, and when coverage has no record for the line.

Coverage counts lines. A line with a hit can hold code that no history ran, such as the right side of `&&`. A mutant of that code stays `not-observed`.

The line of an authored mutant is the line where the code of its `find` text starts, and coverage is of the source without the mutant. An authored mutant that adds a branch to a line with a hit stays `not-observed`, although no history takes the new branch.

Coverage is optional. When `cargo-llvm-cov` is not installed, or a coverage run fails, the check prints one `note` line with the install command or with the path of the log. Then every such mutant stays `not-observed`, and the exit code is the same as without coverage. A test of an owner that fails with no mutant active makes its coverage run fail.

## The seed

The baseline and every mutant run with the same seed. The random campaign of each property uses it through `PROPTEST_RNG_SEED`, so a mutant sees the histories that the baseline saw. A verdict in the random campaign alone does not kill a mutant, because a normal `cargo test` uses a new seed each run. A fixed-seed campaign, a constructed history, a fixed history, and an enumerated history replay in every run.

## Provisional results

When an oracle file fails in the baseline, the run goes on, and the result is provisional. A unit that fails with no mutant active judges nothing. A mutant whose owners all have failing tests is `blocked`. Correct the baseline first: each failing unit prints its law, its counterexample, and its `replay:` line.

## Files

The report directory holds these files. It is `target/orckales/<package>`, or the directory that `--out` names. A new run removes the files of the run before it.

| File | Content |
| --- | --- |
| `summary.md` | The totals, the note of a partial run, each gap under its place with its owners and its message, the count of mutants each law rejected first, the authored mutants with their authors, the killed mutants, and the unowned mutants. Read this file first. |
| `results.json` | The same result as data: `protocol`, `package`, `seed`, `provisional`, `partial`, `counts`, `properties`, `mutants`, and `unowned`. Each entry of `mutants` has `id`, `name`, `file`, `line`, `function`, `change`, `owners`, `class`, `rejections`, and `message`. An authored mutant has `author` too. An `excluded` entry is in `mutants` too. |
| `baseline.jsonl` | The evidence records of the baseline, one JSON object on each line. |
| `baseline.log` | The output of the baseline tests. |
| `mutants/<n>/` | One directory for each property that owns a mutant, in the order of the property ids: `cargo-mutants.log` with the output of cargo-mutants, and `mutants.out/` with one log for each mutant. |
| `authored/<id>/` | One directory for each authored mutant that has a place: `build.log` with the build of the package with the mutant, and `test-<n>.log` with the test of its owner number `<n>`. |
| `coverage/<n>/` | One directory for each property that owns a `not-observed` mutant, in the order of the property ids: `lcov.info` with the coverage of its test, and `cargo-llvm-cov.log` with the output of cargo-llvm-cov. |
| `journal.json` | The path and the original content of the source file that holds an authored mutant. The file is there only while a mutant is in the source. |
| `lock` | The file that the run locks. It stays after the run, and it holds nothing. |
| `build/` | The build directory of the mutants of cargo-mutants. Its directory `coverage` is the build directory of the coverage runs. A new run keeps it, so the dependencies do not compile again. |
| `copy-check.log`, `copy-check/` | The check of the unchanged copy, which runs only when no mutant built. |
| `error.log` | The output of the tool that failed, after exit code 3. |

## Read a result

1. Read the `done` line. The values `refused` and `error` are not results.
2. Read the `baseline` lines. Correct a failing baseline before you read the gaps.
3. For each `gap` line, open `summary.md` at the place of the gap. The message names the owner and the action.
4. Read the table "First law to reject, by law". A law that rejects no mutant is not in it. Such a law may repeat another law, or its histories may not reach the code.
5. Change the oracle or the code, and run the check again with `--only <id>` or `--source <file>` for a short run. Such a run is partial: run the check without them before you report the result of the package.

Run `cargo orckales docs mutant-gap-search` for the method that closes gaps.

## Refusals

| Cause | Correction |
| --- | --- |
| `cargo-mutants is not installed` | `cargo install --locked cargo-mutants` |
| `the tests of package <name> do not build` | Correct the build errors. They are in `baseline.log`. |
| `package <name> has no oracle property` | Declare one with `oracle_property!`. |
| `two properties have the id "<id>"` | Give each property its own id. |
| `--property names "<id>", which is not a property` | Name one of the listed ids. |
| `--source names <file>, which is not a file of package <name>` | Write the path relative to the package. |
| `property "<id>" owns <file>, which is not a file of package <name>` | Write the path relative to the package. |
| `the workspace has more than one package` | Name the package with `-p`. |
| `another gap check runs with the output directory <dir>` | Wait for that run to end, or give this run a directory of its own with `--out`. |
| `--mutants names <dir>, which is not a directory to read`, or ``which holds no `*.json` file`` | Give the directory that holds the authored mutants, one `*.json` file for each. |
| `<file> is not an authored mutant: <reason>` | Write the file as one JSON object with the six text fields, none empty, and no other field. The reason names the field. |
| ``<file>: the id "<id>" has a character other than a letter, a digit, `-`, and `_` `` | Write the id with those characters only. |
| `<file> and <file> both have the id "<id>"` | Give each authored mutant an id of its own. |
| ``<file>: `find` and `replace` are the same text, so the mutant changes nothing`` | Write in `replace` the wrong code that takes the place of `find`. |
| ``<file>: `source` is <path>, which leaves package <name>`` | Write the path relative to the package. |
| `--only names "<id>", which is no owned mutant of the selected files` | Name an id that a `gap` line or `results.json` prints. An authored mutant needs `--mutants` too. An unowned mutant, a mutant of a file that `--source` leaves out, and a mutant of code that the features of the run do not build have no result to run again. |
| An evidence protocol mismatch | Use the same release of `orckales-core` and `cargo-orckales`. |

## Errors

| Message | Cause | Correction |
| --- | --- | --- |
| `no mutant was tested: the package does not build in the copy that cargo-mutants makes of it` | cargo-mutants builds each mutant in a copy of the package, or of its workspace. Every mutant failed to build, and the copy fails to build with no mutant too. The file `error.log` has the build error. | Keep every file that the build reads inside the package or its workspace. A relative `path` in `[dev-dependencies]` that leaves that tree is one known cause: cargo-mutants 27 keeps such a path in `[dependencies]` only. Depend by `git`, or move the entry to `[dependencies]`. A file outside the tree that `include_str!` reads is another. |
| `cargo-mutants ended with <status> and <n> of <total> mutants without a result` | cargo-mutants stopped early. | Read `error.log`, which has its output. |
| `cargo-mutants cannot list the mutants` | `cargo mutants --list` failed. | Read `error.log`. |
| `cannot restore <file>; the journal <journal> holds its content, and the next run restores it` | The check could not write the source file back after an authored mutant. | Make the file writable, then run the check again with the same `--out`. Do not commit the file before that. |
| `cannot restore a file from the journal <journal>` | A run that did not end left a journal, and this run could not read it or write its file. | Write the `content` of the journal to its `file`, then remove the journal. |
