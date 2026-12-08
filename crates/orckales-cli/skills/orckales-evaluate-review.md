---
name: orckales-evaluate-review
description: Evaluate a review of oracle work done with Orckales. Use when review findings arrive for a change to an oracle or to production code that an oracle owns.
---

# Evaluate a review

Use a review to close the class of bug it reveals, not only the reported case. A passing reproduction or a complete ledger is a diagnosis. Closure needs an oracle that rejects the original behavior and its neighbors.

Do the steps in order. Each step ends with a line that starts with "Done when". Go on only when that line is true.

Before you edit any oracle, run `cargo orckales skill design` and read it in full. Use the terms of `cargo orckales docs glossary` in the ledger and the report.

## 1. Write the ledger first

Before you test or edit anything, write an append-only ledger of the raw review in a scratch file for this task. The ledger is lossless: every item of the review is in it, and stays in it. Commit it only if the developer asks.

- Give every item a stable id in source order: each finding, footnote, capped item, non-blocking comment, and testing idea.
- Keep the original claim and the proposed fix. Keep overlapping items apart, and cross-reference them.
- Record the file and line, the severity, and the commit you check against.

For every item, keep three judgments apart:

1. **Is it true** on the reviewed or the current commit?
2. **What does this change do about it?** Fix now, already fixed, ask for a decision, or no action.
3. **What lasting value does it have?** A test idea, a law, a cleanup, or a later investigation.

Use only these dispositions:

- `fixed-now`
- `confirmed-open`
- `stale`, with the surviving idea recorded
- `refuted`, with evidence
- `accepted-design`, only for behavior that an adopted law or decision covers, cited
- `design-decision`, with the exact question
- `duplicate`, linked, with its unique details kept

There is no `skip`.

Deferral is rare. A confirmed, in-scope defect stays `confirmed-open` until it is fixed, unless the developer agrees to postpone it. A deferral records the open work, why it cannot be done now, the remaining risk, an owner, and the condition for resuming.

**Done when** every item of the raw review is in the ledger with its id, its original claim, its proposed fix, its file and line, its severity, and the commit you check against.

## 2. Sort the findings

For each confirmed behavioral finding, decide which kind it is.

- **Fix an enforcement gap without asking.** The adopted law is right, but the oracle does not enforce it or production breaks it. The cause is one of these: a missing dimension of the strategy, a missing history or timing, a missing observation, a state that no history enters, a production path that the driver does not call, a check that passes when it should fail, or a production defect against an adopted law.
- **Present a law change, and wait.** The finding questions what is promised: a new law, a narrower or revised law, a new checkpoint, an obligation on a collaborator, two laws in conflict, or a rule with no authority. Give the developer the candidate law and its rival, the evidence, what each choice changes for callers, and your recommendation.

A finding can contain both. Fix the enforcement part, and present the law question.

An enforcement gap reuses the adopted law, so "Settle the laws" in `cargo orckales skill design` does not stop for it. Name the law in the ledger and the evidence.

**Done when** every confirmed behavioral finding is sorted as an enforcement gap, a law change, or both, and each law change is with the developer.

## 3. Plan the oracle changes for the whole review

Before you work on single findings, look at all of them together. Findings that look separate often share one missing history dimension, schedule, driver path, or observation.

1. Group the findings by the state, boundary, history dimension, or observation they share.
2. For each finding, name the oracle change that would have generated it, and why the current oracle missed it.
3. Choose the smallest set of oracle changes that generates every finding. Prefer one dimension that reaches several findings and their neighbors over one pinned example per finding.
4. Make those changes first. Run the extended oracle on **unchanged** production with `cargo test -p <package> -- --exact <test>`. Record which findings it reproduces (RED), which it misses, and any new counterexamples. A miss is a gap in the plan, so revise the plan.
5. Then fix production, with the extended oracle as feedback on all findings at once.

**Done when** the extended oracle reproduced every confirmed enforcement gap on unchanged production, before any production fix.

## 4. Turn each bug into a family

A reviewer's bug shows one history. The oracle must cover the family it belongs to.

- **State the causal condition, in writing.** The relationship that makes the history fail, as one sentence over histories: "For every history where a completion outlives the operation that started it, ...". Then write one history, different from the reported one, that the sentence says also fails, and run it.
- **Add it to the grammar.** A dimension of the strategy or a constructed history that varies the incidental details, such as counts, order, values, and timing, and keeps the condition. A pinned example alone is not the fix. Keep the original history as a `.fixed(...)` history.
- **Search the neighbors.** Run the extended oracle and look for related failures that the reviewer did not report. Record each one as a separate ledger item.
- **Keep a nearby passing case.** A history close to the bug that must still pass, such as the same operations in a legal order. It stops the repair from rejecting valid behavior.

**Done when** each confirmed bug has its causal sentence, a second failing history that you ran, a grammar dimension or constructed history that keeps the condition, the original history as a `.fixed(...)` history, and a nearby passing case.

## 5. Use the right evidence

Accept or reject each behavioral claim by its evidence. Reading the code alone decides nothing.

| Claim | Evidence |
| --- | --- |
| Wrong product behavior | A failing oracle history or a focused probe on the same path. |
| A check that passes when it should fail | A mutant driver or a corrupted trace that the check accepts. |
| Missing generator coverage | Reach counts, or a sample that shows the case never occurs. |
| Timing or lifecycle | Events or a clock that the driver controls, not timing alone. |
| Work or performance | Deterministic work counts, not elapsed time. |
| Docs or maintainability | Direct source evidence and a focused check. |

Reach counts come from `cargo test -p <package> -- --exact <test> --nocapture`, one line for each unit.

If the current code passes, check whether the review targeted an older commit, missed a precondition, or found a bug that a later change turned into another one. Mark a claim `refuted` only when a probe reaches the same path and every stated precondition, and disproves it. Otherwise ask the reviewer for the smallest failing history.

For each confirmed bug, follow "To fix a defect" in `cargo orckales skill design`:

1. Show RED. The extended oracle fails on unchanged production with a `failure: law "<name>"` line under the adopted law.
2. Make the simplest production change that enforces the law across its histories.
3. Show GREEN. The same oracle and its neighbors pass.
4. Keep the defect's wrong answer as a calibration, and show that its law rejects it.
5. Run the gap check on the owned code, and close every gap, as "Close every gap" there says.

Mark the item `fixed-now` only when the repair and the oracle coverage are both complete. If only the reported history is fixed, keep the class open.

**Done when** every claim has the evidence of its row, and every confirmed bug has its RED, its GREEN, its calibration, and a gap check.

## 6. Account for the whole law

For each law the review touched, answer:

- Is it fully in the model and in reachable histories?
- Is it checked at every checkpoint the contract owes?
- Which calibration, or which mutant that the gap check killed under this law, shows that the check is sensitive?
- Which neighboring laws does the repair keep?

A missing link is open work. A neighboring green test does not supply it.

If the branch moves during the evaluation, mark earlier evidence stale and rerun the affected items on the new commit.

**Done when** each law that the review touched has its four answers, on the current commit.

## 7. Audit for losses

Before the final report:

1. Return to the raw review, not a summary.
2. Account for every item, including footnotes and items you dismissed.
3. Compare each item with the final diff.
4. Recheck every law and sibling failure against the final model, histories, driver, checkpoints, and calibrations.
5. Check the totals. The count of raw items equals the sum of `fixed-now`, `confirmed-open`, `stale`, `refuted`, `accepted-design`, `design-decision`, and `duplicate`, plus any agreed deferral.

**Done when** the two totals are equal.

## 8. Report

Lead with the law changes that need a decision. Then:

- **Laws.** For each law, what the oracle proves, the decisive experiment (RED, the neighbor, the calibration), why the suite missed it, and what remains open.
- **The ledger.** Every item, with its verdict, action, and lasting value.
- **The reviewer.** Accuracy, depth, signal-to-noise, and fix quality, with a recommendation on whether to use that reviewer again, and the evidence for it.
- **Changes.** What you changed and the exact verification. Keep RED, each calibration's result, the gap check's totals, and the repaired branch's GREEN separate.
- **Losses.** The totals by disposition, and every open evidence or coverage gap.

If the developer asks whether the pull request is ready, give a separate verdict:

- `ready`
- `not ready`, when a confirmed in-scope defect or an open decision blocks it
- `readiness unproven`, when a decisive witness is missing
- `not assessed`

A complete ledger and a green run do not make a pull request ready.

**Done when** the report has its five parts, with the law changes that need a decision first.
