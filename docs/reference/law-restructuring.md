---
description: "Card: should these laws be merged, split, replaced, or removed"
---

# Law restructuring

This card is a reasoning aid for one uncertainty. Use it inside the task that the developer authorized. It adds no requirement, and it fixes no workflow. The checklist owns the requirements (`cargo orckales docs checklist`), the glossary owns the terms (`cargo orckales docs glossary`), and the table that chooses between the cards is at the end of `cargo orckales docs guide`.

Keep these apart: source statements, observed behavior, generated examples, hypotheses, and design judgments. An existing contract limits what you can call correct. A design proposal may challenge the contract, but only the authority for the task can change it, and a result of this card changes nothing in the contract. Record the question, the operation, the source pointers, the concrete witness, and the open part in the notes of the task. No finding is a useful result. A reasoning witness is not an executed test, and passing sampled histories is not proof.

**Use when.** Laws overlap, laws need a missing distinction, or a merge, a split, a replacement, or a removal might express them better.

**Inputs.** The original laws with their authority, their motivations, their examples, and their limits. Include the properties that enforce them. Recover the obligations behind the labels before you simplify the labels.

## Operation

1. **Decompose the laws.** Break them into traceable obligations, conditions, distinctions, and promised observations. Check that these parts can rebuild each original claim. A category that you invented can lose the essential constraint. If the public wording and a property disagree, keep both claims and the open question of authority. A passing property alone cannot retire public wording.
2. **Propose another organization, and state the operation.** The operation is a merge under a common principle, a split by authority or by checkpoint, a replacement of a concept, or the retirement of an obligation with an explicit reason. Fewer words or fewer model fields alone do not show an improvement.
3. **Map every original obligation.** Say where the candidate preserves it, narrows it, strengthens it, rejects it, or leaves it open. State the insight that first made the obligation necessary. A claim may be overturned, but that needs a reason and a design decision. It must not vanish from the mapping.
4. **Derive the old and the new prediction.** Do this for a witness of each distinction that the new organization could erase. Compare the allowed outcomes and the forbidden outcomes. Check whether the change forbids a valid implementation, or admits a wrong design that the old laws rejected.
5. **Check preservation independently, when that is useful and authorized.** Give a fresh agent the original obligation, its sources, and one candidate. Hide the other candidates and the outcome that the author prefers. Ask what insight survives, what is overturned, and what the smallest repair is. Without that separation, describe the result as a trace audit, not as independent validation.

In an oracle file, a new organization changes the law record of a property, the law names that its check reports, and the calibrations that name those laws. Keep a property id unless the split or the merge needs a new one, because `--property` and the report of the gap check name a property by its id.

**Return.** The proposed organization, the mapping of old obligations to new ones, the witnesses with the status of their evidence, the losses, and the open design decisions. Keeping the existing laws separate is a valid result.

**Control.** Rebuild each original obligation from the candidate, and check its distinguishing witness. A change of meaning may be justified, but it is a contract change, not a refactor. A merge of prose does not require a merge of properties whose models or owned code differ.

**Distortion.**

- Neat categories that erase obligations.
- Speculative connections that are presented as established.
- Familiar wording that is preserved in place of the useful insight.

**Stop when.** The candidate states what it preserves and what it loses, or the source obligations cannot be rebuilt. An organization is not adopted because this operation produced it.
