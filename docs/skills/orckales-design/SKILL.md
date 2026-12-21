---
name: orckales-design
description: Write or change an oracle with Orckales. Use before you create or change an oracle, or change production code that an oracle owns.
---

# Design an oracle

An oracle states a law, generates the histories where the law matters, and checks production against an independent model. State each law so that someone could predict an observation without reading production. The code comes after that.

Do the steps in order. Each step ends with a line that starts with "Done when". Go on only when that line is true. Reviewers check the order as well as the result, and a shortcut costs a finding, a new witness, and another round. The review skill, `cargo orckales skill review`, lists the shortcuts under "Check the order of the work".

Before step 1, run these two commands and read each output in full:

- The glossary, `cargo orckales docs glossary`, defines the terms that the laws and the evidence use.
- The API reference, `cargo orckales docs api`, has every type and method of the library, and a whole oracle file.

An id such as ORC-004 names a requirement in `cargo orckales docs checklist`. Read the requirement when a step cites its id.

## 1. Settle the laws

Only an adopted law gets code. Find the case of each law that the work touches:

| Case | What you do |
| --- | --- |
| **Strengthen an adopted law.** You add a missing history, observation, driver path, or check. Wider histories inside the law's stated domain count as strengthening. | Reuse the law as it is, and go on. Name the law in the evidence. |
| **Change a law.** Its promise, stated domain, checkpoint, `limits`, assumptions, or the freedoms it allows change. A law that you found to be wrong is this case. | Show the developer the old law and the new law, with the probe or result that shows why. Stop for their review. |
| **A new law, or missing or contradictory authority.** | Stop for the developer's approval of that potential law. An analogy to another documented rule is not authority. |
| **No approved law yet.** | Probe the behavior and propose the laws, as `cargo orckales skill explore` does. Stop for approval. |
| **The developer answered an open question.** | The answer is the review. Go on. |
| **The task already approved the laws.** | Go on. An approved potential law is an adopted law. |

An open design question may stay open. It is a limit until the developer settles it.

**Production output is evidence, never authority.** A rule that exists only because production does it is model hacking. When the law and the code disagree, the adopted law decides.

When the promise is unclear, or two readings predict different behavior, run `cargo orckales docs law-discovery`.

**Check the design grammar triggers** when you propose the laws, again when the developer adds or splits a law, and again after each gap check. Run `cargo orckales docs design-grammar` when any trigger is true, whether or not the law looks hard:

- One boundary has more than five laws. Adopted, observed, and open laws all count. An open question that the oracle file states only as a limit is not a law.
- A law has no new case that it predicts.
- The model has more than one branch per law.
- The work changes or simplifies an existing model.
- The gap check leaves three or more gaps in one function.

When a trigger fires before the oracle is written, show the developer the design that the card produced, and get their approval with the laws.

**Done when** every law that the work touches is adopted, and the evidence names the trigger that fired, or says that none did.

## 2. Write the law block

The law block is the opening `//!` comment of the oracle file. The file holds the law block and the code. Exploration and review stay in the conversation.

- **A new oracle, or a changed law.** Run `cargo orckales docs law-block`, and write the block as it says, before the code. Rewrite the block in the same change as the law. When a decision changes a law during the work, rewrite the block at once.
- **Any other work.** Leave the block as it is.

Keep the law block, the `Law` record, and the model in step. A change to one updates the others in the same change.

A new oracle needs a worksheet for each law. If no explore session made one, run `cargo orckales docs law-worksheet` and fill one in now. Each boundary condition from the probes and the worksheet becomes a constructed history in step 6.

Then lay out the code under the block:

- A property has one law record: `statement`, `authority`, and `limits`. Laws that share one authority can share a property, and then `statement` states each of them. Give a law its own property when its authority, its limits, or its owned code differ.
- The check gives each comparison a law name. A failure, a calibration, and the gap report all use that name, so give each law its own name in the check.
- Put prose beside the model, the histories, the driver, and the check that says why each one predicts or tests the promised result.

**Done when** every line under "Check the law block" in `cargo orckales docs law-block` is true, and the law block, the `Law` record, and the approved laws say the same thing.

## 3. Freeze what the oracle must preserve

Write these down. They stay fixed while you build the oracle.

- The laws and their checkpoints, as the developer approved them.
- The owned production code: the files or functions that the oracle answers for.
- The freedoms that the contract leaves open, such as the order of independent events, scheduling, or representation. The oracle must accept every allowed choice.

A weakening of a check, a history, or a law is its own decision, with its own reason. Keep it apart from the step that clears a failure.

**Name the parts, then reconstruct.** Before you trust a model:

- List its actions, its state, and its observations. Give each one its job: the law sentence it serves, or the legality it decides.
- Write each model rule as one sentence of the law. Mark any rule that you added and did not find in the authority.
- Rebuild the known examples from the docs, the issues, and the existing tests with the histories and the model. A known example that the model cannot reproduce shows a missing part or a wrong rule.
- When two rules conflict, record the conflict as an open question for the developer. The developer picks the winner.

**Done when** the three lists are written, and every known example is rebuilt or recorded as an open question.

## 4. Choose the model

Build the strongest model that the approved laws need. It predicts every observation that the laws make a claim about. The choice of model is yours. The developer never chooses between a complete model and partial checks.

Pick by the shape of the law. Take the styles in this order, and use the first one that can state the law:

1. **The observation is a function of the inputs or the whole history.** Write a pure function from the history to the expected observation. This is the default.
2. **A data structure with a simple abstract view.** Write a naive reference structure, such as a `Vec`, a `BTreeMap`, or a sorted copy, and compare production's observable state with it at each checkpoint.
3. **A lifecycle or protocol with named phases.** Write a transition table whose rows are `from`, `event`, `guard`, `to`, and `effect`.
4. **A stateful API without natural phases.** Write a pure step function from a state and an action to the next state and the expected observation, defined for every legal action.
5. **The exact output is hard to compute.** State relations between runs, such as a round trip, incremental equals recompute, or order independence. Each relation needs a calibration that shows it can fail.
6. **The contract allows several outcomes.** Predict the **allowed set**, and cite the contract clause for each choice. Leave open every outcome that the contract leaves open.

Before you write the model, run `cargo orckales docs model-styles` and read the example of your style. Mixing styles is fine. When two styles fit the law, draft both briefly, keep the one that states the law most directly, and name the other in the law block, so a reader can choose it later.

**Structure rules:**

- One dispatch per role. The model and the driver may each branch on the action kind once.
- The model is pure. The method `model(&self, history, trace)` returns the expected result from the history. It may read the inputs that the driver recorded in the trace, never what production showed. It keeps no hidden state, and it accepts any prefix of a trace, because a driver that panics cuts its trace short.
- Every model rule cites its authority.
- Use the project's terms for domain concepts. For anything that the model combines, splits, or invents, apply the glossary's model alignment rule.

**Banned patterns.** Each is a finding:

| Pattern | Enforced by |
| --- | --- |
| B1: expected values captured from production, such as a snapshot or a value copied from a run | review |
| B2: a raw campaign in an oracle file: `proptest! { }`, `prop_state_machine! { }`, or a hand-made `TestRunner` | lint `orckales_raw_proptest` |
| B3: a `prop_filter` that decides legality. Legality belongs in how the strategy builds a history. | review |
| B4: a model that calls production code | review |
| B6: a check whose only assertions are "does not panic", "is `Some`", or "returns" | review |
| B7: the same expression on both sides of a comparison | review |
| B8: a model that branches on a case name or a literal id from the grammar | review |
| A plain test or a fixed expected answer in an oracle file | lint `orckales_unit_test` |
| `#[ignore]` or `#[should_panic]` in an oracle file | lint `orckales_disabled` |
| A clock, randomness, a sleep, or the environment in `model`, `check`, or `reached` | lint `orckales_impure_model` |

B6 is about a check that stands in for a richer law. When the adopted law is itself "returns without a panic on valid input", its check may assert only that, and it needs its own calibration.

When production and the model could share a mistake, or the model holds state that no law sentence needs, read "The model" in `cargo orckales docs guide`.

**Done when** the model predicts every observation that the laws make a claim about, every rule cites its authority, and no banned pattern is present.

## 5. Account for every distinction

Show what each law, model field, and model branch contributes.

- **A law.** Give a legal history that the other laws allow and this law rejects.
- **A model state or field.** Give a legal continuation of one or more actions after which two states that differ only in it must give different observations, or allow different actions. A FIFO queue holding `[1, 2]` and one holding `[1, 3]` agree after one dequeue and differ after two.
- **A branch or exception.** Give the history that needs it. If none exists, remove it.

If you cannot find a witness, look for a simpler representation before you add more machinery. For example, three disjoint sets of ids that move between each other may be one map from id to status. Count complexity that you move into helpers, adapters, or mappings. Moving it does not remove it. The command `cargo orckales docs design-grammar` shows how to compare a simplification with the model it replaces.

**Laws stay simple. History generators may be elaborate.** Reaching a hard state can need a sophisticated generator. Put that work in the histories, not in the model.

**Done when** every law, field, and branch has its witness, or is removed.

## 6. Build histories that reach the law

The signatures are under "`Histories`" and "Call sequences" in `cargo orckales docs api`. These are the rules:

- **Grammar.** The strategy that `Histories::generated(strategy)` takes produces only legal histories. Build legality into it with `prop_map`, `prop_flat_map`, and `prop_oneof!`. A filter after generation decides nothing about legality.
- **Call sequences.** For a stateful API, write the calls as a `ReferenceStateMachine`, and generate them with `sequences::<M>(size)`. Its `transitions` offers only the calls that are legal in a state. Give it `preconditions` whenever a call is legal only in some states, because shrinking removes earlier calls, and only `preconditions` keeps the shorter sequence legal. The model reads `history.transitions()`. The driver iterates `history.steps()`, which tells shrinking which calls ran. Sequences are sequential, so the grammar generates no concurrency. A worked machine is under "Build legal histories" in `cargo orckales docs guide`.
- **A changed filter or validity predicate is a contract change.** A narrower grammar removes histories from the claim. Say which previously legal histories it removes, and why.
- **Reach.** Declare each state that a law needs with `.state(name)`, and give each one a constructed history that enters it. A declared state that no constructed history names fails the property in its `registration` unit, before any history runs. Put a state that you only count in `.measured(name)`. A literal example or a `.fixed(...)` history is a regression, not reach.
- **Constructed histories.** The method `.constructed(name, &[states], |base| ...)` builds a history from a generated base, and it must enter every named state on every base. It runs over 5 bases by default, and `.bases(n)` changes that. Derive the history from the base, for example the base's calls and then the calls that enter the state. Use a constant only for a fixed boundary shape. Keep the history inside the law's domain. Nothing checks that the strategy could generate it, so where it uses a value that the strategy never generates, say so in `limits`.
- **Who reports a state.** A history enters a state in one of three ways. The method `reached` returns it from the history, the trace, or the model's result. The driver reports it with `observe.reach(state)`, which the default `reached` reads. Or production reports it with a probe. A state that is neither declared nor measured fails the history.
- **Probes.** Where production decides to enter a state, bind the state to that decision with `orckales_core::probe(state, entered)`. Give the probe the same value that production branches on, so no code exists for the probe alone. A probe needs `orckales-core` in the production dependencies, so ask the developer first. The dependency line is under "Install the release" in `cargo orckales skill setup`.

  ```rust
  let full = self.numbers.len() == self.capacity;
  orckales_core::probe("eviction", full);
  if full {
      self.numbers.pop_front();
  }
  ```

- **Cover the law's whole domain.** A mutant can only show what the histories vary. If the grammar covers part of the domain that the law states, widen it. If you cannot, say so in `limits`.
- **Check each string class against the domain.** A regex strategy such as `"[a-z0-9-]{0,12}"` generates only the characters of its classes. Control characters, line breaks, non-ASCII letters, and multi-byte characters are boundary conditions. The law must decide them, or `limits` must state them.
- **Grammar controls.** For a claim about generated coverage, account for the four controls of ORC-004:
  - reconstruction: every known valid example can be generated
  - ablation: what each axis or rule contributes
  - range: the bounded domains and marginal cases
  - exclusion: a nearby invalid history that the grammar rejects

**Choose the run budget.** Random runs explore around the critical states. They do not reach them.

- **Cover every critical state by construction.** Each state that a law needs is a declared state with a constructed history, and a probe where production decides to enter it. More `runs` never stand in for a constructed history. With `Histories::enumerated(vec![...])`, every history runs, so a declared state needs no constructed history, and the property fails when no history entered it.
- **Need a state at least N times?** Give it N constructed histories.
- **Give at least one fixed seed** with `.fixed_seeds(&[1, 2])`. A generated property without one fails in its `registration` unit. The random campaign always runs beside the fixed seeds. A kill that only the random campaign finds is a gap until you keep its history as a fixed or constructed history.
- **Start `runs` at its default of 100** for a fast driver, and set `.runs(25)` to `.runs(50)` for a slow one.
- **Keep it fast.** The gap check builds the package and runs the tests of the owning properties once for each mutant, so oracle time multiplies. Aim for each oracle file to finish in a few seconds in a normal run. Lower `runs` before you remove a dimension.
- **Read the reach counts.** The command `cargo test -p <package> -- --exact <test> --nocapture` prints one line per unit, with how many histories entered each state. If a measured state is rare, add a constructed history or change the strategy's weights. More runs alone are not the answer.
- **Run a longer random campaign with `ORCKALES_RUNS_MULTIPLIER=<n> cargo test`**, locally or on a schedule, and keep `runs` in the file as it is. The variable multiplies the run budget of the random campaign only, so each fixed-seed campaign runs the same histories as before.
- **Fewer `runs` or `bases`, a removed fixed seed, or a removed constructed history is a weakening.** Give its reason in the change.

When a state is hard to reach, or a law depends on timing or on an event that production controls, read "Histories" in `cargo orckales docs guide`.

**Done when** every declared state has a constructed history that enters it, the property has a fixed seed, and each part of the law's domain is generated or stated in `limits`.

## 7. Write the driver and the check

The signatures are under "Observations", "Verdicts", and "Calibrations" in `cargo orckales docs api`. These are the rules:

- **The driver** calls the real production entry point and records public observations with `observe.observe(checkpoint, value)`.
  - It observes the contract's return values, `Err` results included.
  - It records a panic that the contract owes or forbids as an observation, with `caught`. A panic that escapes the driver cuts the trace short. The check then judges the cut trace, and when no law rejects it, the failure is a driver crash, which is no law's verdict. Under the gap check, a mutant that only crashes is a gap.
  - It records data. A value must serialize to JSON data, or the driver panics. Use primitives, strings, tuples, `Option`, `Vec`, and `orckales_core::serde_json::json!`. A plain `f64` records `NaN` and the infinities as `null`, so record a float that can be one of them with `orckales_core::float(value)`, in the driver and in the check. A float is compared by its bit pattern, so `0.0` differs from `-0.0`, and the integer `1` differs from the float `1.0`.
  - It finishes the work it starts before it returns. Work counts and probes count only on the thread that runs the driver, so drive production on that thread.
  - It bounds its own work by a count, never by the clock, and records a passed bound as an observation, so that a law rejects a run that does not end.
  - It never sleeps and never reads the clock. Give production a clock or an event source that the driver controls. Every property runs a determinism check, which fails unless the same history gives the same trace and the same work twice.
  - It releases what it created.
- **The check** compares observations with the model at each checkpoint. It is the only place that reports a violation.
  - For exact values, use `differs(checkpoint, law, actual, expected)`, and chain comparisons with `.and(|| ...)`. The first violation is the verdict.
  - Compare so that a missing observation differs: `trace.first(checkpoint)` against `Some(expected)`, or `trace.at(checkpoint)` against the whole expected list. Then a cut trace breaks the law.
  - For an allowed set, accept any member, and report the rest with `violation(checkpoint, law, difference)`. Style 6 in `cargo orckales docs model-styles` has such a check.

  A driver and a check for two laws, "no panic" and "slug text":

  ```rust
  fn driver(&self, input: &String, observe: &mut Observer) {
      match caught(|| slugify(input)) {
          Ok(slug) => observe.observe("slug", slug),
          Err(panic) => observe.observe("panic", panic),
      }
  }

  fn check(&self, _input: &String, trace: &Trace, expected: &String) -> Verdict {
      differs("panic", "no panic", trace.first("panic"), None::<&str>)
          .and(|| differs("slug", "slug text", trace.first("slug"), Some(expected)))
  }
  ```

- **Calibrations.** A calibration is a wrong answer and the law that must reject it. Give each law name of the check at least one.
  - Use `.calibrate_trace(...)` to corrupt a copy of the clean trace, and `.calibrate_driver(...)` to record what a wrong implementation would show.
  - Choose a wrong answer that a plausible wrong implementation would give.
  - Each calibration is bound to one existing history. That history must pass clean, and the check must then reject the wrong answer under exactly the named law. When the check chains laws, corrupt only what the named law reads, or an earlier law rejects first.
  - Add `.with_difference(text)` so the check must reject the wrong answer for the reason you name.
- **Ownership.** Put the owned code on the property's `owns` list. Own only what the laws cover. The forms of an entry, and the functions that an entry owns, are under "Ownership" in `cargo orckales docs gaps`.
  - When a whole-file entry pulls in another contract, such as a second API in the same file, write that contract's own oracle, or report its gaps as outside this oracle's scope.
  - Owned code that serves another module's contract belongs to that module's oracle.
  - Owned code with no behavior that anyone observes is possible dead code. Investigate it as step 9 says.
  - Several properties may own the same function. A mutant is killed when a law of any of its owners rejects it.

**Lint as you go.** After you edit an oracle file, run `cargo orckales lint -p <package>`. Run the repository's own checks on each oracle file and each changed production file, and again before you finish. Fix every report. An oracle lint is forbidden, so an `#[allow]` cannot silence it. In a first session the lint tools are not installed yet. Run the repository's own checks, and go on.

When an observation could hide a violation, or a comparison could pass for the wrong reason, read "The driver and the check" in `cargo orckales docs guide`.

**Done when** the driver records every observation that the laws make a claim about, the check compares each one under its law name, each law name has a calibration, and the lint and the repository's checks report nothing.

## 8. Show the evidence that fits the change

Find the kind of work, and produce its evidence:

| Work | Evidence |
| --- | --- |
| **Fix a defect** | The extended oracle fails on unchanged production under the adopted law (RED). The repaired production passes (GREEN). Neighboring laws still pass. A calibration keeps the defect's wrong answer, and its law rejects it. |
| **Refactor without changing behavior** | The oracle files are unchanged, or only strengthened, and pass on old and new production. The gap check runs on both with the same seed. No function has a gap after the change that had none before, and each gap in a changed function is closed or its directive acted on. No RED is expected. |
| **Add or strengthen an oracle over correct production** | Production passes. Each calibration's law rejects its wrong answer, and the gap check's kills name the intended law. No RED is expected. |

A refactor that needs a changed law, check, or history is not a pure refactor. Treat the law change first (step 1). Compare two gap runs by function and change, not by mutant id. An id holds the mutant's line, so it changes when code moves.

**To fix a defect,** work oracle first. RED and GREEN count only from a target directory that no other checkout writes to. When Git worktrees share one, for example through `CARGO_TARGET_DIR`, cargo can run the test binary of the other worktree. If they share one here, first set `CARGO_TARGET_DIR` to a directory of this worktree.

1. Run the extended oracle on **unchanged** production: `cargo test -p <package> -- --exact <test>`. It must fail on the defect with a `failure: law "<name>"` line under the adopted law. This is RED. Keep the output with its `replay:` line. Any other `failure:` line is not RED. A calibration failure, a reach failure, a model crash, or a framework error is the oracle's own setup, so fix the oracle first. The exception is a calibration that fails with `the history fails before the wrong answer is planted, with law "<name>"` under the adopted law: its history is one that the defect breaks, and it passes after the fix. A driver crash means the driver or production panicked where no law judged it. If production panicked on a legal history, record the panic with `caught`, and let the law that forbids it give the verdict.
2. Change production, and rerun the oracle after each attempt. It also shows when an attempt breaks a neighboring law.
3. Run the oracle again. It passes. This is GREEN.
4. Keep the defect as a calibration: the wrong answer that the defect produced, bound to the history that reached it. Every later run then shows that the law rejects it.

Production stays unchanged until RED. A later run does not make up for a skipped RED.

**Clean up production once GREEN.** The oracle now protects the law, so use it to simplify:

- Refactor the code around the change. A new branch beside an old one that does almost the same thing is the shortcut "Inserted, not refactored".
- Remove states, flags, branches, and recovery paths that no law needs. A surviving mutant shows only that the current histories did not expose the code. Before you remove it, use `cargo orckales docs mutant-gap-search` to rule out a missing history, observation, or law, and give the contract's reason that no legal history can observe it. A green rerun of the same oracle is not that reason.
- Prefer a change that shrinks the code, or leaves its size the same. If the repository sets a size rule, such as a net-negative diff, follow it.
- For a larger cleanup, draft two or three designs that pass the same oracle, such as a table for branches, one state field for three, or a recompute for a cache. Give each one's trade-off, and let the developer choose when the choice is theirs.
- Rerun the oracle and the gap check after each cleanup.

When you must show that the oracle itself can fail, read "Evidence" in `cargo orckales docs guide`.

**Done when** every item in the table row of your kind of work is in hand, with its output.

## 9. Close every gap

Run `cargo orckales docs gaps` once and read it. Run the gap check on the owned code as its part "In the background" says, then work from the report. The run prints one `legend` line for each class of gap that is present, and `summary.md` gives each gap its own instruction. The table under "Classes" in that document says what each class is and what to do. On exit code 2, do what the `fix` line says. On exit code 3, report the error with `error.log`, and leave the oracle as it is. Do what each gap's instruction says, within these rules:

- **There are no exits.** A surviving mutant shows a missing history, observation, law, or work bound, or it shows dead code. No mutant is "equivalent", no effect is "unobservable", and no gap is accepted. A `#[mutants::skip]` on owned code and an `owns` list narrowed to drop code with a gap are exits too.
- **A stated limit does not close a gap.** If a survivor differs from the original only on inputs that the law's limits leave out, the gap is open. Report it with that reason, and recommend widening the grammar and the law to say what the code promises there. If that behavior is truly not part of the contract, the code that the mutant changes is a production question for the owner. Either way, the developer decides.
- **An allowed alternative is not a kill.** A `not-judged` mutant that only moved production to another member of an allowed set stays as it is. Report it with its id, the clause, and the history, apart from the kills. Leave the law and production unchanged. The developer decides whether it blocks the work.
- **A fast path needs counted work.** For `extra-work`, keep the shortcut and declare the bound that the directive names, `work: Some(ratio)`. A lost fast path shows as `not-observed` until production counts the work that the shortcut saves, with `orckales_core::work::tick()` on the slow path. That call needs `orckales-core` in the production dependencies, so ask the developer first.
- **`random-only-kill`.** Prefer a constructed history or a grammar dimension that reaches the case. Otherwise keep the counterexample as a `.fixed(...)` history.
- **Dead code.** Code whose removal no legal history can observe is dead. The gap check alone cannot show this, because its histories are a sample. First rule out a missing history, observation, or law. Then remove the code in the same change, give the contract's reason in the evidence, because it is a production change, and rerun the oracle and the gap check.
- **A redundant condition is dead code too.** If no input can make the change behave differently because another condition already decides the result, simplify the production code, rerun, and name the lines you removed. For example, `!items.is_empty() && items.len() > 1` becomes `items.len() > 1`.
- **A law that kills nothing** owns no mutated code, or its witness never varies in the histories. Check its witness and its constructed history. If the law still kills nothing, it may restate another law, so compare the two. If every change that breaks it also breaks the other law, merge them, as a law change. The report's "First law to reject, by law" table credits a kill only to the first law that rejects, so a law with no count is not shown to be useless. Before you restate or delete it, show with a calibration that it rejects a wrong answer that no other law rejects.
- **A gap that existed before your change still counts** when it is in a function you changed. Report it with its law question.
- **Validity follows the types.** A mutant is judged over the domain that the Rust types admit, so `u32` includes `0` and `u32::MAX`, and `f64` includes `NaN`. A narrower domain stated only in the law's prose does not make a mutant invalid. Cover the type's whole domain, or narrow the type, for example with `NonZeroUsize`.
- **A gap that can be neither killed nor removed is a framework bug.** So is a mutant that no oracle could possibly detect. Stop work on that gap, report its id and evidence to the developer, and keep working on the other gaps. You do not decide that a mutant is invalid, and the label does not close its gap.
- **Report a survivor by what you tried.** For a survivor you cannot kill, give the histories you tried and what they showed, and follow its directive. The words "equivalent" and "needs a maintainer's decision" stay out of your report.
- **Few mutants are weak evidence.** cargo-mutants chooses its mutants. If it generates few mutants for an owned function, or none on a law's decisions, write the wrong implementations that the laws must reject yourself: as authored mutants for the gap check, with `--mutants <dir>` and "Write each edit as an authored mutant" in `cargo orckales docs mutant-gap-search`, or as calibrations with a mutant driver. Say in the evidence that cargo-mutants judged little there.
- **Three or more gaps in one function** fire the design grammar trigger (step 1). Stop, read the card, and write its parts list for that function before you add a history. Adding histories first is the shortcut "Skipped design grammar".

For a survivor whose missing history is not obvious, run `cargo orckales docs mutant-gap-search`.

**Done when** a full run, with none of `--only`, `--source`, and `--property`, ends with `done completed, 0 gaps`, or each gap that is left is reported as an allowed alternative, as open under a stated limit, or as a framework bug.

## 10. Report the evidence

The evidence counts only as a set. One item alone proves little. Give the items that fit the kind of change (step 8).

- **Law.** The law and its authority, and whether it was reused, changed, or new.
- **Reach.** Each declared state and how many histories entered it.
- **Before and after.** For a defect fix, RED on unchanged production and GREEN after the change. For a refactor, the same oracle passing on old and new production, and the two gap runs with the same seed. For a new oracle over correct code, production passing.
- **Wrong answers.** The calibrations and the law that rejects each one, with the calibration that keeps the original defect. The gap check's count of mutants that each law rejected first.
- **Gaps.** The gap check's totals, and any gap reported as a framework bug.
- **Limits.** The states, paths, and observations that the evidence does not cover.

Put the evidence block in the pull request description. When a change claims that an oracle is new, repaired, or fully audited, ORC-012 applies. Also keep the evidence in a versioned record tied to the reviewed commit.

**Done when** each item that fits the change is in the pull request description.

When review findings arrive, run `cargo orckales skill evaluate-review`.

## Cards

A card is a reasoning aid for one uncertainty. Run one when its uncertainty is real. There is no required sequence.

| Uncertainty | Card |
| --- | --- |
| The promise is unclear, or two readings predict different behavior | `cargo orckales docs law-discovery` |
| Production and the model may share a mistake | `cargo orckales docs challenge-review` |
| Two obligations collide under some condition | `cargo orckales docs tension-scan` |
| Laws overlap, or their concepts seem wrong | `cargo orckales docs law-restructuring` |
| The model keeps growing, a simplification is proposed, or the law has many interacting rules | `cargo orckales docs design-grammar` |
| The oracle is green but may accept a wrong implementation | `cargo orckales docs mutant-gap-search` |
