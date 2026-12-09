---
name: orckales-design
description: Design, write, or change an oracle with Orckales. Start from approved potential laws, write the oracle file with its law block and code, choose a model, and build histories that reach the states the law needs. Show the evidence the change needs, and close every gap. Use for a new oracle, an oracle repair, or a production change in owned code. Also use for any change to a model, history grammar, driver, or check.
---

# Design an oracle

An oracle states a law, generates the histories where the law matters, and checks production against an independent model. Make the law clear enough that someone could predict an observation without reading production. The code comes after that.

Read this skill in full. Then run `cargo orckales docs glossary` and read the glossary in full, because it defines the terms that the laws and the evidence use. The checklist is the complete list of requirements, and `cargo orckales docs checklist` prints it. This skill cites a requirement by its id, such as ORC-004. Every type and method of the library is in `cargo orckales docs api`.

**Work in this order.** Reviewers check the order as well as the result. A shortcut moves the work into review, where each finding costs a fix, a new witness, and another round. The common shortcuts are changing production first, editing the model to match production, narrowing histories until a failure goes away, and pinning one example. Step 2 of `cargo orckales skill review` lists them all.

## 1. Start from approved potential laws, then write the oracle file

**A new oracle starts from potential laws that the developer approved**, usually in an explore session. They are the laws that the authority decides. Open design questions may still be open. They are limits until the developer settles them. If no laws are approved yet, probe the behavior and propose them first, as `cargo orckales skill explore` does, and stop for approval. Exploration and review stay in the conversation, never in the oracle file. The file is written with its law block and its code together.

**Decide whether the developer must approve.**

- **Strengthening an adopted law** reuses the law as it is: a missing history, observation, driver path, or check. Do not propose new laws, and do not stop. Name the law in the evidence. Widening the histories inside the law's stated domain is strengthening. Changing the stated domain, a checkpoint, or `limits` is a law change.
- **Changing a law** needs a law delta: a change to its promise, domain, checkpoint, assumptions, or the freedoms it allows. Show the developer the old and the new law, with the probe or result that shows why. Stop for their review, then rewrite the law block in the same change.
- **A new law, or missing or contradictory authority,** needs the developer's approval of that potential law. An analogy to another documented rule is not authority.
- **The developer's answer to an open question is its review.** Rewrite the law block in the same step, and continue. A change the developer did not ask for, such as a law you found to be wrong, needs the delta and a stop.
- **The task already approved these laws?** Do not ask again. An approved potential law is an adopted law.

**Production output is evidence, never authority.** A rule that exists only because production does it is model hacking. When the law and the code disagree, the adopted law decides.

When the promise is unclear, or two readings predict different behavior, use the law discovery card: `cargo orckales docs law-discovery`.

**Use the design grammar card (`cargo orckales docs design-grammar`) when any of these is true.** Do not judge whether the law is hard. Check the list when you propose the laws, again when the developer adds or splits a law, and again after each gap check:

- there are more than five laws for one boundary. Adopted, observed, and open laws all count. An open question that the oracle file states only as a limit is not a law.
- a law has no new case that it predicts
- the model has more than one branch per law
- the work changes or simplifies an existing model
- the gap check leaves three or more gaps in one function

Say in the evidence which trigger fired, or that none did. When a trigger fires before the oracle is written, show the developer the design that the card produced, and get their approval with the laws.

**Write the law block.** The law block is the opening `//!` comment of the oracle file. The oracle file is a literate program, so write the block as prose. Its reader is a maintainer, or a developer who uses the library seriously and knows the codebase. Name internal parts without introducing them, and do not explain the language, the library's basic ideas, or what a reader of the code can see at once. Spend the words on what such a reader could get wrong, and state the case itself. Do not paste the fields of a template or a list of law names. Write continuous prose in this order. The names of the parts below are for you, so do not use them as labels in the file.

1. **What this oracle owns**, in one or two plain sentences, about 40 words in all. Give the concrete promise it maintains, the public entry point and the checkpoints where the promise is owed, and the owned code. A reader who stops here knows what the file is for. Name the promise itself. "The output matches what the README documents" names no promise. For example: "This oracle owns the text that `slugify(input)` returns, checked on the returned `String`. It owns `src/slug.rs`."

2. **The contract at a glance.** A short code block, right after those sentences, that shows the public API promises this oracle maintains. A reader takes it in at one look. Give it no title, and no sentence that introduces it. Mark the fence `text`. Write each line as a call, then a comment with its result:
   - the call is the public API, written the way a caller writes it, with concrete values where they make the promise clear.
   - the result is what the caller gets back or sees, as a value or a short phrase.
   - a condition goes at the end of the line, as "when ...".
   - an open law ends with `(open)`.
   - when several laws share one call, write the call once, and put one comment line under it for each law.

   Keep it to about five results. A call may span several lines. Never write an assertion, a test helper, or a checkpoint expression there, because those belong in the code. The block never shows how production computes the answer. For example:

   ```rust
   //! ```text
   //! slugify("Hello, World!")   // "hello-world", the words in lower case joined by "-"
   //! slugify("--a--")           // "a", with no hyphen at an edge
   //! slugify("crème brûlée")    // "cr-me-br-l-e" (open)
   //! ```
   ```

3. **The hook.** The one concrete case that shows where the promise is easy to get wrong. Write it as code where you can. Choose its form by the oracle's shape:

   | Shape | Hook |
   | --- | --- |
   | State, timing, or order with a surprising rule | A question that names the surprise, such as "Why does a ready task wait?" |
   | A pure function with documented examples | The documented example, then the nearby case that a quick reading gets wrong. "Hello, World!" gives "hello-world", so what does "--a--" give? |
   | The obvious implementation is wrong | The plausible implementation and the one input where it fails |

   When two forms fit, choose the one whose case a reader is most likely to get wrong.

4. **The mechanism.** The two or three moving parts that make the behavior necessary, in plain sentences. Give each a short name, such as the window, the head, or the applied receipt. Use the same name in the law names, and later in the declared states and the calibrations.
5. **The laws.** Each one is one sentence over its domain ("For every ..."), with the source of its promise in the documentation's own words where you can. Then give the edges where it is easy to get wrong, and what a caller sees when the law breaks.
6. **How the oracle knows.** Say what the model reads to predict each law, which histories reach the edges, what the driver observes and does not observe and why, and where the check compares.
7. **Limits and open questions**, last, each with its reason.

Avoid the two generic openings: a summary that says the code does what its documentation promises, and a law that restates the implementation. A model of that law would be the same code, so it could not catch a defect.

Keep the law block to about 40 lines of prose, plus the contract code block. It never mentions a review or an open question. A point that the developer has not decided appears only as a limit, with its reason. The block does not tell the story of the session either, so it has no "the maintainer approved", "the developer deferred", or "as the probe showed". A developer's decision is stated as the rule it made, and a limit's reason is about the code, such as "`slugify` drops every character outside ASCII". When a developer's decision is the authority for a law, write it as "Decision by <name> (GitHub <login>), <date>: <the rule>", the same way in `Law.authority`. On a team, a reader needs to know whom to ask. Take the login from `gh api user --jq .login`, or ask the developer. Write the login without an `@`, so that a copy into a pull request does not notify anyone.

**Then write the code under it.** Step 6 of `cargo orckales skill setup` has one complete oracle file. Read it for the shape of the parts before you write any code. The steps below give the rules for each part.

- Each boundary condition from the probes and the law worksheet becomes a constructed history. If there was no first session, fill in the worksheet from `cargo orckales skill explore` for each law first.
- A property has one law record: `statement`, `authority`, and `limits`. The check gives each comparison a law name, and a failure, a calibration, and the gap report all use that name. Give each law its own name in the check, so a failure names the law it breaks. Laws that share one authority can share a property, and then `statement` states each of them. Give a law its own property when its authority, its limits, or its owned code differ.
- Put prose beside the model, the histories, the driver, and the check that says why each one predicts or tests the promised result.

**Check the law block:**

- From the prose alone, a reader can predict one observation of each law. For a no-panic law, the observation is that the call returns.
- It starts with one or two sentences on what the oracle owns, then the contract code block: public API calls and their results, with no assertion or helper. Each line states the same law as its sentence.
- No law restates the code.
- Each law sentence matches the law that the developer approved. If they disagree, the adopted law decides. Fix the prose, and tell the developer. A new heading for a law is not a law change. A changed sentence, domain, or checkpoint is.

Keep the law block, the `Law` record, and the model in step. A change to one updates the others in the same change. When a decision changes a law during the work, rewrite the law block at once, not at the end.

## 2. Freeze what the oracle must preserve

Write these down. They stay fixed while you build the oracle.

- The laws and their checkpoints, as the developer approved them.
- The owned production code: the files or functions that the oracle answers for.
- The freedoms that the contract leaves open, such as the order of independent events, scheduling, or representation. The oracle must accept every allowed choice.

Do not weaken a check, history, or law in the same step that clears a failure. Make each weakening its own decision, with its own reason.

**Name the parts, then reconstruct.** Before you trust a model:

- List its actions, its state, and its observations. Give each one its job: the law sentence it serves, or the legality it decides.
- Write each model rule as one sentence of the law. Mark any rule that you added and did not find in the authority.
- Rebuild the known examples from the docs, the issues, and the existing tests with the histories and the model. A known example that the model cannot reproduce shows a missing part or a wrong rule.
- When two rules conflict, record the conflict as an open question for the developer. Do not pick a winner.

## 3. Choose the model

Build the strongest model that the approved laws need. It predicts every observation that the laws make a claim about. The choice of model is yours, so do not ask the developer to pick between a complete model and partial checks.

Pick by the shape of the law, in this order, and use the first style that can state it:

1. **The observation is a function of the inputs or the whole history.** Write a pure function from the history to the expected observation. This is the default.
2. **A data structure with a simple abstract view.** Write a naive reference structure, such as a `Vec`, a `BTreeMap`, or a sorted copy, and compare production's observable state with it at each checkpoint.
3. **A lifecycle or protocol with named phases.** Write a transition table whose rows are `from`, `event`, `guard`, `to`, and `effect`.
4. **A stateful API without natural phases.** Write a pure step function from a state and an action to the next state and the expected observation, defined for every legal action.
5. **The exact output is hard to compute.** State relations between runs, such as a round trip, incremental equals recompute, or order independence. Each relation needs a calibration that shows it can fail.
6. **The contract allows several outcomes.** Predict the **allowed set**, and cite the contract clause for each choice. Never pick one outcome that the contract leaves open.

Mixing styles is fine. A small example of each style is in `cargo orckales docs model-styles`.

When two styles fit the law, draft both briefly, keep the one that states the law most directly, and name the other in the law block, so a reader can choose it later.

**Structure rules:**

- One dispatch per role. The model and the driver may each branch on the action kind once.
- The model is pure. `model(&self, history, trace)` returns the expected result from the history. It may read the inputs that the driver recorded in the trace, never what production showed. It keeps no hidden state, and it must accept any prefix of a trace, because a driver that panics cuts its trace short.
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

Techniques are in the guide's part on the model: `cargo orckales docs guide`.

## 4. Account for every distinction

Show what each law, model field, and model branch contributes.

- **A law.** Give a legal history that the other laws allow and this law rejects.
- **A model state or field.** Give a legal continuation of one or more actions after which two states that differ only in it must give different observations, or allow different actions. A FIFO queue holding `[1, 2]` and one holding `[1, 3]` agree after one dequeue and differ after two.
- **A branch or exception.** Give the history that needs it. If none exists, remove it.

If you cannot find a witness, look for a simpler representation before you add more machinery. For example, three disjoint sets of ids that move between each other may be one map from id to status. Count complexity that you move into helpers, adapters, or mappings. Moving it does not remove it. The design grammar card shows how to compare a simplification with the model it replaces.

**Laws stay simple. History generators may be elaborate.** Reaching a hard state can need a sophisticated generator. Put that work in the histories, not in the model.

## 5. Build histories that reach the law

- **Grammar.** The strategy that `Histories::generated(strategy)` takes produces only legal histories. Build legality into it with `prop_map`, `prop_flat_map`, and `prop_oneof!`. Legality never lives in a filter after generation.
- **Call sequences.** For a stateful API, write the calls as a `ReferenceStateMachine` and generate them with `sequences::<M>(size)`. The history is a `Sequence<M>`. The machine's `transitions` offers only the calls that are legal in a state. Give it `preconditions` whenever a call is legal only in some states, because shrinking removes earlier calls, and only `preconditions` keeps the shorter sequence legal. The model reads `history.transitions()`. The driver iterates `history.steps()`, which tells shrinking which calls ran. Sequences are sequential, so the grammar generates no concurrency.

  ```rust
  impl ReferenceStateMachine for Pushes {
      type State = Pushes;
      type Transition = u32;

      fn init_state() -> BoxedStrategy<Pushes> {
          (1usize..4).prop_map(|capacity| Pushes { capacity }).boxed()
      }

      fn transitions(_state: &Pushes) -> BoxedStrategy<u32> {
          (0u32..8).boxed()
      }

      fn apply(state: Pushes, _number: &u32) -> Pushes {
          state
      }
  }

  // In the oracle: `type History = Sequence<Pushes>;`
  // In the property: `histories: Histories::generated(sequences::<Pushes>(1..20))`
  // By hand, for a constructed or a fixed history, inside the preconditions:
  // `Sequence::new(Pushes { capacity: 1 }, vec![1, 2])`
  ```

- **Changing a filter or validity predicate is a contract change.** Narrowing the grammar removes histories from the claim. Say which previously legal histories it removes and why.
- **Reach.** Declare each state that a law needs with `.state(name)`, and give each one a constructed history that enters it. A property with a declared state that no constructed history names fails in its `registration` unit, before any history runs. Put a state that you only count in `.measured(name)`. A literal example or a `.fixed(...)` history is a regression, not reach.
- **Constructed histories.** `.constructed(name, &[states], |base| ...)` builds a history from a generated base, and it must enter every named state on every base. It runs over 5 bases by default, and `.bases(n)` changes that. Derive the history from the base, for example the base's calls and then the calls that enter the state. Use a constant only for a fixed boundary shape. Keep the history inside the law's domain. Nothing checks that the strategy could generate it, so where it uses a value the strategy never generates, say so in `limits`.
- **Who reports a state.** A history enters a state in one of three ways. `reached` returns it from the history, the trace, or the model's result. The driver reports it with `observe.reach(state)`, which the default `reached` reads. Or production reports it with a probe. A state that is neither declared nor measured fails the history.
- **Probes.** Where production decides to enter a state, bind the state to that decision with `orckales_core::probe(state, entered)`. Give the probe the same value that production branches on, so that no code exists for the probe alone, and a mutant of the decision changes behavior too. A probe needs `orckales-core` in the production dependencies (step 2 of `cargo orckales skill setup`), so ask the developer first.

  ```rust
  let full = self.numbers.len() == self.capacity;
  orckales_core::probe("eviction", full);
  if full {
      self.numbers.pop_front();
  }
  ```

- **Cover the law's whole domain.** A mutant can only show what the histories vary. If the grammar covers part of the domain that the law states, say so in `limits`. Better, widen it.
- **Check each string class against the domain.** A regex strategy such as `"[a-z0-9-]{0,12}"` generates only the characters of its classes. Control characters, line breaks, non-ASCII letters, and multi-byte characters are boundary conditions. The law must decide them, or `limits` must state them.
- **Grammar controls.** For a claim about generated coverage, account for the four controls of ORC-004:
  - reconstruction: every known valid example can be generated
  - ablation: what each axis or rule contributes
  - range: the bounded domains and marginal cases
  - exclusion: a nearby invalid history that the grammar rejects

**Choose the run budget.** Random runs explore around the critical states. They do not reach them.

- **Cover every critical state by construction.** Each state that a law needs is a declared state with a constructed history, and a probe where production decides to enter it. Never raise `runs` to reach a state. With `Histories::enumerated(vec![...])`, every history runs, so a declared state needs no constructed history, and the property fails when no history entered it.
- **Need a state at least N times?** Give it N constructed histories.
- **Give at least one fixed seed** with `.fixed_seeds(&[1, 2])`. A generated property without one fails in its `registration` unit. The random campaign always runs beside the fixed seeds. A kill that only the random campaign finds is a gap until you keep its history as a fixed or constructed history.
- **Start `runs` at its default of 100** for a fast driver, and set `.runs(25)` to `.runs(50)` for a slow one.
- **Keep it fast.** The gap check builds the package and runs the tests of the owning properties once for each mutant, so oracle time multiplies. Aim for each oracle file to finish in a few seconds in a normal run. Lower `runs` before you remove a dimension.
- **Read the reach counts.** `cargo test -p <package> -- --exact <test> --nocapture` prints one line per unit, with how many histories entered each state. If a measured state is rare, add a constructed history or change the strategy's weights. Do not only add runs.
- **Run a longer random campaign with `ORCKALES_RUNS_MULTIPLIER=<n> cargo test`**, locally or on a schedule. Do not raise `runs` in the file for it. The variable multiplies the run budget of the random campaign only, so each fixed-seed campaign runs the same histories as before.
- **Lowering `runs` or `bases`, removing a fixed seed, or removing a constructed history is a weakening.** Give its reason in the change.

Techniques are in the guide's part on histories.

## 6. Write the driver and the check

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
  - For an allowed set, accept any member, and report the rest with `violation(checkpoint, law, difference)`.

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

  A check for an allowed set, where the model returns every allowed value:

  ```rust
  fn check(&self, _numbers: &Vec<u32>, trace: &Trace, allowed: &Vec<Value>) -> Verdict {
      match trace.first("picked") {
          Some(picked) if allowed.contains(picked) => Verdict::Pass,
          Some(_) => violation("picked", "picks an even number", "the pick is not an even number of the input"),
          None => violation("picked", "picks an even number", "no pick was observed"),
      }
  }
  ```

- **Calibration.** A calibration is a wrong answer and the law that must reject it. Give each law name of the check at least one. A property with none does not compile into a test.
  - `.calibrate_trace(name, law, history, |trace, history| ...)` returns a corrupted copy of the clean trace, or `None` when the corruption does not apply, which fails the calibration. `trace.replace(checkpoint, value)` changes the first observation at a checkpoint.
  - `.calibrate_driver(name, law, history, |history, observe| ...)` records what a wrong implementation would show. A mutant driver that panics rejects nothing.
  - `.with_difference(text)` after a calibration requires that text in the violation's difference, so the check rejects the wrong answer for the reason you name.
  - Each calibration is bound to one existing history: `HistoryRef::Constructed(name)`, which is its first base, `HistoryRef::Fixed(name)`, or `HistoryRef::Enumerated(index)`. That history must pass clean, and the check must then reject the wrong answer under exactly the named law. When the check chains laws, corrupt only what the named law reads, or an earlier law rejects first.

  ```rust
  .calibrate_trace(
      "another slug",
      "slug text",
      HistoryRef::Constructed("the words of the base as a slug"),
      |trace, _| trace.replace("slug", "another-slug"),
  )
  .calibrate_driver(
      "a panic",
      "no panic",
      HistoryRef::Fixed("the empty input"),
      |_, observe| observe.observe("panic", "index out of bounds"),
  )
  ```

- **Ownership.** Put the owned code on the property's `owns` list. Own only what the laws cover. The gap check judges only owned code, and its `--source` selects files.
  - An entry is a file of the property's own package, relative to that package (`src/slug.rs`), or a path in that file (`src/slug.rs#slugify`, `src/memo.rs#Memo`, `src/memo.rs#Memo::get`).
  - A path entry owns each function whose path holds it as whole `::` segments. Generic parameters do not count, and a method of a trait impl is named by its type, so `fmt` of `impl Display for Slug<T>` is `Slug::fmt`. A short path matches wherever it appears: `#get` owns every function named `get` in the file.
  - An entry does not follow calls. A private helper that an owned function calls needs its own entry, or own the whole file. A mutant outside any function belongs to a whole-file entry only.
  - When a whole-file entry pulls in another contract, such as a second API in the same file, write that contract's own oracle, or report its gaps as outside this oracle's scope.
  - Owned code that serves another module's contract belongs to that module's oracle. Owned code with no behavior that anyone observes is possible dead code. Investigate it as step 8 says.
  - Several properties may own the same function. A mutant is killed when a law of any of its owners rejects it.

**Lint as you go.** After you edit an oracle file, run `cargo orckales lint -p <package>`. Run the repository's own checks on each oracle file and each changed production file, and again before you finish. Fix every report. An oracle lint is forbidden, so an `#[allow]` cannot silence it. In a first session the lint tools are not installed yet. Run the repository's own checks, and go on.

Techniques are in the guide's part on the driver and the check.

## 7. Show the evidence that fits the change

The evidence depends on the kind of work:

| Work | Evidence |
| --- | --- |
| **Fix a defect** | The extended oracle fails on unchanged production under the adopted law (RED). The repaired production passes (GREEN). Neighboring laws still pass. A calibration keeps the defect's wrong answer, and its law rejects it. |
| **Refactor without changing behavior** | The oracle files are unchanged, or only strengthened, and pass on old and new production. The gap check runs on both with the same seed. No function has a gap after the change that had none before, and each gap in a changed function is closed or its directive acted on. No RED is expected. |
| **Add or strengthen an oracle over correct production** | Production passes. Each calibration's law rejects its wrong answer, and the gap check's kills name the intended law. No RED is expected. |

A refactor that needs a changed law, check, or history is not a pure refactor. Treat the law change first (step 1). Compare two gap runs by function and change, not by mutant id. An id holds the mutant's line, so it changes when code moves.

**To fix a defect:**

1. Run the extended oracle on **unchanged** production: `cargo test -p <package> -- --exact <test>`. It must fail on the defect with a `failure: law "<name>"` line under the adopted law. This is RED. Keep the output with its `replay:` line. Any other `failure:` line is not RED. A calibration failure, a reach failure, a model crash, or a framework error is the oracle's own setup, so fix the oracle first. A driver crash means the driver or production panicked where no law judged it. If production panicked on a legal history, record the panic with `caught`, and let the law that forbids it give the verdict.
2. Change production, and rerun the oracle after each attempt. It also shows when an attempt breaks a neighboring law.
3. Run the oracle again. It passes. This is GREEN.
4. Keep the defect as a calibration: the wrong answer that the defect produced, bound to the history that reached it. Every later run then shows that the law rejects it.

For a defect fix, do not change production before step 1. A later run does not make up for a skipped RED.

**Clean up production once GREEN.** The oracle now protects the law, so use it to simplify:

- Refactor the code around the change. Do not insert a new branch beside an old one that does almost the same thing.
- Remove states, flags, branches, and recovery paths that no law needs. A surviving mutant shows only that the current histories did not expose the code. Before you remove it, use the mutant gap search to rule out a missing history, observation, or law, and give the contract's reason that no legal history can observe it. A green rerun of the same oracle is not that reason.
- Prefer a change that shrinks the code, or leaves its size the same. If the repository sets a size rule, such as a net-negative diff, follow it.
- For a larger cleanup, draft two or three designs that pass the same oracle, such as a table for branches, one state field for three, or a recompute for a cache. Give each one's trade-off, and let the developer choose when the choice is theirs. Do not keep only the first design you find.
- Rerun the oracle and the gap check after each cleanup.

Techniques are in the guide's part on evidence.

## 8. Close every gap

Run the gap check on the owned code as step 7 of `cargo orckales skill setup` says, then work from its report. Exit 2 is a refusal, so do what its `fix` line says. Exit 3 is a tool error, so report it with `error.log`, and do not change the oracle. The run prints one `legend` line for each class of gap that is present, with what the class is and the one thing to do. `summary.md` gives each gap its own instruction. Do what it says, within the rules below. The classes are in `cargo orckales docs gaps`.

- **There are no equivalent mutants.** A surviving mutant shows a missing history, observation, or law, or it shows dead code.
- **There are no exclusions.** `#[mutants::skip]`, an exclusion in `.cargo/mutants.toml`, and a narrowed `owns` list that drops code with a gap are exits.
- **`unreached`** is code that no history of its owners runs. Add the missing dimension to the history grammar, or add a constructed history that reaches the code. The gap check gives this class only when `cargo-llvm-cov` is installed. Without it, such a mutant is `not-observed`.
- **`not-observed`** is an effect that the driver does not record, or one that no history makes different. A changed condition can still lead to the same result when both branches agree on every generated input. Then add a history where they diverge. Otherwise, record the effect.
- **`not-judged`** is an observation that changed while every check accepted it. Make a law reject it. If the mutant only moved production to another member of an allowed set, it is an allowed alternative. Report it with its id, the clause, and the history, apart from the kills. Do not strengthen the law or change production to kill it. The developer decides whether that blocks the work.
- **`extra-work` is a fast path.** The change gives the same results for more work. Keep the shortcut, and declare the bound that the directive names, `work: Some(ratio)` on the property, which kills the mutant under the law `work bound`.
- **A lost fast path is `not-observed` until production counts the work.** The bound compares counts, so production must count the work that the shortcut saves, with `orckales_core::work::tick()` on the slow path. That needs `orckales-core` in the production dependencies, so ask the developer first. A declared bound over histories that count no work fails the property.
- **`random-only-kill`** means a law rejected the mutant only in the random campaign. The grammar can reach the case, and no history that replays does. Add a constructed history or a grammar dimension that reaches it, or keep the counterexample as a `.fixed(...)` history. The counterexample is in that mutant's log in the report directory, under `mutants/<n>/mutants.out/log/`, or under `authored/<id>/` for an authored mutant, in the `history` field of the `orckales-evidence:` line of the `random seed` unit.
- **`crashed`** means production panicked, or the test process ended, where no law judged it. Record the panic with `caught`, and state the law that decides the outcome of that input.
- **`framework-error`** means only a framework check failed, such as reach. It judges no behavior. A mutant in a `probe` argument that production does not branch on ends here, so give the probe the value that production branches on.
- **`timeout`** means the owner tests did not end in time. Bound the driver's work by a count, and let a law reject the passed bound.
- **`blocked`** means every owner fails with no mutant active. Make the owner pass, then check again.
- **Code whose removal no legal history can observe is dead.** The gap check alone cannot show this, because its histories are a sample. First rule out a missing history, observation, or law. Then remove the code in the same change, give the contract's reason in the evidence, because it is a production change, and rerun the oracle and the gap check.
- **A redundant condition is dead code too.** If no input can make the change behave differently because another condition already decides the result, simplify the production code, rerun, and name the lines you removed. For example, `!items.is_empty() && items.len() > 1` becomes `items.len() > 1`.
- **A law that kills nothing** owns no mutated code, or its witness never varies in the histories. Check its witness and its constructed history. If the law still kills nothing, it may restate another law, so compare the two. If every change that breaks it also breaks the other law, merge them, as a law change. The report's "First law to reject, by law" table credits a kill only to the first law that rejects, so a law with no count is not shown to be useless. Before you restate or delete it, show with a calibration that it rejects a wrong answer that no other law rejects.
- **A stated limit does not close a gap.** If a survivor differs from the original only on inputs that the law's limits leave out, the gap is open. Report it with that reason, and recommend widening the grammar and the law to say what the code promises there. If that behavior is truly not part of the contract, the code that the mutant changes is a production question for the owner. Either way, the developer decides.
- **A gap that existed before your change still counts** when it is in a function you changed. Report it with its law question. Do not take an exit.
- **Never propose an exit.** If a gap can be neither killed nor removed, it is a framework bug. Stop work on that gap, report its id and evidence to the developer, and keep working on the other gaps.
- **A mutant that no oracle could possibly detect is an invalid mutant.** The gap check must not produce it, so it is a framework bug. Report it the same way. You do not decide that a mutant is invalid, and the label does not close its gap.
- **Validity follows the types.** A mutant is judged over the domain that the Rust types admit, so `u32` includes `0` and `u32::MAX`, and `f64` includes `NaN`. A narrower domain stated only in the law's prose does not make a mutant invalid. Cover the type's whole domain, or narrow the type, for example with `NonZeroUsize`.
- **Never write "equivalent" or "needs a maintainer's decision" in your report.** For a survivor you cannot kill, give the histories you tried and what they showed, and follow its directive.
- **Few mutants are weak evidence.** cargo-mutants chooses its mutants. If it generates few mutants for an owned function, or none on a law's decisions, write the wrong implementations that the laws must reject yourself: as authored mutants for the gap check, with `--mutants <dir>` and step 2 of `cargo orckales docs mutant-gap-search`, or as calibrations with a mutant driver. Say in the evidence that cargo-mutants judged little there.
- **`does-not-apply`** means the check did not run an authored mutant: its `find` text has no single place in its source, or the package does not build with it. Correct the mutant, and run it again.
- **Three or more gaps in one function** fire the design grammar trigger (step 1). Stop, read the card, and write its parts list for that function before you add a history. Adding histories first is the shortcut "Skipped design grammar".

Use the mutant gap search card, `cargo orckales docs mutant-gap-search`, for a survivor whose missing history is not obvious.

While you iterate, narrow the run with `--only <id>`, `--source <file>`, or `--property <id>`. A narrowed run is partial, and its output says so. Finish with a full check.

## 9. Report the evidence

The evidence counts only as a set. One item alone proves little. Give the items that fit the kind of change (step 7).

- **Law.** The law and its authority, and whether it was reused, changed, or new.
- **Reach.** Each declared state and how many histories entered it.
- **Before and after.** For a defect fix, RED on unchanged production and GREEN after the change. For a refactor, the same oracle passing on old and new production, and the two gap runs with the same seed. For a new oracle over correct code, production passing.
- **Wrong answers.** The calibrations and the law that rejects each one, with the calibration that keeps the original defect. The gap check's count of mutants that each law rejected first.
- **Gaps.** The gap check's totals, and any gap reported as a framework bug.
- **Limits.** The states, paths, and observations that the evidence does not cover.

Put the evidence block in the pull request description. When a change claims that an oracle is new, repaired, or fully audited, ORC-012 applies. Also keep the evidence in a versioned record tied to the reviewed commit.

When review findings arrive, run `cargo orckales skill evaluate-review`.

## Instruments

Use a card when one of these uncertainties is real. There is no required sequence.

| Uncertainty | Card |
| --- | --- |
| The promise is unclear, or two readings predict different behavior | `cargo orckales docs law-discovery` |
| Production and the model may share a mistake | `cargo orckales docs challenge-review` |
| Two obligations collide under some condition | `cargo orckales docs tension-scan` |
| Laws overlap, or their concepts seem wrong | `cargo orckales docs law-restructuring` |
| The model keeps growing, a simplification is proposed, or the law has many interacting rules | `cargo orckales docs design-grammar` |
| The oracle is green but may accept a wrong implementation | `cargo orckales docs mutant-gap-search` |
