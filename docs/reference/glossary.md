---
description: The terms of oracle testing, one meaning each
---

# Oracle glossary

This glossary owns the terms for oracle work with Orckales. The project's own glossary or architecture documents own its domain terms. Use one term for one concept, and repeat it.

For the types and methods named here, run `cargo orckales docs api`. For the output of the gap check, run `cargo orckales docs gaps`.

## Laws and evidence

| Term | Meaning |
| --- | --- |
| law | A promised behavior, stated so that a reader could predict an observation without reading production. A property states it in `law.statement`. One property can enforce several laws. Its statement then holds one sentence for each, and its check gives each one a name. A violation, a calibration, and the gap report use that name. |
| authority | Where a law comes from: an API or contract document and section, or a decision, with who made it (name and GitHub login) and its date. A property states it in `law.authority`. Production output is evidence, never authority. |
| limits | What a property does not establish. A property states it in `law.limits`. Unresolved parts of a law go here. |
| potential oracle | A candidate oracle that the agent proposes in the conversation. It holds the public behavior the oracle would own, its contract as calls and results, its potential laws, and its open questions. Each potential law is a "For every" sentence with its authority and what the probes showed. The developer approves the laws that the authority decides before the oracle file is written. |
| probe | A small program that calls the real public API with chosen inputs and records what happens. A finding needs one. Probes find the constraints, dynamics, and boundary conditions that become an oracle's laws and histories. A probe is not a state probe. |
| law status | One of three values. An `adopted` law has an authority, and a developer approved it. On a shared repository, its maintainers confirm it in review. An `observed` law is what production does, and nobody has adopted it. An `open` law is a question for the maintainer. Only an adopted law becomes an expected result. |
| rival | A plausible different law that predicts a different observation for some history. |
| witness | A history that shows something: that a state is reached, that two laws differ, or that a distinction matters. |
| distinguishing witness | A legal history where a law and its rival, or two model states, predict different observations. |
| allowed set | The answers a model accepts where the contract leaves a choice open, such as an order of independent events. The check accepts any member. This is how an oracle keeps an implementation's freedom. |
| dynamics | How the result or the state changes with each action or input. The model's rules state them, and the histories vary them. |
| constraint | What holds in every history, whatever happens, such as a count that never exceeds its limit. The check tests it at every checkpoint. |
| boundary condition | An edge of the domain or the lifecycle, where real behavior and most defects live. Examples are empty, zero, `-0.0`, `NaN`, an integer limit such as `u8::MAX`, at capacity, and cleanup. Each one needs a constructed history or an open question. |
| adjacent form | A different design that keeps every adopted law: another representation, allowed-set choice, or production structure. It is offered so that the developer can pick. |
| oracle | The parts that judge production behavior: law, histories, model, driver, and check. In code, the `Oracle` trait holds the model, the driver, the check, and reach. The property holds the law and the histories. |
| oracle file | A `.rs` file that declares an oracle property: one of its lines starts with `oracle_property!` or `orckales_core::oracle_property!`. Its tests are oracle properties only. By convention its name is `tests/<subject>_oracle.rs`. The lints apply to oracle files only. |

## The parts of a property

| Term | Meaning |
| --- | --- |
| property | One law record and everything that enforces it: the struct `Property { id, law, owns, oracle, histories, work }` with at least one calibration. The macro `oracle_property!(name, property)` declares it as one test. |
| history | Starting conditions plus a sequence of actions, inputs, or events, including timing. In code it is the `History` type of the oracle. The history of a pure function is its input. |
| history grammar | The values, actions, constraints, and schedules that can form legal histories. In code it is the proptest strategy given to `Histories::generated`. For call sequences it is a `ReferenceStateMachine`, passed through `sequences`. |
| model | The part that gives the expected result of a history without production. It is pure. It may read the inputs that the driver recorded in the trace, never production's outputs. |
| driver | The part that runs a history through the real production entry point and records observations. It returns nothing, so it cannot decide a verdict. |
| observation | One recorded public fact, recorded with `observe.observe(checkpoint, value)`. It must be data: a value that serializes to JSON. |
| trace | The ordered observations of one history. |
| checkpoint | The exact point where the contract owes an observation. In code it is the name that the observation carries. |
| check | The part that compares the trace with the model and reports a violation. Only the check can fail a law. |
| violation | A check's report that a history broke a law at a checkpoint. |
| calibration | A named wrong answer and the law that must reject it. The wrong answer is a corrupted trace or a mutant driver. |
| campaign | One run of a generated history source over its run budget: one fixed-seed campaign for each seed in `fixed_seeds`, or the random campaign. |
| unit | One part of a property's run that passes or fails by itself: a campaign, a constructed history, a fixed history, the enumerated list, a calibration, or the determinism check. Two more units run no history, and each shows only as a failure: `registration`, when the runtime refuses the property, and `work bound`, when the property declares `work` and no history counts any. A failure and a gap name the unit. |
| route | How the histories of a unit were chosen: `fixed seed`, `fixed history`, `case` for the enumerated list, `random seed`, `calibration` for a calibration and for the determinism check, or `no history` for a unit that runs none. A failure on any route except `random seed` repeats on every run. A unit on the route `calibration` or `no history` judges no mutant. |
| determinism check | The unit that runs sample histories twice. It fails when the two traces or the two work counts differ, because a failure of that property would not replay. |
| replay | Rerunning a recorded failure from the command that the failure prints on its `replay:` line. |
| shrinking | Reducing a failing history while it still fails the same way. |
| bounded exhaustiveness | Running every case inside stated finite bounds, with an enumerated history source, `Histories::enumerated`. |

## Reach

| Term | Meaning |
| --- | --- |
| reach | The declared states that a history entered. |
| declared state | A state named with `.state(...)`. In a generated source, a constructed history must enter it. In an enumerated source, at least one history must enter it. |
| measured state | A state named with `.measured(...)`. The run reports how often histories enter it, but nothing requires it. |
| constructed history | A history built from a generated one, its base, so that it enters named declared states. Only constructed histories make reach required. |
| fixed history | A named history, such as a regression. It is not reach. |
| state probe | A production call, `orckales_core::probe(state, entered)`, that reports where production decides to enter a state. It does nothing outside a running history. Production depends on `orckales-core` with `default-features = false` for it, which builds neither proptest nor serde. |

## Work

| Term | Meaning |
| --- | --- |
| work | A count that production or a driver reports while a history runs, with `orckales_core::work::tick()` and `work::add(units)`. It is a count, never a time, so it is the same on every machine. |
| work bound | The `work` field of a property, as `Some(ratio)`. Under the gap check, a unit fails under the law `work bound` when a mutant makes it do more than `ratio` times the work that the baseline did in that unit. It kills a mutant that gives the same results for more work, such as a lost shortcut. |

## Gaps

| Term | Meaning |
| --- | --- |
| owns | The production code an oracle answers for, listed in the `owns` field of its property. An entry is a source file relative to the package (`src/slug.rs`), or a function, type, or module in it (`src/slug.rs#slugify`, `src/memo.rs#Memo`). The gap check judges owned code only. In conversation, an oracle owns a public behavior, and its `owns` list names the code that produces it. |
| owner | A property whose `owns` list covers the code of a mutant. A mutant can have several owners. |
| gap check | The command `cargo orckales gaps`. It runs the oracle properties of a package against unchanged production, and then against each mutant of the owned code. It reports every gap with one instruction. |
| baseline | The run of the oracle properties with no mutant active. Each mutant is judged against it. |
| mutant | A small deliberate change to owned production code. cargo-mutants makes the mutants of a run, and `--mutants` adds the authored mutants. Every mutant is deliberately wrong, so do not qualify the word. An `excluded` entry is not a mutant: cargo-mutants makes no mutant of the code that the entry names. |
| authored mutant | A mutant that a person or an agent wrote as a patch: the source file, the text to find in it, the text that replaces it, the intent, and the author. The gap check applies it in place, judges it as it judges a mutant of cargo-mutants, and restores the file. |
| kill | A mutant that a law rejects in a unit of an owner on any route except `random seed`. A plain `#[test]` kills nothing, because the gap check runs only the tests of the owners. |
| survivor | A mutant that every unit of its owners passed. Every survivor is a gap. |
| gap | Owned behavior that the oracles do not judge. The gap check reports it as a mutant that no law rejected on a route that replays, or as an `excluded` entry. The gap of a mutant closes only when a law kills the mutant or the code is removed. The gap of an `excluded` entry closes only when its `mutants::skip` attribute or the code is removed. |
| class | What the gap check says about one entry of its result: a mutant or an `excluded` entry. The classes `killed` and `unviable` are not gaps. The gap classes of a mutant are `random-only-kill`, `crashed`, `framework-error`, `timeout`, `not-judged`, `extra-work`, `not-observed`, `unreached`, `blocked`, and `does-not-apply`. The gap class `excluded` is the class of an `excluded` entry: owned code that a `mutants::skip` attribute hides from the check. It is a gap. It is not a mutant. |
| exit | Any reasoning or setting that puts a gap out of reach: calling a mutant equivalent or unobservable, accepting a gap, or hiding code from cargo-mutants with `#[mutants::skip]` or an exclusion in `.cargo/mutants.toml`. None is allowed. |
| framework bug | A gap that no kill or removal can close. The agent stops work on that gap and reports the mutant id and the evidence. |
| exclusion control | The control of ORC-004: a nearby invalid history that the grammar rejects. It is required. It is distinct from a quiet exclusion, which is a finding. |
| dead code | Code whose removal no legal history can observe. Remove it. |
| invalid mutant | A mutant that no oracle could possibly detect. Meeting one is a framework bug to report. The author never decides that a mutant is invalid, and the label does not close a gap. |
| unviable mutant | A mutant of cargo-mutants that does not build. It is not a gap, and it needs no action. |
| does-not-apply | An authored mutant that nothing judged, because its source is no file of the package, its text to find does not occur exactly once in the source, or the package does not build with it. It is a gap. Its instruction says what to correct in the mutant. |
| partial run | A run of the gap check that `--only`, `--source`, or `--property` restricts to a part of the package. Its counts are not the result of the package. |
| failing law | A unit that fails with no mutant active. It judges nothing. The gap check leaves it out, and the passing units of the same property still judge. |
| unreached | A survivor in code that no history of its owners reaches. Its instruction asks for a history that reaches the code. |
| blocked | A mutant that nothing judged, because every one of its owners has no passing unit with no mutant active. Its instruction names the owners. A run in which an oracle file fails with no mutant active is provisional. |
| unowned | Production code that no property owns. The gap check lists its mutants in `note` lines and in the report, and judges none of them. |
| evidence record | One line of JSON that a property run writes for the gap check. A property record holds the law record and the `owns` list. A unit record holds how one unit ended, its work, a hash of its traces, and its reach. |
| RED | The extended oracle failing on unchanged production. It shows that the oracle can see the defect. |
| GREEN | The same oracle passing after the change. |

There is no "equivalent mutant" and no "unobservable effect". A survivor shows a missing history, observation, law, or work bound, or dead code. An effect that no check sees is an effect that the driver does not record.

## Model alignment rule

For every model state, action, and observation, apply one of these rules:

1. If it represents a production concept, use the production term.
2. If it combines production concepts, name the abstraction and list what it combines.
3. If it splits one production concept, qualify each part and state the split.
4. If it exists only in the model, say so. Give it a name that production does not use.

Aligned names do not mean copied logic. A model shares the names of production's queues, caches, and helpers. It does not call them.
