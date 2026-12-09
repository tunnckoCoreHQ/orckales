---
description: "Card: do sound obligations conflict under the same conditions"
---

# Tension scan

This card is a reasoning aid for one uncertainty. Use it inside the task that the developer authorized. It adds no requirement, and it fixes no workflow. The checklist owns the requirements (`cargo orckales docs checklist`), the glossary owns the terms (`cargo orckales docs glossary`), and the table that chooses between the cards is at the end of `cargo orckales docs guide`.

Keep these apart: source statements, observed behavior, generated examples, hypotheses, and design judgments. An existing contract limits what you can call correct. A design proposal may challenge the contract, but only the authority for the task can change it, and a result of this card changes nothing in the contract. Record the question, the operation, the source pointers, the concrete witness, and the open part in the notes of the task. No finding is a useful result. A reasoning witness is not an executed test, and passing sampled histories is not proof.

**Use when.** Demands that are each sensible appear to collide, or new evidence may have changed an earlier conflict.

**Inputs.** The obligations and their sources, the condition in which they interact, and any earlier formulation of the conflict. Record which statements are accepted contracts, which are user goals, which are current behavior, and which are your own inferences.

## Operation

1. **Establish why each demand matters by itself.** If only one demand has support, return that asymmetry. Do not build two sides of equal weight from it.
2. **State the collision concretely.** Use this form: we need A and B, but under condition C, meeting A undermines B through mechanism M. Work through a legal history or a design consequence. Two opposing slogans are not a collision.
3. **Look for a missing distinction.** It can be a distinction of scope, authority, order, ownership, or checkpoint. Derive the consequences again with that distinction explicit.
4. **Check whether both original obligations survive.** The removal of a guarantee can be a proposed tradeoff. It does not show that the tension dissolved.
5. **On a recheck, identify the evidence.** Name the evidence that makes the tension stay live, sharpen, move, weaken, or dissolve. Read it against the original purpose. Recent or vivid material alone does not justify a change of the question.

**Return.** The demands with their sources, the concrete collision and its mechanism, the possible missing distinction, and the current status. The other valid result is no supported tension, with the missing support named. Keep interpretations that differ materially when the available authority cannot choose between them.

**Control.** State the case again without an A-against-B frame. Does the conflict still exist? Keep a collision that you generated apart from one that you observed.

**Distortion.**

- A symmetry that the sources do not support.
- A resolution that deletes an obligation.
- An ordinary clarification that is presented as a major design discovery.

**Stop when.** The collision or its dissolution is shown at the stated scope, or a specific missing fact or design decision is named.
