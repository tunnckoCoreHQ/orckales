---
description: "Card: would a plausible wrong implementation still pass the oracle"
---

# Mutant gap search

This card is a reasoning aid for one uncertainty. Use it inside the task that the developer authorized. It adds no requirement, and it fixes no workflow. The checklist owns the requirements (`cargo orckales docs checklist`), the glossary owns the terms (`cargo orckales docs glossary`), and the table that chooses between the cards is at the end of `cargo orckales docs guide`.

Keep these apart: source statements, observed behavior, generated examples, hypotheses, and design judgments. An existing contract limits what you can call correct. A design proposal may challenge the contract, but only the authority for the task can change it, and a result of this card changes nothing in the contract. Record the question, the operation, the source pointers, the concrete witness, and the open part in the notes of the task. No finding is a useful result. A reasoning witness is not an executed test, and passing sampled histories is not proof.

**Use when.** A recent refactor, a suspicious green oracle, a survivor whose missing history is not obvious, or an open review question leaves doubt that the oracle would reject a plausible wrong behavior. One well-chosen mutant can answer a useful question. A campaign is optional.

**Inputs.**

- The changed code and the commits that shaped it.
- The claimed law and its authority.
- The prose of the oracle file, and the `limits` of its law record.
- The report of the gap check, and any open review questions.
- The public observation that could distinguish a mistake.

Keep the model, the driver, and the check of the oracle file out of the design brief.

## The two sources of a mutant

The gap check (`cargo orckales gaps`) runs the mutants that cargo-mutants makes, judges each one, and gives it a class. For the classes and the report, run `cargo orckales docs gaps`. A mutant of cargo-mutants is a small edit, such as a replaced function body or a changed operator. cargo-mutants does not delete a single call, and it does not change the order of two statements, so design those edits yourself.

An authored mutant is an edit that you design and write as a file. The gap check applies it with `--mutants <dir>`, judges it as it judges a mutant of cargo-mutants, and gives it a class. The work bound applies to it. Steps 1 and 2 are for authored mutants. Step 3 is for every survivor, from either source.

## Operation

1. **Design plausible mistakes before you read the oracle file.**
   - Start with edits of meaning that still build, near the changed boundaries: a lost operand, a wrong prior value, a premature clear, a duplicated event, a changed order, or a skipped callback.
   - Turn each open review question into a candidate.
   - If someone calls a piece of code dead, try its removal.
   - Spread the candidates across the affected files and boundaries. Easy places for an edit must not get most of them.
   - Design candidates at boundaries that a designer may miss, such as wrappers, lazy initialization, and caches.
   - If you read the model or the check before you draft, label the design as self-generated.
2. **Write each edit as an authored mutant.**
   - Write one JSON file for each edit, all in one directory: an `id`, the `source` file, the exact text to `find` and the text to `replace` it with, the `intent`, and the `author`. The gap check reference, `cargo orckales docs gaps`, has the format. Record the commit that the edits apply to.
   - Change one decision in each mutant. The kill of a compound mutant does not say which part the check rejected.
   - Run `cargo orckales gaps --mutants <dir>`. The check applies each mutant to the source file, runs the test of each owner, restores the file, and gives the mutant a class. Do not build, test, or edit the package while it runs.
   - Record the class of each mutant, never only "killed". For `random-only-kill`, keep the counterexample as a fixed history, and run again.
   - Correct a `does-not-apply` mutant as its message says: the check did not run it. A mutant with a `note unowned` line is in code that no property owns, so nothing judged it.
   - Run one mutant again with `--only authored:<id>`. Such a run is partial, so finish with a run without `--only`.
   - After the `done` line, show with `git status` that no edit stays in production.
3. **Interrogate every survivor.** A survivor is a gap. Its class makes the first cut:

   | Class | What the gap check saw | What it can show |
   | --- | --- | --- |
   | `not-observed` | No observation changed, and no unit did more work. | A missing history, a missing observation, or dead code. |
   | `unreached` | No observation changed, no unit did more work, and no history of the owners reached the line of the mutant. | A missing history, or dead code. |
   | `not-judged` | An observation changed, and every check accepted it. | A missing or loose law, an allowed alternative, or a law question. |
   | `extra-work` | No observation changed, and a unit did more work. | A missing work bound. |

   Then find which one of these the survivor shows:
   - **A missing history.** No legal history reaches the mutated decision, or none reaches it under the condition where it matters. Name the history. Add the dimension to the history grammar, or add a constructed history.
   - **A missing observation.** The mutant changes something that the driver does not record. Record it at the checkpoint where the contract owes it.
   - **A missing or loose law.** The change is observed, but no law rejects it. State the law and find its authority, with `cargo orckales docs law-discovery`.
   - **A missing work bound.** The mutant gives the same observations for more work. Count the work in production, and declare `work: Some(<ratio>)` on the property.
   - **Dead code.** No legal history can observe the decision. Remove the code.
   - **An allowed alternative.** The observations differ, and the adopted law already allows both, as an allowed set with its clause. The mutant is a valid implementation, so leave the law and production as they are. Report it with the mutant id, the clause, and the history, apart from the kills. The gap check recognizes no allowed set, so the gap stays open in its report. Only the framework can close it.
   - **A law question.** The observations differ, and the contract only seems to allow both. That is not an accepted survivor. Give the developer the two observations and the history that shows them, and ask whether the law should decide the choice.
   - **A framework bug.** None of the others fits, such as a mutant that no oracle could detect. cargo-mutants makes such mutants, for example `<` to `<=` where both branches give the same value. First look for a history on which the two forms differ. If the contract shows that none exists, stop work on that gap, and report the mutant id and the evidence. Calling a mutant invalid does not close the gap. A form of the code without the redundant decision would remove the mutant, but that is a production change, and the developer decides it.

   There is no "equivalent" class, and no class in which the agent accepts a survivor. Probe the nearest unusual legal history before you call a path unreachable.

   To confirm a missing history or a missing observation, run one probe on unchanged production and on the mutant. For how to write a probe, run `cargo orckales docs problems`. Expect the two outputs to differ at the point that you named. If the contract predicts the output of the mutant, unchanged production is wrong. Investigate a defect of the product. Then restore the code, and check that `git status` shows no change in production.

4. **Repair the oracle, when authorized.**
   - Extend the oracle with the missing history, observation, law, or work bound.
   - Show that the extension rejects the motivating mutant and a nearby plausible wrong design, and still accepts every allowed alternative.
   - For a defect in unchanged production, show RED before the repair of production.
   - Then run the gap check again, with `--mutants` for an authored mutant, and show the kill.

**Return.** For each chosen mutant:

- Its id in the report of the gap check. For an authored mutant, also its file and the commit that it applies to.
- The observed outcome, in the categories of ORC-006 (`cargo orckales docs checklist`).
- The item of step 3 that it showed, with the distinguishing history.

Keep raw logs with the task unless the task asks to publish them.

**Control.** Public observations decide claims about the product. Check that each probe reaches the path and the premise that it names. A green suite does not prove that no gap exists. The gap check measures the coverage of lines, and only when `cargo-llvm-cov` is installed. The class `unreached` says that no history reached the line of the mutant. The class `not-observed` does not say whether a history reached the mutated decision: a history can reach the line and not the decision, and without coverage the class says nothing about reach. To find out, put a `panic!` at the decision as an authored mutant. If a unit fails or a trace changes, a history reaches the decision. If the class is `not-observed` or `unreached`, no history of that run reaches it.

**Distortion.**

- Mutants that are chosen to satisfy the existing oracle.
- A build failure that is counted as a kill.
- A difference in private state that is treated as a defect of the product.
- An oracle extension that still accepts the motivating mutant.
- A negative witness that accepts any failure.
- A decision that is checked in one build profile while another profile can observe it. A test build panics on integer overflow and runs `debug_assert!`, and a release build does neither by default.

**Stop when.** Each selected mutant has an executed distinction, a removed piece of dead code, a law question with the developer, or a reported framework bug. A count of kills does not show broad coverage.
