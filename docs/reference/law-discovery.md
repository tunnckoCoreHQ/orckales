---
description: "Card: what behavior should this code promise"
---

# Law discovery

This card is a reasoning aid for one uncertainty. Use it inside the task that the developer authorized. It adds no requirement, and it fixes no workflow. The checklist owns the requirements (`cargo orckales docs checklist`), the glossary owns the terms (`cargo orckales docs glossary`), and the table that chooses between the cards is at the end of `cargo orckales docs guide`.

Keep these apart: source statements, observed behavior, generated examples, hypotheses, and design judgments. An existing contract limits what you can call correct. A design proposal may challenge the contract, but only the authority for the task can change it, and a result of this card changes nothing in the contract. Record the question, the operation, the source pointers, the concrete witness, and the open part in the notes of the task. No finding is a useful result. A reasoning witness is not an executed test, and passing sampled histories is not proof.

**Use when.** A bug, an example, or an implementation exists, but the promised behavior is unclear. Several reports may share one law. An existing law may join obligations that differ.

**Inputs.** The question, the contract sources, the known examples, the existing oracle with its limits, and the public observation that matters. A missing authority is a gap in the inputs. It gives no permission to infer a promise from production.

With several reports or examples, ask whether one obligation that a caller can see predicts their different symptoms. Name the preconditions that they share. Check an apparent outlier, and a nearby case that the obligation should permit. If those cases need different promises, split the proposal. A group of similar reports is a lead, not evidence.

## Operation

1. **State the obligation.** Use the terms of the domain before you describe machinery. Say for which legal inputs or histories, under which preconditions, what must be observable at which checkpoint. Include what can still be pending or unspecified.
2. **Trace its authority.** Separate the accepted contract, the observed current behavior, a mathematical consequence, and a proposed design. Explain why the obligation matters to a caller. A mathematical rule still needs an argument that it is the right rule for this API.
3. **Form a plausible rival.** Derive the prediction of the law and the prediction of the rival for the smallest legal history that separates them. Do not ask production for the expected answer. If the authority selects neither prediction, keep the design question open. One guess must not become an assertion.
4. **Compare an ordinary case with a nearby boundary case.** Change one relevant condition, such as cardinality, order, identity, authority, or the time of the observation. Keep the other conditions fixed where possible. Check that the boundary case is inside the claimed domain.
5. **Check the information at the checkpoint.** Find the checkpoint where the contract requires the proposed result. A pending state that the contract permits does not show a gap. Check whether the information that the responsible production path has at that checkpoint decides the result. Look for two legal histories that give the path the same initial state and the same inputs up to that checkpoint, but that require different public observations. If they exist, name the missing information, or the obligation of the provider. A candidate law may state a narrower scope. An accepted promise keeps its scope until its authority revises it.
6. **Describe the smallest independent model.** The model enacts the obligation and the limits of step 1, and it makes the rival prediction of step 3 and the boundary prediction of step 4. Keep the source facts that the information check of step 5 needs, even when the production path did not receive them. For each proposed merge of two model states, ask whether a legal continuation can distinguish them. Name each part of the model with the model alignment rule of the glossary.

The information check of step 5 asks what production can receive. The merge question of step 6 asks what the model must remember. An example shows the difference. A path must publish a full top ten after a deletion, but it receives only the old top ten and the deletion. Two datasets can then need different results while the path sees the same inputs. If the path can request the replacement rows, and the provider supplies them before publication, the path has the information. Judge the path at its own checkpoint.

**Return.** The candidate law and its law status, its source, the predictions of the law and of the rival, a concrete distinguishing witness, and the next experiment or the open decision. For an information gap, include the two histories that the path cannot tell apart, and the open decision about the source, the protocol, or the scope. For a simple law, a short paragraph and a worked example are enough. When the law goes into a property, its statement, its authority, and its open parts go into the fields `statement`, `authority`, and `limits` of the law record.

**Control.** Try a legal alternative implementation. Does the proposed law reject it only because its scheduling or its representation differs? Try a plausible wrong result too. Can the proposed observation distinguish it? If you claim an information gap, try a nearby path that supplies the missing input, such as a provider that sends the replacement rows. Check whether that input distinguishes the two histories before the checkpoint. If it does, the argument that the result is impossible does not apply to that path.

**Distortion.**

- An accident of the implementation that becomes a law.
- A vivid edge case that is treated as representative.
- An overstatement of what the contract owes at an intermediate checkpoint.

**Stop when.** The law is precise enough to enact independently, or a named missing authority or fact prevents a choice between the predictions. Continue the other authorized work, and keep that choice open.
