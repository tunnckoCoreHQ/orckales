---
description: "Card: is this model the smallest one that keeps the law"
---

# Design grammar

This card is a reasoning aid for one uncertainty. Use it inside the task that the developer authorized. It adds no requirement, and it fixes no workflow. The checklist owns the requirements (`cargo orckales docs checklist`), the glossary owns the terms (`cargo orckales docs glossary`), and the table that chooses between the cards is at the end of `cargo orckales docs guide`.

Keep these apart: source statements, observed behavior, generated examples, hypotheses, and design judgments. An existing contract limits what you can call correct. A design proposal may challenge the contract, but only the authority for the task can change it, and a result of this card changes nothing in the contract. Record the question, the operation, the source pointers, the concrete witness, and the open part in the notes of the task. No finding is a useful result. A reasoning witness is not an executed test, and passing sampled histories is not proof.

**Use when.** The law has many rules that interact, the model keeps growing, someone proposes a simplification, or the law makes claims about state, concurrency, retries, or ownership. An ordinary oracle needs only the design skill (`cargo orckales skill design`).

**Inputs.**

- The approved potential laws with their checkpoints, and the freedoms that the contract leaves open. The design skill fixes these before the model is built.
- The owned production code.
- The known examples: docs, issues, and existing tests.
- One nearby invalid history that the oracle must reject.

Keep the invalid history and the examples fixed before you simplify anything. A case that shaped the design is a regression case afterwards. It is not evidence of range.

## Operation

1. **State the preservation relation.** Say which one of these the work keeps:
   - **Reconstruction.** The model accounts for the documented behavior.
   - **Named laws.** The model keeps each adopted law. Behavior that no law names may change.
   - **Same observations.** Under fixed assumptions, the old model and the new model allow the same observations at the same checkpoints.

   Name the checkpoints, the assumptions, and the freedoms that the contract leaves open. The developer's approval of the laws fixes the intended contract. It is not evidence that a model meets the contract.

2. **Separate what you found from what you added.** Each rule cites its authority, or you mark it as added. Production output is evidence, never authority. A rule that only repeats the current behavior of production can make a defect a part of the law.

3. **Admit a part only for a job.** A part is an action, a state field, or an observation. In an oracle file, these are a variant of the history's action type, a field of the model's state, and a checkpoint that the driver records. Admit a part only when it rebuilds a sourced behavior, decides legality, or keeps a named law. A production component under a new name is not a part.

4. **Record rules and conflicts.** Write each rule as one sentence of the law. When two rules conflict, keep both, and mark the conflict as an open question for the developer. Record a priority only when the authority gives one.

5. **Check overlaps.** Where two parts share state or timing, ask whether the interaction itself carries a law, such as a cleanup that races a late completion. Keep the function of that interaction. Its original shape can change.

6. **Reconstruct, then simplify.**
   - Rebuild every known example with the histories and the model. Revise the model if it cannot rebuild one.
   - Remove each part and each rule in turn. If nothing breaks, remove it or make it a comment. Nothing breaks when every example is still rebuilt, every law is still kept, and the invalid history is still rejected.
   - Then try a different representation. The removal of one part at a time does not find a joint replacement. Examples:
     - Three disjoint sets of ids become one map of id to status.
     - A stored value becomes a derived one.
     - Two states with the same futures merge.
     - A case table becomes one general rule.
   - Count the complexity that moves into helpers, adapters, or mappings. A move does not remove it.

   Call the result a reduced model, not a minimal one. Local removal shows only that no simplification you tried succeeded.

7. **Compare every simplification in both directions.** Under the same assumptions and checkpoints, find:
   - histories that the new model allows and the old model rejects, which is a weakening
   - histories that the new model rejects and the old model allows, which is a strengthening

   Report one of these results: weakening, strengthening, both, or no difference found within the stated scope. Name the scope, such as "sampled, 2,000 histories" or "every history up to 6 steps". A generated history source gives a scope of the first kind, and an enumerated source gives one of the second kind. No difference in a sample is not equivalence. A mapping between the two models is part of what a reviewer checks. It must not hide an observation to make the models agree.

   Keep three kinds of change apart:
   - **Refactor.** The allowed behavior stays the same.
   - **Refine.** The model adds a guarantee, or narrows what it allows.
   - **Revise.** The contract itself changes. That is a law question for the developer.

   Change the law, a filter of the history grammar, and an observation in separate steps. Each change needs its own comparison.

8. **Offer adjacent forms.** From the parts and the rules, sketch two to four forms that keep every adopted law but differ in a real way: another representation, another allowed-set choice, another split of laws across properties, or another production structure that the same oracle accepts. Give the route to each form, what it keeps, what it changes, and its cost. Merge forms that differ only in naming or detail. Rank them only when asked. When the choice is the developer's, present the forms and let the developer pick.

9. **Optionally check a formal model.** For a consequential claim about state, concurrency, retries, or ownership, translate the reduced model into TLA+ or the language of a similar model checker.
   - Add state only where it changes the allowed future behavior. Write derived values as definitions.
   - Classify each obligation: a state invariant, a property of transitions or histories, or a progress property. A progress property needs a stated fairness assumption. Add a fairness assumption only when a source supports it, never only to make a check pass.
   - Mark a property that the transition relation enforces by construction. It shows a choice in the model, not a fact about production.
   - Run a passing configuration, and a deliberately weakened one that must produce the expected counterexample. Without the second run, the check has not shown that it can find the failure.
   - Report the exact mode: an exhaustive finite model, a depth-limited run, a simulation, or an incomplete run. Record the constraints and the overrides.

   A passing model check does not show that the model matches production. The histories and the check of the oracle do that. Orckales generates no thread schedule, so a history holds a schedule only as data that the driver enacts.

**Return.**

- The preservation relation, with its checkpoints, assumptions, and freedoms.
- The parts, each with its job and a witness.
- The rules with their sources, and the open conflicts.
- The reduced model, and the comparison for each simplification.
- The adjacent forms, each with what it keeps, what it changes, and its cost.
- The results of a formal check with their mode, when one ran.
- What the work does not establish.

**Control.** Keep the known examples and the invalid history fixed while you simplify. A simplification that rejects an allowed outcome narrows the contract.

**Distortion.**

- An awkward rule that is removed for elegance. It may be earned, so keep it with its witness.
- A reduced model that is called minimal.
- Two models that are called equivalent because a sample found no difference.
- The current behavior of production that is written into the law.
- A mapping that hides an observation.

**Stop when.** Every part has a job and a witness, every simplification has its comparison, and each open conflict is with the developer.
