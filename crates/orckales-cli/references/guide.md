# Oracle guide

This guide says what an oracle is, how to start with Orckales, and which techniques make an oracle strong. It adds no requirement. The checklist holds every requirement, and this guide cites it by id, such as ORC-002.

Orckales is one product: the library crate `orckales-core` and the cargo subcommand `cargo orckales`. It is built on proptest, proptest-state-machine, cargo-mutants, and dylint.

| You need | Run |
| --- | --- |
| A term | `cargo orckales docs glossary` |
| The requirements | `cargo orckales docs checklist` |
| The types, the methods, and the failure messages of the library | `cargo orckales docs api` |
| The flags, the output, the classes, and the exit codes of the gap check | `cargo orckales docs gaps` |
| How to write the law block that opens an oracle file | `cargo orckales docs law-block` |
| The worksheet that takes a few examples to one potential law | `cargo orckales docs law-worksheet` |
| One example of each model style | `cargo orckales docs model-styles` |
| A fix for an install, a run, or a probe that goes wrong | `cargo orckales docs problems` |
| The steps of a task | `cargo orckales skill`, which prints the router skill |

## What an oracle is

Use this section to answer a developer who asks what an oracle is. In a first session, show an oracle working on the developer's own code before you explain one.

Types check that a value has the right shape. An oracle checks that the code does what it promises, for every input and sequence of calls that the promise covers.

### From a test to an oracle

A unit test records one answer. You give a sort function `[3, 1, 2]` and check that it returns `[1, 2, 3]`. You chose the input, and you supplied the answer.

A property test generalizes the input. A generator makes thousands of lists, with empty ones, repeated values, and negative numbers. The test checks one rule for each list. You still write the rule by hand.

An oracle supplies the answer for any input. It is a small, independent model that computes the expected result the simple way, even when production uses complicated machinery to compute it fast. The demo crate of Orckales has a memo that remembers the values of the keys used most recently. Production keeps a `HashMap` and a `VecDeque`. The model keeps one `Vec` of keys in order of use and searches it in full for each call. The oracle gives the same generated calls to the model and to the real code, and compares what a caller sees after each call.

A unit test keeps one answer. An oracle keeps the rule that gives every answer.

### What oracles find

Oracles find bugs that example tests miss, because the generator tries the combinations that nobody wrote down. They also find design questions, which are places where the docs, the code, and the tests disagree, and behavior that nobody decided. Writing the oracle forces each decision, and the oracle then holds it.

With an oracle in place, an agent can replace the machinery behind a promise with a faster algorithm, less code, or another data structure, while the oracle checks that the promise still holds. The gap check then shows what is left: production behavior that no law judges yet.

### Who decides what

The developer decides what the software should do: the behavior, the priorities, the budgets, and the tradeoffs. The agent explores the alternatives and their consequences, builds the oracle, and checks two things. Does production do what was decided? Does the oracle notice when production does not?

A disagreement between the model and production is a bug, a mistake in the model, or an undecided design question. Find which one it is before you change anything.

### If you know fuzzing or formal models

Like a fuzzer, an oracle generates many inputs. A fuzzer waits for a crash. An oracle compares every result with what the code promises. Like a formal model, an oracle states the rules that the code must follow. A proof reasons about a model. An oracle runs the real code across the histories it generates.

### Where the parts come from

| Idea | Engine in Orckales |
| --- | --- |
| Property-based testing | proptest generates and shrinks the histories. |
| Model-based testing | proptest-state-machine generates legal call sequences. |
| Mutation testing | cargo-mutants makes the mutants that the gap check runs. `--mutants` adds the mutants that you write. |
| Lint | dylint runs the oracle lints. |

## One complete oracle

This is a short form of `examples/demo/tests/slug_oracle.rs` in the Orckales repository.

```rust
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property,
};
use orckales_demo::slug::slugify;

const ALREADY_A_SLUG: &str = "already a slug";

struct SlugText;

impl Oracle for SlugText {
    type History = String;
    type Expected = String;

    /// The model: the words of the input, joined by single hyphens.
    fn model(&self, input: &String, _trace: &Trace) -> String {
        words(input).join("-")
    }

    /// The driver: one call of the real function, one public observation.
    fn driver(&self, input: &String, observe: &mut Observer) {
        observe.observe("slug", slugify(input));
    }

    /// The check: the only part that reports a violation.
    fn check(&self, _input: &String, trace: &Trace, expected: &String) -> Verdict {
        differs("slug", "slug text", trace.first("slug"), Some(expected))
    }

    /// Reach: a predicate over the history and the model's answer.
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
        histories: Histories::generated(".{0,16}")
            .fixed_seeds(&[1, 2])
            .state(ALREADY_A_SLUG)
            .constructed("a slug with every kind of character", &[ALREADY_A_SLUG], |base| {
                let mut words = words(base);
                words.extend(["post".to_string(), "7".to_string()]);
                words.join("-")
            }),
        work: None,
    }
    .calibrate_trace(
        "another slug",
        "slug text",
        HistoryRef::Constructed("a slug with every kind of character"),
        |trace, _| trace.replace("slug", "another-slug"),
    )
);
```

Each part has one job:

| Part | Job |
| --- | --- |
| `law` | The promise, where it comes from, and what the property does not establish. |
| `owns` | The production code that the gap check holds this property responsible for. |
| `model` | The expected result, computed without production. |
| `driver` | The real call and the public facts it shows. |
| `check` | The comparison. It names the law, here `slug text`, in the violation. |
| `histories` | The history grammar, the fixed seeds, the declared state, and the constructed history that enters it. |
| The calibration | A wrong answer that the law `slug text` must reject. A property without a calibration does not compile into a test. |

### What a run does

The command `cargo test` runs each property as one test. The test runs every unit of the property and prints one line for each. Run `cargo test -- --nocapture` to see the lines of a passing test:

```text
orckales: slug-text | fixed seed 1 | 100 histories, work 741, reach {"already a slug": 1}
orckales: slug-text | fixed seed 2 | 100 histories, work 752, reach {}
orckales: slug-text | constructed: a slug with every kind of character | 5 histories, work 0, reach {"already a slug": 5}
orckales: slug-text | random seed | 100 histories, work 733, reach {}
orckales: slug-text | calibration: another slug | 1 histories, work 0, reach {"already a slug": 1}
orckales: slug-text | determinism | 4 histories, work 20, reach {"already a slug": 1}
```

A failing test prints the law record, and then one block for each failing unit:

```text
oracle property "slug-text" failed in 3 of 6 units
statement: slugify(input) is the runs of ASCII letters and digits of input, in lower case, joined by single hyphens
authority: the doc comment of `slugify` in src/slug.rs
limits: inputs of at most 16 characters

failing: fixed seed 2 (fixed seed)
failure: law "slug text"
checkpoint: slug
difference: the observed value differs from the owed value
observed: "-"
owed: ""
counterexample: "¡"
replay: cargo test -p orckales-demo -- --exact slug_text
```

The counterexample is the shrunk history. The `replay:` line is the command that runs the failing unit again.

## Start

### Install

Nothing is on crates.io. Depend on the release tag:

```toml
[dev-dependencies]
orckales-core = { git = "https://github.com/tunnckoCoreHQ/orckales", tag = "v0.1.0" }

# Only when production counts work or reports a state:
[dependencies]
orckales-core = { git = "https://github.com/tunnckoCoreHQ/orckales", tag = "v0.1.0", default-features = false }
```

```sh
cargo install --locked --git https://github.com/tunnckoCoreHQ/orckales --tag v0.1.0 orckales-cli
cargo install --locked cargo-mutants
cargo install --locked cargo-llvm-cov             # optional: the gap check needs it for the class `unreached`
rustup component add llvm-tools-preview           # optional: cargo-llvm-cov needs it
cargo install --locked cargo-dylint dylint-link   # only for `cargo orckales lint`
```

Use the same tag for `orckales-core` and for `orckales-cli`. The gap check refuses a library that writes another version of the evidence records.

### Commands

| Task | Command |
| --- | --- |
| Run the properties | `cargo test` |
| Run one property | `cargo test -p <package> -- --exact <test>` |
| See the units and the reach counts of a passing test | `cargo test -p <package> -- --nocapture` |
| Replay a random campaign | `PROPTEST_RNG_SEED=<n> cargo test -p <package> -- --exact <test>` |
| Run a longer random campaign | `ORCKALES_RUNS_MULTIPLIER=<n> cargo test` |
| Find the gaps | `cargo orckales gaps -p <package>` |
| Run the oracle lints | `cargo orckales lint -p <package>` |
| Print a skill | `cargo orckales skill <name>` |
| Print a reference document | `cargo orckales docs <name>` |
| Write pointer skills for agents | `cargo orckales skill --write`, with `--claude` for `.claude/skills/` too |

Every failure prints its own `replay:` line. Copy that line before you change anything.

The random campaign keeps a regressions file next to the oracle file, such as `tests/slug_oracle.proptest-regressions`. Commit it. The next `cargo test` runs its histories again before new random ones. The gap check neither reads nor writes it, so a counterexample that only this file holds kills no mutant. Keep such a counterexample as a fixed history.

The gap check writes its report to `target/orckales/<package>/`. Exit code 0 means that the run completed, and gaps can remain. Read `summary.md` there, or the `gap` lines of the output.

### Where an oracle file goes

Put an oracle file under `tests/`, as `tests/<name>_oracle.rs`. An integration test sees only the public API of the package, which is what the laws are about, and it cannot call a private helper of production (ORC-002).

A file in a subdirectory of `tests/` is not a test by itself. Cargo builds `tests/<name>.rs` and `tests/<directory>/main.rs`. A file such as `tests/oracles/slug.rs` runs only when `tests/oracles/main.rs` declares it with `mod slug;`.

A package with only a binary target has no public API to import. There, an oracle file can be a test module inside the crate: `src/clamp_oracle.rs`, declared in `src/main.rs` with `#[cfg(test)] mod clamp_oracle;`. It then sees private items, so keep the model away from them.

### A first session

A first session works on one function, feature, or troublesome interaction of a project that the developer knows and can run locally. The developer starts it with a prompt such as this one:

```text
Run `cargo orckales skill explore`, read its output in full, and follow it to explore this repository with Orckales.
```

The session has four parts:

1. The agent reads the code, runs probes, and shows what it finds.
2. The developer decides what the code should do. The agent writes an oracle that checks those laws across generated histories.
3. When the developer confirms a bug, the agent makes the oracle fail on it, fixes the code, and runs the checks again.
4. The agent runs the gap check, which changes copies of the code and reports each change that no law rejected.

For each problem, the developer gets something concrete to inspect: the history that produced it, what the law owes, and what the code did.

## Adopt oracles in a repository

Start with one important behavior, and keep what the work produced: the adopted laws, the oracle file, and its regressions file. The oracle sits beside the existing tests.

- **Keep or port.** A developer who does not want to keep Orckales can ask for the cases as plain tests in the existing suite. Check that each regression test fails before the fix and passes after it.
- **Finish the setup.** Run `cargo orckales skill setup` and follow it. For CI, `cargo orckales gaps --deny-gaps` exits with 1 when the run completes with gaps.
- **Expand by behavior.** Choose the next function, feature, or interaction that matters to the people who use the software. Reuse test mechanics. Keep each model independent of production. Each property names the code it owns and its limits.
- **Use the oracle for the next change.** Give the oracle to an agent that refactors, optimizes, or replaces the implementation. The laws beside the checks tell a later agent why a result matters.
- **Migrate existing tests.** Find the obligation behind an example test or a group of them. State it as an approved law with histories and observations. Show that the oracle detects the original defect or another meaningful violation. Remove the old tests only after their obligations remain covered.
- **Decide the scope of the rule against unit tests.** The lints act inside oracle files only. A rule against new plain unit tests in the rest of the repository is a separate decision of its maintainers.
- **Repair the part that missed a bug.** When a review finds a bug that the oracle accepted, find which part missed it: the histories, the model, the observations, or the comparison. More random inputs do not repair a comparison that ignores the relevant result. If the bug shows undecided behavior, settle that design question before it becomes a law.

## The model

### Make the model easy to distrust

Prefer a pure function or a small state transition. Keep production queues, caches, classifiers, and helpers out of the expected result (ORC-002). A reader should be able to challenge the model without learning the implementation first.

Name a partial model honestly. If it predicts values but not callback counts, say so in `limits` (ORC-001).

Keep the model's records separate from production's records. If both sides hold one shared value, such as an `Rc<RefCell<T>>` or an `Arc<Mutex<T>>`, a change by production changes the expected answer too, and both sides agree for the wrong reason. Clone the fields that the model needs.

Independent code also needs independent reasoning. A model that calls production's comparator cannot see a defect in that comparator. Reuse ordinary test mechanics freely, and name any semantic helper that both sides trust. A small model is easier to inspect. It is not correct because it is small.

### Decompose the model by law

A model can become as hard to trust as production. Stop adding state before it is a second implementation.

When the contract has independent laws, treat the oracle as a small graph:

- A node owns one rule and the least state needed to predict it.
- An edge records a real dependency between two rules.
- The driver can feed the same action to several nodes.
- The check composes their observations at the checkpoint.

In code, the check names one law for each comparison and chains them:

```rust
fn check(&self, _history: &Self::History, trace: &Trace, owed: &Owed) -> Verdict {
    differs("call", "remembers", trace.at("call"), &owed.calls)
        .and(|| differs("length", "capacity", trace.at("length"), &owed.lengths))
}
```

A failure then names the law that diverged, and a reviewer can inspect each rule alone. Plain functions, a `Vec`, and a `BTreeMap` are usually enough.

Keep together the state that a legal continuation can observe only as a whole. If two states look equal to the proposed nodes, try a legal continuation of one or more actions. If it can produce different promised results, add the missing edge, or keep that state in one model. Decomposition does not mean one model for each assertion. Group facts that form one state machine, and keep independent policies separate.

### Choose the judgment that fits

A full reference works when the answer is cheap to compute independently. Other promises need other judgments:

| Method | Useful judgment | Limit |
| --- | --- | --- |
| Simple model | Recompute the allowed result, or step a small abstract state. | The model can omit a distinction or encode the wrong rule. |
| Differential comparison | Run the same work through another implementation or formulation. | Both paths can share a bug. Their semantics must actually agree. |
| Metamorphic relation | Transform a history, and check a relation between the two results. | The premises of the transformation must hold. |
| Partial invariant | Check one promise, such as "no request completes twice". | A pass says nothing about other properties. |

Choose the smallest judgment that answers the question. For an example of each model style, run `cargo orckales docs model-styles`.

### Keep only state that can matter

Test each merge of states (ORC-008). Removing fields until a model looks simple is not a design method.

Example: a handle supports a row. Replacing handle `a` with `b` moves that support. Releasing a retired handle does nothing.

| History | Supported rows | Live support count |
| --- | --- | --- |
| Acquire `a` for `x` | `{x}` | 1 |
| Acquire `a`, then replace it with `b` for `x` | `{x}` | 1 |

The two states look equal. Now release `a`. The first history loses support for `x`. The second keeps it through `b`. A model with only rows and a count cannot answer both.

So find two states that the model treats as equal, and try a legal next action. If their promised observations differ, or an action is legal in only one, the model erased something that matters. The witness justifies this one distinction. It does not prove that the model handles every race.

### Know where the expected answer comes from

Two questions sit behind "the model says so". Who established the behavior? Which state determines the observation?

- A finite model can lose permitted values. A model that holds scores only up to three makes `score > 3` an empty predicate. Correct the model, not production.
- A model can read the wrong state. It can use locally edited values where the contract uses source values.

Before you change production to satisfy a red oracle, check the contract, the model's representation, and the comparison. An unresolved product choice goes to the developer as an `open` law. Judge a reviewer's accusation and the reviewer's proposed fix separately. A correct concern does not make its repair correct.

Projection needs the same care. Dropping internal metadata from a comparison can be valid. Dropping a field that the contract promises is not, whatever the field is called. Write down one difference that the comparison may ignore and one that it must keep.

## Histories

### Describe the input domain as a grammar

Before you choose strategies, describe the language of legal histories. Separate three kinds of fact:

- **Dynamics.** The actions that move the system.
- **Constraints.** The invariants, interfaces, and forbidden combinations.
- **Boundary conditions.** The starting state, scale, provider behavior, and value domains where the rules apply.

Mark which rules come from the contract and which you inferred. Map containment, overlap, and dependency. Overlapping concerns do not have to fit a tree.

The four controls of ORC-004 apply to any claim of generated coverage:

1. **Reconstruction.** Can the grammar rebuild every known valid witness?
2. **Ablation.** Does removing each axis, rule, or overlap lose a promised case or admit a forbidden one?
3. **Range.** Does an independent marginal case need only new values, or does it expose a missing rule?
4. **Exclusion.** Does the grammar reject a nearby invalid history?

A flat Cartesian product of unrelated axes is easy to write and proves little. Two false greens are common. A grammar that cannot rebuild a known bug omits a path. A grammar that generates valid and invalid histories without telling them apart hides policy in filters.

### Build legal histories

Generate only actions that are legal in the current state. Choose the kind of action first, then a key that it applies to. Put legality in the grammar, so that every shrunk history stays legal. A `prop_filter` that rejects illegal histories after generation hides the policy, and proptest stops a campaign that rejects too many values.

For call sequences, write the grammar as a `ReferenceStateMachine` and pass it through `sequences`:

```rust
use orckales_core::proptest::prelude::*;
use orckales_core::proptest_state_machine::ReferenceStateMachine;
use orckales_core::{Histories, Sequence, sequences};

#[derive(Clone, Debug, PartialEq)]
enum Call {
    Push(u8),
    Pop,
}

/// The grammar of the calls. Its state is the depth of the stack, which
/// decides whether `Pop` is legal.
struct StackCalls;

impl ReferenceStateMachine for StackCalls {
    type State = usize;
    type Transition = Call;

    fn init_state() -> BoxedStrategy<usize> {
        Just(0).boxed()
    }

    fn transitions(depth: &usize) -> BoxedStrategy<Call> {
        if *depth == 0 {
            return any::<u8>().prop_map(Call::Push).boxed();
        }

        prop_oneof![any::<u8>().prop_map(Call::Push), Just(Call::Pop)].boxed()
    }

    fn apply(depth: usize, call: &Call) -> usize {
        match call {
            Call::Push(_) => depth + 1,
            Call::Pop => depth - 1,
        }
    }

    fn preconditions(depth: &usize, call: &Call) -> bool {
        *call != Call::Pop || *depth > 0
    }
}
```

The oracle then has `type History = Sequence<StackCalls>`, and the property has `Histories::generated(sequences::<StackCalls>(1..20))`. The model reads `history.transitions()`. The driver iterates `history.steps()`, so that shrinking first drops the calls that never ran.

Three facts about this grammar:

- The name `ReferenceStateMachine` comes from proptest-state-machine. In Orckales it is the history grammar, not the model. Its state holds only what legality needs. The model of the oracle is a separate function.
- Shrinking deletes calls from a sequence. The method `preconditions` keeps every shrunk sequence legal, so state there each rule that `transitions` relies on.
- A sequence written by hand, `Sequence::new(0, vec![Call::Push(4), Call::Pop])`, owes the same `preconditions`. When it breaks one, its history fails with a framework error that names the call, and neither the driver nor the model gets the sequence.

Sequences are sequential. Orckales does not generate concurrent calls.

The structural cases that matter become constructed histories, for example:

- no rows
- a width of zero
- a tie at a boundary
- repeated changes to one key

Each constructed history names the declared state it enters (ORC-015). Build it from its base, so that random generation varies the values and lengths around the case. In the demo, the constructed histories of the memo append their calls to the calls of the base. A larger run count does not replace a constructed history.

### Generate histories that reach the problem

Once the model can tell the relevant states apart, the histories must put production into them. Random values alone do not create reuse, failed startup, or work after recovery.

Look for relationships and transitions:

- the same key and a fresh key
- one owner and a surviving sibling
- rejection before acquisition and after it
- release before completion and after it
- recovery followed by another operation

Keep healthy peers alive where isolation is part of the promise. A history that ends at "recovery succeeded" may never show broken state on the next use.

Fresh disjoint keys can simplify a driver and exclude the reused-key interaction that the law needs. Repeated `true` reports do not cover `true`, then `false`, then `true` while earlier work is pending. These are different histories, not different random values.

Widening a generator can lose reach in two ways:

- A rewrite can make a previously possible history impossible, even while it adds a dimension.
- A larger domain can make a useful history rarer at the same run budget.

Check possibility with a constructed history, and frequency with the reach counts.

### Control the event, not the handle that reports it

An operation can have several boundaries, in this order:

1. The request is invoked.
2. The response is delivered.
3. The writes are applied.
4. The result is visible.
5. The returned future or handle completes.

The contract says which boundaries come before which. The driver must control and observe the boundaries that the law depends on.

Joining a thread or awaiting a task later does not delay the work that the thread or the task already does. A driver that reads only the final state cannot expose an earlier wrong observation.

Put an explicit hold and release at the event you need. For a law about visibility before application:

1. Production requests data.
2. The driver receives the response, and holds delivery of its writes.
3. The driver records what is visible while delivery is held.
4. The driver releases delivery, and production applies the writes.
5. The driver records what is visible at the promised checkpoint.

The hold must be real. A driver that delivers the writes and only delays its own return controls a different event.

In Orckales the driver is a synchronous function, and a history is a sequence. Put the schedule in the history as data: which event to release, and in which order. The driver applies it step by step with a stand-in that it controls, such as a channel that it has not sent on yet or a clock that it advances by hand. For async production, the driver blocks on each future with an executor that it creates. A driver that leaves the order to real threads, timers, or the scheduler of a runtime gives traces that change between runs, and the determinism check fails it.

### Check that timing helpers establish their premises

A driver often needs helpers such as "wait until the request is blocked" or "let the message reach the worker". Each helper establishes a premise. If it does less than its name says, the oracle can pass without ever reaching the history.

Example: a helper released a lock in the same turn in which it sent a close message. The message was still on its way to the worker, so the earlier request finished first. Close never ran during the wait, and the mutants that it targeted passed.

For each timing helper, do one of these:

- Assert the premise at its checkpoint, for example from a lock inventory or a delivery counter.
- Add a calibration that only a history meeting the premise can reject (ORC-006).

A helper that waits a fixed time proves no delivery. It still needs one of these checks.

### One law can need two schedules

Enumerating more positions is not always enough. Example: a request settles after four completion obligations, `r0` to `r3`. Success must wait for every obligation, and a rejection must not wait for unrelated later work. For a selected obligation `r1`, two schedules ask different questions:

| Question | Schedule | Observation |
| --- | --- | --- |
| Can settlement ignore `r1`? | Hold `r1`. Complete `r0`, `r2`, and `r3`. | The request is still pending. |
| Does a rejection of `r1` wait for peers? | Complete `r0`. Hold `r2` and `r3`. Reject `r1`. | The request rejects at once, with the partial result of `r0` only. |

Completing every peer first isolates the first question and removes the pending sibling that the second question needs. At the last obligation there is no later peer, so that case cannot distinguish the delay.

### Keep the driver on its side of the boundary

A test provider can fix the consumer by accident. Example: a paging provider removed already-delivered rows before it applied the requested limit. That supplied progress that the consumer never requested, and hid a repeated-page bug.

State what the request asks, what the provider promises, and which progress production must arrange. The same applies to reentry. If a callback triggers a second operation only under a condition, assert that the callback and the trigger happened. "If reached, check it" is not evidence that reentry was tested.

When one law must hold in two environments, give each environment its own driver, and share the model, the histories, and the check (ORC-014).

## The driver and the check

### Observe what the contract promises

Choose observations from the promise. Membership, values, order, multiplicity, callback boundaries, error identity, settlement timing, durable storage, and resource ownership are different facts. Record the ones that the law needs, not all of them.

- If an unprojected sort field changes, compare the new order, not only whether the result changed.
- If a callback count matters, check the count before you loop over the callbacks. A loop over no callbacks checks nothing.
- If a failed write must not reach storage later, read the stored data after a later successful operation.

Each comparison should separate the specific wrong behavior from the allowed one.

### Let observations represent violations

Make generated inputs legal. Keep recorded outputs able to be illegal.

Suppose production completes one request twice. A map keyed by request that keeps the last completion hides the violation. Record both events, then compare the promised count. Keep the raw list as it is until the check has seen it.

Likewise:

- Check the parts that must stay unchanged before you reset a change tracker.
- Record values that "should" never appear.
- Keep an order that the contract promises.

Normalize only what the comparison permits.

A panic can be a public fact too. When the contract owes a panic, or forbids one, record it with `caught`, which returns the result of a call or the message of its panic:

```rust
fn driver(&self, input: &String, observe: &mut Observer) {
    observe.observe("parsed", caught(|| parse(input)));
}
```

A panic that the driver does not catch cuts the trace short. It fails the history as a driver crash, unless a law rejects the cut trace. Under the gap check, a crash that no law judged is the gap `crashed`, not a kill.

### Record data that keeps the distinction

An observation is stored as JSON data, and `differs` compares that data. Some Rust values lose a distinction on the way:

| Value | What the data keeps | Record instead, when the law needs the distinction |
| --- | --- | --- |
| `f64::NAN` and the infinities | A plain `f64` records all three as `null`, which also equals `None`. | `float(value)`, which records the texts `NaN`, `inf`, and `-inf` |
| `-0.0` and `0.0` | They differ, because a float is compared by its bit pattern. | When the law permits both zeros, the same zero on both sides, such as `value + 0.0` |
| An integer and a float | The data `7` differs from `7.0`. | The same type on both sides |
| `Some(x)` and `x` | They are the same data. `None` is `null`. | A tagged form, such as `json!({ "some": x })` |
| A `HashSet`, or a list made from a `HashMap` | The order changes from run to run, and the determinism check fails. | A sorted `Vec`, a `BTreeSet`, or a `BTreeMap` |
| A map whose keys are not text or numbers | It does not serialize, and the driver panics. | A list of pairs |

The crate `orckales-core` exports `serde_json`, with `json!` and `Value`, and `serde`. To record a struct or an enum of your own, build the data with `json!`, or derive `Serialize` from the export. Put `#[derive(orckales_core::serde::Serialize)]` and `#[serde(crate = "orckales_core::serde")]` on the type. The package needs no `serde` dependency of its own.

Work counts and state probes count only on the thread that runs the driver. Work that production does on another thread is not counted.

### Check incremental results and publication separately

An incremental system emits changes, while a model often computes a whole result. Compare compatible objects. Accumulate the changes, then compare that state with a full recomputation at the promised checkpoint. Check individual batches too when the contract makes their boundaries visible.

A correct final result cannot show that every earlier publication was coherent. Choose checkpoints that can expose the promised failure, such as a torn publication of old and new halves. Delays that wait until the result is stable hide that failure.

When scheduling allows several results, check for **one allowed explanation of the whole observed history**. Each field approved against a different allowed execution proves nothing, because pieces that are each allowed may never occur together. A bounded oracle checks sampled histories. It is not a proof of every behavior.

### Make the comparison prove its usefulness

Suppose an update check asserts only that the result changed. An empty result passes it. Compare against the exact expected value instead.

Then calibrate the check against known wrong answers (ORC-006). Each calibration corrupts the clean trace of one named history, and the named law must reject it:

```rust
.calibrate_trace("a wrong order", "page rows", HistoryRef::Fixed("two rows"), |trace, _| {
    trace.replace("page", [2, 1])
})
.calibrate_trace("an empty page", "page rows", HistoryRef::Fixed("two rows"), |trace, _| {
    trace.replace("page", Vec::<u32>::new())
})
```

Calibration proves that the check is sensitive. Reach proves that the path ran. These are different claims. A perfect comparison on a path that never runs protects nothing.

### Compare formulations when a model might share the bug

A plain model can copy a wrong semantic assumption. A second formulation gives another way to disagree. This applies when a plausible shared fault and a meaningfully different formulation have been named (ORC-011).

- First state how the two formulations match on empty inputs, duplicates, order, and projection. A transformation that changes the answer cannot show that the two formulations agree.
- A metamorphic relation transforms a history and checks a known relation between the results. Examples are incremental equals recompute, partitions that recombine to the whole, and a round trip.
- Agreement between two paths does not prove that they are independent. Paths that share an operator or a copied code path share its faults. A matching count can hide wrong rows. Use each formulation for the faults that it can separate.

## Evidence

### Test the test

"The oracle passed" combines several claims:

1. Was the property selected?
2. Did it run?
3. Did it reach the intended path?
4. Did its comparison execute?
5. Would that comparison reject the fault under discussion?

Treat them as separate evidence. The unit lines answer the first two, the reach counts the third, the calibrations the fourth, and the gap check the fifth.

For a mutant, record its class, not only "killed". The gap check gives one class to each mutant:

- A law rejected it in a unit that replays (`killed`), or only in the random campaign (`random-only-kill`).
- The owner tests did not end in time (`timeout`).
- Production panicked, or the test process ended, where no law judged it (`crashed`).
- Only a framework check failed, such as reach (`framework-error`).
- Every unit passed (`not-judged`, `extra-work`, `not-observed`, or `unreached`).

These outcomes call for different conclusions, and only the first is a kill. If deleting one clause leaves the same obligation enforced elsewhere, survival does not show that the obligation is unnecessary. If an oracle kills a compound change, it may not distinguish each part. For each class and its instruction, run `cargo orckales docs gaps`. For a survivor whose missing history is not obvious, run `cargo orckales docs mutant-gap-search`.

### Preserve the violation, not merely a red exit

Shrinking keeps the first way a history failed (ORC-010). Keep the violated law, the checkpoint, and the original history beside the reduced one. A replay that ran and did not reproduce the mismatch is not a reproduction.

Capture evidence before cleanup can change it. Copy what the law needs before a rollback runs. Keep the original form of a value when its JSON form would erase the disputed distinction.

A challenge that shaped the design is a regression case afterwards, not a held-out test of that design.

### Vary machinery and premises separately

When you compare implementation candidates, hold the law, the legal histories, and the checkpoints fixed. If removing an index or a cache changes no public result, it is dead code, unless a law states the work that it saves.

Orckales states that law as a work bound. Production counts its work with `orckales_core::work::tick()`, and the property declares `work: Some(ratio)`. In the demo, `slugify` returns an input that is already a slug without reading its characters a second time, and the property declares `work: Some(1.0)`. A mutant that only loses that shortcut gives the same slugs for more work, and the law `work bound` kills it. Without the bound, the same mutant is the gap `extra-work`.

If a premise changes instead, derive which guarantees still follow. Delivery may duplicate, ordering may tie, or the client may see only part of the source. A failure under a changed premise may call for more provider data or a law decision, not another algorithm.

### Simplify machinery without changing the question

Before you remove or combine oracles, name what remains: the valid history, the expected outcome, the production path, the observation, and the oracle that receives them. "Retry the parent" turning into "delete the parent" changes the behavior, even when the replacement is shorter and green.

Other reductions are legitimate. An expectation can contradict the contract. Two branches can enforce the same law. Removing a redundant branch need not remove its law.

Share stable mechanics, such as cleanup, where they are truly interchangeable. Keep domain truth small and reviewable. Several independent models should not grow into one miniature implementation to reduce duplication.

### Reusable boundary laws

Consider these laws when the contract has the matching boundary. They are prompts, not requirements. If one does not apply, say why in `limits`, and add no empty case.

- **Real-provider conformance.** Freeze representative values from each supported provider version. Show that the driver's stand-in accepts them before it stands in for that provider (ORC-014).
- **Minimal ambiguity.** Include the smallest valid input for every branch of a classifier. Rich values that carry several redundant signals do not cover a one-field collision.
- **Name invariance.** Renaming a developer-controlled name must not change a result, unless the contract gives the name meaning.
- **Representation symmetry.** Two forms of one input that the contract treats as the same must give the same public result or the same documented error.
- **Await-boundary transitions.** Hold each relevant `.await`. Change ownership, leadership, generation, cancellation, cleanup, or restart state, then release it. Compare the result with the contract for that transition.
- **Local and remote agreement.** Data sent across a transport must mean the same on both sides. Live local references stay local.
- **Partial-construction cleanup.** Fail each construction step after it acquires a resource. Keep the primary error, and show that every acquired resource is released exactly once.
- **Value and work.** When bounded work is promised, check the exact result and a work count. A correct result alone does not establish the work law.
- **Build profile.** A test build panics on integer overflow and runs `debug_assert!`. A release build does neither by default. A law about arithmetic at a limit that only a test build checked says nothing about a release build.

An unchecked prompt is not evidence that the law it names holds.

## Instrument cards

Use a card when a specific uncertainty makes ordinary implementation or review insufficient. Read only the card that fits. The cards are reasoning aids. They add no requirement, and no order is required.

| Uncertainty | Run | Result |
| --- | --- | --- |
| What behavior should this subsystem promise? | `cargo orckales docs law-discovery` | A sourced candidate law, competing predictions, and a distinguishing witness. |
| Could the implementation, the model, or the law itself be wrong? | `cargo orckales docs challenge-review` | Concrete challenges at named levels, their evidence, and repair conditions. |
| Would a plausible wrong implementation still pass the oracle? | `cargo orckales docs mutant-gap-search` | A semantic mutant and what its survival shows. |
| Do sound obligations conflict under the same conditions? | `cargo orckales docs tension-scan` | A traced collision, a missing distinction, or no supported tension. |
| Should these laws or concepts be merged, split, replaced, or removed? | `cargo orckales docs law-restructuring` | Another organization and a check of what it preserves or loses. |
| Is this model the smallest one that keeps the law, and what does a simplification change? | `cargo orckales docs design-grammar` | Parts with jobs and witnesses, open rule conflicts, a reduced model, and a two-way comparison for each simplification. |

The cards are adapted from the instrument cards of `@tanstack/oracles`, which adapts them from Field Lab instruments.
