---
description: The complete list of requirements for an oracle, by id
---

# Oracle checklist

Version 1 (2026-12-08). Cite requirements as `ORC-NNN (checklist v1)`.

This is the complete list of requirements for an oracle that uses Orckales. The review skill reads it in full, and the design skill cites it by id. Other documents explain techniques. They add no requirement unless they cite an id here.

It is adapted from version 1 of the `@tanstack/oracles` checklist (2026-11-10). The ids are the same, so a citation of an id names the same requirement in both. The last section lists every difference.

Terms follow the glossary, which `cargo orckales docs glossary` prints.

## How to read a requirement

The word `MUST` marks what is required when the trigger applies. The word `SHOULD` marks what is expected, unless a review accepts an explicit, technically grounded reason to do otherwise. The word `MAY` marks what is optional. Only these uppercase words inside a requirement block create a requirement.

Each requirement says who enforces it:

- **Runtime.** What `orckales-core` enforces when the property builds or runs. A property that the runtime refuses fails in a unit named `registration`, before any history runs, and the failure names the problem.
- **Lint.** What `cargo orckales lint` reports in an oracle file. Each lint is forbidden, so an `#[allow]` attribute in the code cannot silence it.
- **Reviewer.** What only a person or a reviewing agent can check.

Work with each enforced part as it is. A workaround is a finding, even when the tests pass.

An **important generated property** is a property that protects a reusable law, claims coverage beyond named examples, or demonstrates a bug-class repair. A fixed regression or a bounded enumeration is not one merely because it uses test data.

Score the stated obligation. The presence of a heading, a comment template, or a helper scores nothing.

## Who enforces what

| Id | Requirement | Runtime | Lint | Reviewer |
| --- | --- | --- | --- | --- |
| ORC-001 | Contract authority and limits | The record fields exist and hold text | | The authority is real, and the limits are honest |
| ORC-002 | Independent judgment | | `orckales_impure_model` | The model shares no semantic machinery with production |
| ORC-003 | Distinguishable oracle responsibilities | The parts are separate, and only the check gives a verdict | | The prose |
| ORC-004 | Generated-history grammar controls | | | All of it |
| ORC-005 | Production path and observation | An observation is data | | The path, the observation, and the checkpoint |
| ORC-006 | Checker calibration | Enforced | | The wrong answer is plausible |
| ORC-007 | Fixed and random campaigns with direct replay | Enforced | `orckales_raw_proptest` | |
| ORC-008 | Stateful-model minimality | | | All of it |
| ORC-009 | Vocabulary mapping | | | All of it |
| ORC-010 | Failure fidelity and cleanup | Shrinking keeps the failure | | Cleanup |
| ORC-011 | Independent second formulation | | | All of it |
| ORC-012 | Review evidence | | | All of it |
| ORC-013 | Distinguishing witness for a reusable boundary law | | | All of it |
| ORC-014 | Controlled-premise handoff | | | All of it |
| ORC-015 | Declared reach | Enforced | | Reach is a predicate, not a literal example |
| ORC-016 | Law-only oracle files | | `orckales_unit_test`, `orckales_disabled` | A fixed regression states no expected answer of its own |

## There are no exits

No requirement here can be met by declaring something out of reach.

- There are no equivalent mutants. A surviving mutant shows a missing history, observation, law, or work bound, or dead code.
- An effect that no check observes is an effect that the driver does not record. Record it, or remove the code that causes it.
- The gap check excludes no owned code. An attribute `#[mutants::skip]` and an exclusion in `.cargo/mutants.toml` remove mutants before the gap check sees them, so each one on owned code is an exit and a finding.
- A mutant of cargo-mutants that does not build is `unviable`. It is not a gap. An authored mutant that does not build is `does-not-apply`, which is a gap, so correct the mutant.
- A gap that nobody can kill or remove is a framework bug. Stop work on it, and report it to the maintainer with the mutant id and the evidence.
- A mutant that no oracle could possibly detect is invalid. cargo-mutants can make one, and Orckales does not filter it, so report it as a framework bug. The author does not decide that a mutant is invalid, and the label does not close a gap.

## Requirements

### ORC-001: Contract authority and limits

- **Trigger.** A test computes or constrains an expected product result.
- **Obligation.** The oracle MUST identify the promised law, its authority, and the limits of the claimed result.
- **Runtime.** The structs `Property` and `Law` have no optional record field. A property whose `id`, `law.statement`, `law.authority`, or `law.limits` is empty is refused.
- **Reviewer.** A reviewer can trace the expected result to an approved API, a contract document and section, or a decision with who made it (name and GitHub login) and its date. The reviewer can also say what the oracle does not establish. Production output is evidence. It is never authority.
- **Not required.** A complete list of every behavior outside the subsystem.

### ORC-002: Independent judgment

- **Trigger.** An oracle compares production with an expected result.
- **Obligation.** The expected result MUST be derived independently of the production semantic machinery that it judges.
- **Lint.** The lint `orckales_impure_model` reports a clock, randomness, a sleep, or the environment inside `model`, `check`, or `reached` of an `impl Oracle`.
- **Reviewer.** The model receives the history and the trace. It may read the inputs that the driver recorded, never production's outputs. Nothing enforces this. The model, alternate implementation, or relation does not import or reproduce the relevant production classifier, transition, comparator, or state machine without a separately justified trusted base. An oracle file under `tests/` sees only the public API of the package, which keeps private helpers out of the model. A public helper is still production.
- **Not required.** Independence of the driver. The driver is expected to call the real production entry point.

### ORC-003: Distinguishable oracle responsibilities

- **Trigger.** Any oracle.
- **Obligation.** The oracle MUST be a literate program.
  - Opening prose MUST state the law and its limits before the mechanics.
  - Prose beside the model MUST explain why its independent rule predicts the promised result.
  - The oracle MUST explain its legal histories, production path, public observations, and the checkpoint where the check compares, beside the relevant code.
  - The contract, model, history grammar, driver, and check MUST remain distinguishable.
  - A change to the executable law MUST update its prose in the same change.
- **Runtime.** The `Oracle` trait takes `model`, `driver`, `check`, and `reached` as separate methods, and `Property` takes `law`, `owns`, and `histories` as separate fields. The driver returns nothing, and only `check` returns a `Verdict`. A panic in the driver is a driver crash, not a verdict.
- **Reviewer.** A reader learns the contract from the prose and the code together. A compact oracle may use one opening comment and short doc comments beside its code.
- **Does not satisfy.** Code alone, headings without explanations, or explanations that exist only in a pull request.

### ORC-004: Generated-history grammar controls

- **Trigger.** A generated property claims coverage of a legal history or input grammar.
- **Obligation.** The change MUST account for reconstruction, ablation, range, and exclusion for that grammar.
- **Reviewer.** The evidence shows all four controls:
  - **Reconstruction.** The grammar can generate every known valid witness within the claimed scope. A fixed or constructed history that leaves the bounds of the grammar is named in `limits`.
  - **Ablation.** Each declared axis, rule, or overlap has a stated semantic contribution.
  - **Range.** The bounded domains and marginal cases are stated.
  - **Exclusion.** A nearby invalid history or state is named, and the grammar rejects it.
- **Contract changes.** A change that narrows the grammar, a `prop_filter`, the transitions of a state machine, or its preconditions removes histories from the claim. It is a contract change, and it MUST say which previously legal histories it removes and why.
- **Evidence location.** Executable checks are preferred when they are cheap to keep. Comments or pull-request evidence MAY carry the rest.
- **Not required.** One test per control, or a Cartesian product of unrelated axes.

### ORC-005: Production path and observation

- **Trigger.** Any oracle used as product evidence.
- **Obligation.** The driver MUST exercise the named production entry point and MUST record the promised public observation at the named checkpoint.
- **Runtime.** The driver records observations with `observe.observe(checkpoint, value)`. An observation is data. A value that does not serialize to JSON panics in the driver, which fails the history.
- **Reviewer.** The intended path ran, and the check ran at the checkpoint. The observations can represent the violations relevant to the law, including duplicates, omissions, order, or partial output when those are contractual.
- **Information sufficiency.** When a concrete hypothesis says a public result is owed at a checkpoint before the production path has the facts it needs, the evidence MUST show whether those facts arrive by then. If they do not, the claim is unresolved. A green comparison after later delivery MUST NOT be cited as proof of the earlier result.
- **Not required.** Observing internal facts that the contract does not expose.

### ORC-006: Checker calibration

- **Trigger.** An important generated property, or a claimed oracle repair.
- **Obligation.** The evidence MUST name at least one plausible wrong answer or design and show that the relevant law rejects it.
- **Runtime.** Enforced, and for every property. The macro `oracle_property!` takes a calibrated property only, so a property without a calibration does not compile into a test. A calibration names a wrong answer, the law that must reject it, and the one history it corrupts. The wrong answer is a corrupted trace (`calibrate_trace`) or a mutant driver (`calibrate_driver`). The unit of a calibration fails unless all of these hold:
  - The selected history passes clean.
  - The corruption applies and changes the trace, or the mutant driver ends without a panic.
  - The check rejects the wrong answer under exactly the named law.
  - The difference of the violation contains the text given with `with_difference`, when one is given.
- **Reviewer.** The wrong answer is plausible, it reaches the intended checkpoint, and the law reports the distinguishing failure.
- **Conditional obligation.** When the gap check runs a production mutant, the evidence MUST record its class. When a mutant is applied by hand, the evidence MUST record its outcome as one of: a law violation at the intended checkpoint, a crash, a failure of a framework check, a timeout, a build failure, or survival. A survivor is a gap.
- **Not required.** Checking in a mutant.

### ORC-007: Fixed and random campaigns with direct replay

- **Trigger.** An important generated property.
- **Obligation.** The same property, generators, driver, check, and budget MUST run with fixed seeds and without a seed, and a failure MUST be replayable directly.
- **Runtime.** Enforced. A generated property runs one campaign for each fixed seed and one random campaign, with the same strategy, check, and run budget. The variable `ORCKALES_RUNS_MULTIPLIER` multiplies the run budget of the random campaign only. A property with no fixed seed, or with `runs` of 0, is refused. A failure prints a `replay:` line, and the line of the random campaign carries its seed as `PROPTEST_RNG_SEED`. The determinism check fails a property whose history gives two different traces, because a failure of that property would not replay.
- **Lint.** The lint `orckales_raw_proptest` reports `proptest! { }`, `prop_state_machine! { }`, and a hand-made `TestRunner` in an oracle file. Generated tests go through `oracle_property!`, which carries the law record, the calibrations, and reach.

### ORC-008: Stateful-model minimality

- **Trigger.** A change introduces, removes, combines, or splits state in a stateful model.
- **Obligation.** The change MUST explain whether a legal continuation of one or more actions can distinguish states that the model proposes to treat as equal, by a later observation or by which actions are legal.
- **Reviewer.** A distinguishing history justifies retained state. Removed state needs a reasoned argument that it cannot change a promised observation or the legality of an action.
- **Not required.** An executable mutant for every model field.

### ORC-009: Vocabulary mapping

- **Trigger.** A model combines or splits production concepts, or introduces a model-only term that could be mistaken for a production concept.
- **Obligation.** The oracle MUST map the differing concepts explicitly. It MUST use the project's term for a shared domain concept, and the term of the Orckales glossary for an oracle concept.
- **Reviewer.** A reviewer can translate model actions, states, and checkpoints to production boundaries without guessing.
- **Not required.** A mapping for local data holders whose meaning is unambiguous.

### ORC-010: Failure fidelity and cleanup

- **Trigger.** Shrinking, capture, or cleanup can replace or erase an oracle failure.
- **Obligation.** The oracle and its runtime MUST preserve the original violated law and checkpoint, keep cleanup diagnostics distinguishable, and release their resources.
- **Runtime.** Enforced for shrinking. Once a history fails one way, a smaller history that fails another way counts as passing, so the reported counterexample still shows the first failure. A violation of one law and a violation of another law are two ways to fail.
- **Reviewer.** The driver releases what it created before it returns or panics. A value whose `Drop` releases the resource does so on both paths. The driver records the primary error and each cleanup error as separate observations, so that neither replaces the other. A panic inside `Drop` while another panic unwinds aborts the test process, and then no unit reports.

### ORC-011: Independent second formulation

- **Trigger.** A reviewer names a plausible semantic fault that production and the model could share, and a meaningfully different formulation could distinguish it.
- **Obligation.** The change SHOULD add that formulation. If it does not, the evidence MUST say why it is impractical and keep the risk in the oracle's limits.
- **Reviewer.** The second formulation states its equivalence or metamorphic relation, including differences in ordering, projection, duplicates, and empty results.
- **Does not satisfy.** Agreement between two structurally identical paths.

### ORC-012: Review evidence

- **Trigger.** A change claims that an oracle is new, repaired, or fully audited against this checklist.
- **Obligation.** The review evidence MUST record the outcome of every other applicable requirement and MUST name the requirements that do not apply, each with a reason tied to its trigger.
- **Bug-class closure.** A claim that a change eliminates a bug class MUST name the boundary of the class as a contract, a history, a production path, and an observation. It MUST also name the original distinguishing witness, the nearby distinguishing witnesses, and a wrong design that is rejected at the intended checkpoint. Unresolved in-scope combinations of contract, history, production path, and observation go in the `limits` of the oracle. A known reachable counterexample prevents a closure claim.
- **Evidence location.** Evidence that decides the verdict and lives outside the oracle MUST be in a versioned record tied to the reviewed commit. An editable pull-request description alone does not satisfy this requirement.

### ORC-013: Distinguishing witness for a reusable boundary law

- **Trigger.** An oracle is cited as protecting a reusable conditional, threshold, or range law beyond its named examples.
- **Obligation.** The evidence MUST show a legal witness that reaches the premise of the law, and a nearby in-domain witness whose observation distinguishes the law from a plausible wrong boundary or consequence. If those witnesses are unavailable, the claim MUST be limited to the tested cases, and the gap MUST be stated in `limits`.
- **Reviewer.** The evidence names the wrong rule and the case that rejects it. For a numeric threshold, cases on opposite sides are not enough if a misplaced threshold still produces every expected result.

### ORC-014: Controlled-premise handoff

- **Trigger.** A controlled provider or host supplies a premise that matters to an oracle result, and that result is cited as evidence for behavior with the real provider or host.
- **Obligation.** The evidence MUST identify that premise. It MUST either point to a receiving witness in which the real provider supplies the same premise, or state the cross-boundary claim as unresolved in `limits`.
- **Shared law.** When both environments check the same law, the receiving witness SHOULD be a second property with another driver. Its oracle reuses the model, the histories, and the check, and supplies only its entry point, premise control, and observations.
- **Not required.** An end-to-end run inside every component oracle. An oracle whose claim is limited to the controlled boundary needs no real-provider witness.

### ORC-015: Declared reach

- **Trigger.** A change adds or changes an important generated property, its histories, or its driver, or cites one as evidence for a bug-class repair.
- **Obligation.** The property MUST declare the states that its laws depend on, and a history MUST be constructed to enter each one.
- **Runtime.** Enforced.
  - In a generated source, a constructed history must name every declared state, or the property is refused.
  - Each constructed history is a unit that runs over `bases` bases, 5 by default. It fails when it does not enter each state it names on every base. The bases come from the first fixed seed, so a new constructed history changes no other unit.
  - In an enumerated source, every history runs, and the unit fails when no history entered a declared state.
  - A fixed history fails when it does not enter a state it names.
  - A history fails when `reached` or the driver reports a state that is neither declared nor measured.
  - A state that random histories reach only by chance goes in `measured`, which is counted and not required.
- **Reviewer.** Reach is a predicate over the history or the trace in `reached`, a report from the driver with `observe.reach`, or a state probe in production. A literal example is not reach. A fixed history is a regression, not reach. Each constructed history enters its states once for each base, so a law that needs a state entered N times needs N bases or N constructed histories.
- **Acceptance evidence.** The run prints one line for each unit with how many histories entered each state. For a passing test, `cargo test -- --nocapture` shows the lines.

### ORC-016: Law-only oracle files

- **Trigger.** A file defines an oracle, its histories, or a campaign.
- **Obligation.** The file MUST NOT contain ordinary example-based unit tests. Fixed regressions MUST be inputs to the same model, driver, and check as the campaign, and MUST NOT state their own expected answers.
- **Lint.** The lint `orckales_unit_test` reports a plain `#[test]` function in an oracle file. The lint `orckales_disabled` reports `#[ignore]` and `#[should_panic]`.
- **Gap check.** The gap check runs only the tests of the properties that own a mutant, so a plain test judges no mutant.
- **Does not satisfy.** Renaming a unit test, adding contract prose, or wrapping fixed expectations in a property.

## Changes from the `@tanstack/oracles` checklist

Each change keeps the purpose of the requirement. No requirement was removed.

| Id | Change | Reason |
| --- | --- | --- |
| All | The notes "Framework" and "Author" became "Runtime", "Lint", and "Reviewer" | They say which part of Orckales enforces a requirement, and what is left. |
| All | "Plan" became "history" | The `Oracle` trait has no step that resolves a history into a plan. The model, the driver, and the check read the history. |
| No exits | The exclusions for probe-only code and for the `super()` region are gone | The gap check excludes no owned code, and Rust has no `super()` region. |
| No exits | The rule against `#[mutants::skip]` and `.cargo/mutants.toml` exclusions is new | cargo-mutants obeys both before the gap check lists the mutants. |
| ORC-004 | A fixed or constructed history may leave the bounds of the grammar, with a line in `limits` | The runtime does not check a hand-written history against the grammar. |
| ORC-005 | The error `OracleDataError` became a panic in the driver | An observation that is not data panics where the driver records it. |
| ORC-006 | Every property needs a calibration, and each calibration names its history | The type of `oracle_property!` requires it. |
| ORC-006 | The outcomes of a mutant are the classes of the gap check. For a mutant applied by hand, "unreached path" is gone | The gap check measures coverage, and a run by hand does not. |
| ORC-007 | The raw campaign APIs are those of proptest | The engine is proptest. |
| ORC-010 | The `AggregateError` example became separate observations and `Drop` | Rust has no aggregate error type in its standard library. |
| ORC-015 | A constructed history is a unit of its own, not a part of every campaign | The runtime runs it once over its bases. |
| ORC-016 | The clauses about compile-time type oracles are gone | Orckales has no type-oracle facility. |
| ORC-016 | "Unregistered kill" is gone | The gap check does not run a plain test, so it reports nothing for one. |
