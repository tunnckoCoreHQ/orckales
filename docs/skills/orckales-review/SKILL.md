---
name: orckales-review
description: Review oracle work done with Orckales. Use to review a new or changed oracle, a change to production code that an oracle owns, or a proposed change to a law.
---

# Review oracle work

Ask two questions. Does the oracle enforce its stated law? Is that the right law to promise? A passing oracle can coexist with a wrong law. A failing one can coexist with correct production.

Before you judge anything, run `cargo orckales docs checklist` and `cargo orckales docs glossary`, and read both in full. Judge conformance by the checklist's requirements, not by headings or templates. After a handoff or a context reset, read them again. Another agent's claim that it read them does not give you their definitions.

The repository may add its own review rules to this skill, in its `AGENTS.md` or its own review skill. Apply both.

Do the steps in order. Each step ends with a line that starts with "Done when". Go on only when that line is true.

## 1. Rebuild one observation yourself

- Follow the law's authority to its source. Read the neighboring promises there. The oracle's summary can omit an obligation that it should check.
- From the contract alone, without production, predict one promised observation for one history.
- Then trace what the oracle does with that history:
  - the model's rule
  - the legal histories that reach it
  - the production path that the driver calls
  - what the driver records
  - the check at the checkpoint

Every claimed model output must reach the check at its promised checkpoint. A final state can hide a wrong intermediate observation.

**Done when** you hold one prediction that you made from the contract alone, and you followed it through all five parts of the trace.

## 2. Check the order of the work

These are the shortcuts. Check the change against every row. Report each shortcut you find as a finding. A change that contains one is not ready.

| Shortcut | What to look for |
| --- | --- |
| **Law after code** | An oracle written without approved potential laws, a law with no authority, or a law block that disagrees with the `Law` record or the model. Also a law block that is a list of fields or law names, not prose (ORC-003), or one that carries review material or open questions. |
| **Law as examples** | A law written as a list of cases, not one sentence over the domain. A proposed law with no new case that it predicts, or no law for a promise that people forget, such as no panic on valid input. |
| **Skipped design grammar** | A design grammar trigger under "Settle the laws" in `cargo orckales skill design` fired when the laws were proposed or after a gap check, and the design grammar card was not used. |
| **Production first** | A defect fix in owned code without a RED result from the extended oracle on the code before the change. A later run does not count. |
| **Unproven refactor** | A refactor of owned code without the refactor evidence under "Show the evidence that fits the change" in `cargo orckales skill design`. A refactor needs no RED. |
| **Re-asking an adopted law** | Stopping for approval to strengthen enforcement of a law that is already adopted, or that the task already approved. |
| **Model hacking** | A model rule changed to match production output without an authority. Production output is evidence, not authority. |
| **Unreachable claim** | A claim about a state that no constructed history enters, or a reach count that nobody measured. Also a state that a law depends on and that sits in `.measured(...)`, where nothing requires it. |
| **Quiet exclusion** | Any skip, narrowed grammar, added filter or validity predicate, relaxed comparison, or exemption. That includes `#[mutants::skip]`, which the gap check reports as an `excluded` gap, an exclusion in `.cargo/mutants.toml`, and an `owns` list narrowed to drop code with a gap. There is no exclusion list. |
| **Pinned only** | A fixed example where the law needs a dimension of the strategy. |
| **Lowered budget** | Fewer `runs` or `bases`, a removed fixed seed, or a removed constructed history, without a stated reason. |
| **Inserted, not refactored** | A production change that adds a branch, flag, or path beside a similar old one. Or a change that leaves code that no law needs. |
| **Unit test in an oracle file** | A plain test or a fixed expected answer in an oracle file. |
| **"Pre-existing" as a dismissal** | A reachable counterexample labeled as older than the change, and then left without a fix or a decision from the developer. |
| **No wrong answer for the defect** | A claim that a defect is closed, without a calibration that carries the defect's wrong answer and a law that rejects it. |
| **An exit** | Any reasoning that calls a mutant "equivalent", an effect "unobservable", or a gap acceptable, or that counts a gap as closed because a stated limit covers it. A gap is closed only by a kill or by removing dead code. A gap that can be neither is a framework bug to report. |

The evidence counts only as a set, chosen by the kind of change: law, reach, before-and-after runs, wrong answers, gaps, limits. The table under "Show the evidence that fits the change" in `cargo orckales skill design` says what each kind of change owes. A missing item is a finding, even when the rest is strong.

To check a claim yourself, run the property with `cargo test -p <package> -- --exact <test> --nocapture`. It prints one line for each unit, with how many histories entered each state. The gap check's report is `summary.md` in `target/orckales/<package>/`, and `cargo orckales docs gaps` explains its lines and classes.

**Done when** every row of the table has a verdict for this change, and every evidence item that the kind of change owes is present or reported as missing.

## 3. Look for what the tools cannot see

Lint, reach counts, the gap check, and calibrations miss the weaknesses below. Look for each one across the whole oracle, not only the diff. This search is your main job.

- **Run but not checked.** A history executes the code, but the check never observes its effect. Reach passes anyway. Find a line that the oracle claims, and name the mutant on it that would survive. With `cargo-llvm-cov` installed, the gap check reports code that no history ran as `unreached`, and an effect that no check reads as `not-observed`. Without it, the gap check measures no coverage, and both are `not-observed`.
- **A model that copies production.** The model mirrors production's branches, classifications, or helpers, so both agree on the same wrong answer. Compare the model's structure with production, not only its results.
- **A grammar narrower than the law.** The law claims a value domain, action, or case that the grammar never generates. Examples:
  - a value or a character class that the strategy never produces
  - an exclusion stated in prose and missing from `limits`
  - a size bound that makes part of the claimed range unreachable
  - a constructed or a fixed history with a value that the strategy never generates, and no line for it in `limits`

  Check each claim in the law against a dimension of the strategy.

- **Easy declared states and probes.** A declared state or a state probe sits where it is always true, or uses a weaker condition than the state it names. Its count rises without showing that histories enter the interesting state. Check each definition against the state that the law needs. Check that a probe gets the value that production branches on.
- **A late or coarse checkpoint.** The check runs only at the end of a history, or observes only a summary, so a wrong intermediate observation disappears. A check that reads `trace.first(checkpoint)` sees only the first of many observations at that checkpoint. Ask whether a caller could see the wrong value before the checkpoint.
- **An observation that loses the distinction.** An observation is JSON data. A plain `f64` records `NaN` and the infinities as `null`, and only `orckales_core::float(value)` keeps them. A value recorded as its `Debug` text compares formatting, not the value. Where the law is about such a distinction, check that the driver records data that keeps it.
- **A calibration that is easy to reject.** The wrong answer is one that no implementation would give, such as a constant in place of every result. It shows that the check runs, not that it rejects a plausible defect. Ask which wrong implementation each calibration stands for.
- **A limit that hides in-scope work.** A stated limit excludes a legal case that the law promises. Check that each limit excludes exactly what its reason covers.
- **A dismissed survivor.** A surviving mutant is called equivalent, unobservable, or out of scope, or is called invalid and treated as closed. That is an exit, and a finding. The survivor shows a missing history, observation, or law, dead code, or a framework bug. Reporting a suspected invalid mutant as a framework bug, with its id and evidence, is correct and is not an exit.
- **An invariant guard without a witness.** A panic or an `Err` for a contradictory collaborator signal or an impossible state has no history that reaches it. Require a history step that simulates the contradictory signal. Expect production to fail at the boundary, before it releases established state or publishes success.

**Done when** you checked each of these ten weaknesses against every law, declared state, checkpoint, calibration, and limit of the oracle.

## 4. Choose challenges for the real uncertainty

Run a card only for an uncertainty that is real. A level with no finding is a valid result.

- **Challenge review**, `cargo orckales docs challenge-review`. It challenges enforcement, the law's statement, its suitability, or its concepts. Name the level that each challenge addresses.
- **Law discovery**, `cargo orckales docs law-discovery`. For a law with no clear authority, or two readings that predict different behavior.
- **Tension scan**, `cargo orckales docs tension-scan`. For demands that collide under a concrete condition.
- **Law restructuring**, `cargo orckales docs law-restructuring`. For whether merging, splitting, or replacing laws gives a better account.
- **Design grammar**, `cargo orckales docs design-grammar`. For a simplification or a growing model: what each part does, and what the change newly allows or rejects.
- **Mutant gap search**, `cargo orckales docs mutant-gap-search`. For whether a plausible wrong implementation can pass.

Ask these questions of every model and grammar:

- **What does each distinction contribute?** For each law, model field, and branch, is there a legal history that needs it? If not, it is a candidate for removal or for a simpler representation (ORC-008).
- **Is the complexity in the right place?** Laws stay simple, and history generators may be elaborate.
- **Did the domain shrink?** A changed filter, validity predicate, or grammar bound removes histories from the claim. That is a contract change, and it needs its own reason (ORC-004).
- **Does the oracle keep the contract's freedoms?** Where the contract allows several outcomes, the model must predict the allowed set. An oracle that accepts only the current implementation's choice is a finding.

When you can, use a fresh reviewer for an independent challenge. Give it the work, the sources, and the task, but not the author's preferred verdict. Label a self-review as one.

When you must judge whether the evidence shows that the oracle can fail, or whether a law about a boundary is a reusable one, read "Evidence" in `cargo orckales docs guide`.

**Done when** each real uncertainty has its card run, and each of the four questions has an answer for every model and grammar under review.

## 5. Report findings

For each finding, give:

1. The claim you challenge.
2. Its source or authority.
3. The smallest legal witness, or a concrete design consequence.
4. The evidence status: run, read from source, or a proposed experiment.
5. The repair, or the next experiment.

- **A confirmed bug.** Say why the existing oracle missed it, and name the smallest general improvement: a dimension of the strategy, an observation, or a law. A pinned example alone is not the repair.
- **Defects and proposals stay separate.** A defect breaks an accepted contract. A proposal changes the contract. A proposal must name the external standard or engineering reason behind it, and its cost. Existing behavior does not prove itself correct, and a preference does not prove a violation.
- **Only a law's verdict is a kill.** A crash, a framework error, a timeout, and a refused or failed run are not kills. None is evidence that a law rejected a mutant. A kill that only the random campaign found is a gap too.

Report the supported findings and the remaining uncertainty, and nothing more. A review with few findings is a valid result. Do not invent findings, retire laws, or rewrite expectations to look decisive.

**Done when** every finding has its five items, and defects and proposals are in separate lists.

If the review leads to oracle edits, run `cargo orckales skill design` before you edit. To act on the findings, run `cargo orckales skill evaluate-review`.
