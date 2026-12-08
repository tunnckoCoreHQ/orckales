# The gap check

`cargo orckales gaps` answers one question: which owned production code can change while no law rejects the change. It runs cargo-mutants on the code that the properties own. Each mutant runs against the tests of its owners only, with one fixed seed. The result names the law that rejected each mutant, and it names each gap with the one thing to do about it.

A gap is owned production code that a mutant changed while no law rejected the change on a route that replays. There is no list of accepted gaps. Close a gap with an observation, a law, a history, or a work bound, or remove the code.

## Run it

```sh
cargo orckales gaps
cargo orckales gaps -p my-package
cargo orckales gaps --source src/slug.rs --property slug-text
cargo orckales gaps --deny-gaps
```

It needs `cargo-mutants` on the path: `cargo install --locked cargo-mutants`. It runs on Unix systems, and CI tests it on Linux.

| Flag | Meaning | Default |
| --- | --- | --- |
| `--manifest-path <PATH>` | The `Cargo.toml` of the package or of its workspace. | The current directory. |
| `-p`, `--package <NAME>` | The package to check. | The package of the current directory, or the only package. |
| `--source <FILE>` | A production file to check, relative to the package. Repeat it for more files. | Every file that a property owns. |
| `--property <ID>` | A property to check with, by id. Repeat it for more properties. | Every property. |
| `-F`, `--features <FEATURES>` | The features of the package to build with, separated by commas. | The default features. |
| `--all-features` | Build with every feature of the package. | Off. |
| `--no-default-features` | Build without the default features of the package. | Off. |
| `--seed <N>` | The seed of the random campaign, for the baseline and every mutant. | `1869767531` |
| `--out <DIR>` | Where the report goes. | `target/orckales/<package>` |
| `-j`, `--jobs <N>` | How many mutants cargo-mutants tests at a time. With more than 1, each job compiles the dependencies for itself. | 1 |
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

Other agents may run the check on the same machine at the same time. Give the log of each run a path of its own, never a fixed path under `/tmp`. Two runs on one package of one checkout also share the report directory, and a new run removes the files of the run before it. Give a second run its own directory with `--out <dir>`.

`--source` and `--property` make a partial run. Use one while you iterate, and finish with a full run before you call the gaps closed.

## What it does

1. It builds the tests of the package. A build failure refuses the run.
2. It runs the baseline: every test target of the package with no mutant active, with `ORCKALES_EVIDENCE=1` and the seed. Each property writes its law record and one record for each unit.
3. It lists the mutants of the package with cargo-mutants, and it reads the source of the package to find the functions that owned code calls. It keeps the mutants that a property owns. It leaves out the mutants of probe-only code.
4. It runs cargo-mutants once for each property that owns a mutant, with the same seed and with the baseline records. A run gives its mutants the test of that one property and no other test. A test of another oracle cannot decide how a mutant ends, and a test that does not end cannot hide the verdict of another owner. Every run builds in the directory `build`, so the dependencies compile once.
5. It classifies each mutant, writes `results.json` and `summary.md`, and prints the result.

## Ownership

A property answers for the code in its `owns` list. An entry is a source file relative to the package, such as `src/slug.rs`, or a path inside the file, such as `src/memo.rs#Memo::get`, `src/memo.rs#Memo`, or `src/slug.rs#is_slug`.

- A file entry owns every mutant in the file.
- A path entry owns a mutant when the path is a run of whole `::` segments of the function that holds the mutant. Generic parameters do not count: `Memo<K, V>::get` matches `Memo::get`, `Memo`, and `get`. A method of a trait impl is named by its type, so `fmt` of `impl Display for Slug<T>` is `Slug::fmt`. A short path matches wherever it appears: `#get` owns every function named `get` in the file.
- A property that owns a function also owns the functions that the function reaches, in every file of the package. The check follows a reference that names its target by a path: `helper(..)`, `module::helper(..)`, `Self::helper(..)`, `self.helper(..)`, `Type::new(..)`, and a function passed by name. It follows the `use` items of the file.
- A mutant with more than one owner runs once for each owner. A law verdict of any owner kills it.
- A mutant in a selected file that no property owns is unowned. The check does not judge it. It prints a `note unowned` line and lists the mutant in the report.

The check reads the source and knows no types. It does not follow a method call on a value other than `self`, a trait object, or a macro that builds the call. Name such a function in `owns`. A file that holds a reached function is checked too, and its other functions show as unowned.

## Code that the check leaves out or names

- **Probe-only code.** The arguments of `orckales_core::probe`, `work::add`, and `work::tick` report to the oracle and change no behavior of production. The check judges no mutant inside such a call, and one `note` line gives their count.
- **`mutants::skip`.** cargo-mutants makes no mutant of code under this attribute. On owned code the attribute is a gap of class `excluded`, because the check judged nothing there.
- **`.cargo/mutants.toml`.** The check does not read it. A file there cannot take a mutant out of the check.

## Output lines

Every line starts with `orckales: <kind>`. The lines of one failing unit are indented under their `baseline fail` line.

| Kind | When | Text |
| --- | --- | --- |
| `config` | First. | `package <name>, seed <n>, out <dir>` |
| `baseline` | Once for each oracle file, then once for all. | `pass <file>: <n> properties, <u> units`, or `fail <file>: <k> of <n> properties fail`, then `all <n> oracle files pass` or `<k> of <n> oracle files failed (provisional)` |
| `note` | Before the mutants run. | `unowned <place> L<line> <change>`, an `owns` path that no mutant is in, or `<n> mutants of probe-only code are left out` |
| `excluded` | Before the mutants run. | `<place> L<line> <id> mutants::skip` for an attribute that hides owned code. |
| `blocked` | Before the mutants run. | `<place> L<line> <id> <change>` for a mutant whose owners all fail in the baseline. |
| `progress` | After each mutant. | `<done>/<total> <class> <id> <change>` |
| `busy` | Every 30 seconds without a result. | `<done>/<total> mutants after <s>s, with the test of <property>` |
| `summary` | After the last mutant. | `<n> mutants in owned code: <k> killed, <g> gaps, <u> unviable; <w> unowned`, then ` (provisional)` when an oracle file failed in the baseline |
| `legend` | Once for each class of gap that is present. | `<class>: <what it is and what to do>` |
| `function` | Before the gaps of one place. | `<file>#<function>` |
| `gap` | Once for each gap. | `<class> L<line> <id> <change>` |
| `refused`, `fix` | The run cannot start as asked. | The cause, then the one correction. |
| `error` | A tool failed. | The message. The log is in `error.log`. |
| `done` | Last, always. | `completed, <g> gaps, report <path>`, `refused`, `error, log <path>`, or `stopped (<signal>)` |

The under-lines of a failing baseline unit are `failing: <property> | <unit>`, `law: <law>` or `failure: <kind>`, `difference:`, `counterexample:`, and `replay:`.

A `<place>` is `<file>#<function>`, with the file relative to the package. An `<id>` is `m` and 8 hex digits, and it stays the same between runs while the mutant stays the same. The id of an `excluded` entry starts with `x`. Such an entry counts as one mutant in the totals.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | The run completed. It may have found gaps. |
| 1 | The run completed with gaps, and `--deny-gaps` was given. |
| 2 | Refused. The `refused` and `fix` lines say why and what to change. |
| 3 | Error. A tool failed, and `error.log` has its output. |
| 130, 143 | Stopped by SIGINT or SIGTERM. The check stops cargo-mutants and its children first. |
| 141 | Stopped because the reader of the output went away, as in `cargo orckales gaps \| head`. The check stops at its next line, and it stops cargo-mutants and its children first. |

## Classes

A mutant has one class. Only `killed` and `unviable` are not gaps.

| Class | What happened | What to do |
| --- | --- | --- |
| `killed` | A law rejected the mutant in a unit that replays: a fixed seed, a constructed history, a fixed history, or an enumerated history. | Nothing. |
| `unviable` | The mutant did not compile. | Nothing. |
| `not-observed` | No observation changed, and no unit did more work. | Observe the value the code changes in the driver of its owner, and let a law compare it. Where the changed code gives the same result on every history, add a constructed history on which it gives a different one. |
| `not-judged` | An observation changed, and every check accepted it. | Make a law of the owner reject the changed observation. |
| `extra-work` | No observation changed, and a unit did more work. The mutant lost a shortcut. | Declare `work: Some(<ratio>)` on the owner. The message gives a ratio between the two work counts. |
| `random-only-kill` | A law rejected the mutant only in the random campaign. | Keep the counterexample as a fixed history with `.fixed(..)`. |
| `crashed` | Production panicked, or the test process ended, where no law judged it. | Record the panic as an observation with `caught`, and state the law that decides the outcome. |
| `framework-error` | Only a framework check failed, such as reach. It judges no behavior. | State the law that decides the outcome, and let it reject the change. |
| `timeout` | The owner tests did not end in time. | Bound their run, and let a law reject a run that does not end. |
| `blocked` | Every owner fails with no mutant active, so nothing judged the mutant. | Make the owner pass, then check again. |
| `excluded` | A `mutants::skip` attribute hides owned code from cargo-mutants, so no mutant of it was judged. | Remove the attribute. |

The check tests for the classes in this order: a law verdict on a route that replays, a law verdict in the random campaign, a timeout, a crash, a framework failure, a changed trace, more work, and then `not-observed`.

A crash is a gap and not a kill. A panic says that production stopped. It does not say which promise the mutant broke, and a later change to the panic would go unseen.

The counterexample of a `random-only-kill` is in the log of that mutant, under `mutants/<n>/mutants.out/log/` in the output directory. It is the `history` field of the `orckales-evidence:` line of the `random seed` unit.

## The work bound

A change that only removes a fast path gives the same observations. The check sees such a change only through work counts.

1. Production counts work with `orckales_core::work::tick()` or `work::add(n)` at the place where the slow path does its work. The count is a number of steps, never a time.
2. The property declares `work: Some(ratio)`, with a ratio of at least 1.
3. In a mutant run, a unit that passes every law fails under the law `work bound` when its work is more than `ratio` times the work of the same unit in the baseline.

The seed is the same in both runs, so the histories are the same, and the counts compare one to one. A property that declares `work` while its histories count no work fails with the unit `work bound`.

## The seed

The baseline and every mutant run with the same seed. The random campaign of each property uses it through `PROPTEST_RNG_SEED`, so a mutant sees the histories that the baseline saw. A verdict in the random campaign alone does not kill a mutant, because a normal `cargo test` uses a new seed each run. A fixed-seed campaign, a constructed history, a fixed history, and an enumerated history replay in every run.

## Provisional results

When an oracle file fails in the baseline, the run goes on, and the result is provisional. A unit that fails with no mutant active judges nothing. A mutant whose owners all have failing tests is `blocked`. Correct the baseline first: each failing unit prints its law, its counterexample, and its `replay:` line.

## Files

The output directory holds these files. A new run removes the files of the run before it.

| File | Content |
| --- | --- |
| `summary.md` | The totals, each gap under its place with its owners and its message, the count of mutants each law rejected first, the killed mutants, and the unowned mutants. Read this file first. |
| `results.json` | The same result as data: `protocol`, `package`, `seed`, `provisional`, `counts`, `properties`, `mutants`, and `unowned`. Each mutant has `id`, `name`, `file`, `line`, `function`, `change`, `owners`, `class`, `rejections`, and `message`. |
| `baseline.jsonl` | The evidence records of the baseline, one JSON object on each line. |
| `baseline.log` | The output of the baseline tests. |
| `mutants/<n>/` | One directory for each property that owns a mutant, in the order of the property ids: `cargo-mutants.log` with the output of cargo-mutants, and `mutants.out/` with one log for each mutant. |
| `build/` | The build directory of the mutants. A new run keeps it, so the dependencies do not compile again. |
| `copy-check.log`, `copy-check/` | The check of the unchanged copy, which runs only when no mutant built. |
| `error.log` | The output of the tool that failed, after exit code 3. |

## Read a result

1. Read the `done` line. `refused` and `error` are not results.
2. Read the `baseline` lines. Correct a failing baseline before you read the gaps.
3. For each `gap` line, open `summary.md` at the place of the gap. The message names the owner and the action.
4. Read the table "First law to reject, by law". A law that rejects no mutant is not in it. Such a law may repeat another law, or its histories may not reach the code.
5. Change the oracle or the code, and run the check again with `--source <file>` for a short run.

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
| An evidence protocol mismatch | Use the same release of `orckales-core` and `cargo-orckales`. |

## Errors

| Message | Cause | Correction |
| --- | --- | --- |
| `no mutant was tested: the package does not build in the copy that cargo-mutants makes of it` | cargo-mutants builds each mutant in a copy of the package, or of its workspace. Every mutant failed to build, and the copy fails to build with no mutant too. `error.log` has the build error. | Keep every file that the build reads inside the package or its workspace. A relative `path` in `[dev-dependencies]` that leaves that tree is one known cause: cargo-mutants 27 keeps such a path in `[dependencies]` only. Depend by `git`, or move the entry to `[dependencies]`. A file outside the tree that `include_str!` reads is another. |
| `cargo-mutants ended with <status> and <n> of <total> mutants without a result` | cargo-mutants stopped early. | Read `error.log`, which has its output. |
| `cargo-mutants cannot list the mutants` | `cargo mutants --list` failed. | Read `error.log`. |
