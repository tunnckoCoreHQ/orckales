---
description: "Card: could the implementation, the model, or the law be wrong"
---

# Challenge review

This card is a reasoning aid for one uncertainty. Use it inside the task that the developer authorized. It adds no requirement, and it fixes no workflow. The checklist owns the requirements (`cargo orckales docs checklist`), the glossary owns the terms (`cargo orckales docs glossary`), and the table that chooses between the cards is at the end of `cargo orckales docs guide`.

Keep these apart: source statements, observed behavior, generated examples, hypotheses, and design judgments. An existing contract limits what you can call correct. A design proposal may challenge the contract, but only the authority for the task can change it, and a result of this card changes nothing in the contract. Record the question, the operation, the source pointers, the concrete witness, and the open part in the notes of the task. No finding is a useful result. A reasoning witness is not an executed test, and passing sampled histories is not proof.

**Use when.** A model, an oracle, or a proposed law needs a concrete challenge.

**Inputs.** One artifact or candidate, its sources, its claimed domain, and its success criterion. Prefer a fresh reviewer that has not seen the verdict the author wants. Without that separation, report the result as a self-critique, not as independent validation.

## Operation

Start with a plausible way in which this account could be wrong. Select the levels that apply. They are different questions, and they have no required order.

| Level | Challenge |
| --- | --- |
| Enforcement | Find a legal history or a wrong output that the model, the history grammar, the driver, or the recorded observations cannot distinguish. Can the intended production path stay unexercised while the property passes? |
| Formulation | Find an omitted precondition, an excessive guarantee, a wrong checkpoint, or an ambiguous observation. Try a correct alternative implementation, and a wrong one. |
| Suitability | Question whether the promised behavior is desirable, safe, or conventional. Name the external contract, the standard, the consequence for a user, or the engineering reason that makes the objection apply. |
| Composition | Find obligations that conflict, that duplicate each other, or that need a shared rule of order or authority. If that is the material uncertainty, run `cargo orckales docs tension-scan` or `cargo orckales docs law-restructuring`. |
| Concepts | Question the chosen distinctions of identity, state, ownership, or boundary. Describe the same case without its current names, and check what is lost and what becomes visible. |

For a suspected information gap, run `cargo orckales docs law-discovery`, and use step 5 of its operation.

### Locate the repair

The level names what to challenge. When evidence shows a problem, use this table to locate the repair.

| Finding or question | Possible repair location |
| --- | --- |
| Production disagrees with an accepted law. | Production code. |
| The model predicts behavior that the accepted law does not allow. | The model. |
| An accepted law promises too much or too little, or conflicts with another law. | An authorized contract decision, then changes to the model and the property. |
| The law needs information that the production path does not have at the promised checkpoint. | The provider, the protocol, the architecture, or an authorized contract decision. |
| The check rejects an allowed intermediate observation, or accepts a wrong one. | The evaluation: the checkpoint, the history grammar, the driver, the observation, or the check. |
| Correct behavior still fails the need of the user. | The requirement, and whether it suits the intended use. |

These locations can overlap. Name the evidence for each location before you choose a repair. A change to the check cannot repair a defect in production, and it cannot supply missing information.

An accepted contract stays an obligation even if the current path does not have the information to meet it. A repair may need more data from the provider. A later checkpoint or a narrower guarantee needs an authorized contract decision.

For each material challenge, name the claim that it breaks, and construct a small legal history or a concrete failure. State the competing expected observations, the evidence that could decide between them, and a possible repair condition. Check that the challenge is inside the scope, and that its standard applies. A case outside the domain may motivate a change of scope. Label that proposal as one.

When execution is authorized and practical, run the experiment that decides. A wrong-answer control shows a rejection only when it reaches the intended comparison. In Orckales, a calibration is that control. Its unit fails unless the check rejects the wrong answer under the law that the calibration names. For the rules of a calibration and the outcomes of a mutant, see ORC-006 in `cargo orckales docs checklist`. An argument from the source can stay useful when execution is not available. Label it as an argument.

For a search across many plausible wrong implementations, the gap check runs the mutants that cargo-mutants makes, and the authored mutants that `--mutants` gives it (`cargo orckales docs gaps`). To design a mutant yourself and to classify a survivor, run `cargo orckales docs mutant-gap-search`.

**Return.** Supported defects, design objections, and untested hypotheses, as three separate kinds of finding. Give each its sources, its witness, its outcome, and its repair condition. For a defect, identify the test gap that let the class of failure pass.

**Control.** Explain what would refute the criticism. Check whether the challenge would also reject a valid implementation, and whether it depends on a condition that the contract excludes. A critical stance is no evidence of a defect.

**Distortion.**

- General pessimism with no concrete history.
- An external standard that does not apply.
- A reviewer who follows the author's account.
- A preferred design that is treated as evidence of a current defect.

**Stop when.** Each material challenge has evidence, or an explicit experiment that is still open. No supported finding is a valid result. A challenge to a law does not replace the law.
