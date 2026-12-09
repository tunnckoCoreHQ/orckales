---
description: The worksheet that takes a few examples to one potential law
---

# The law worksheet

Fill in one worksheet for each potential law before you propose it. The worksheet takes you from a few examples to a general law. It is private: show the developer the law sentence, its authority, and what the probes showed, and nothing else from it.

```markdown
### L1 <short name>

- Examples: <each concrete case, with its source>
- What varies, what stays: <the parts that can change without changing the answer; the part that decides it>
- Law: For every <domain>, <promise>.
- Domain edges: <where the domain stops>
- New case: <an input in none of the sources, with its predicted result>
- Rebuilt examples: <each example derived from the law sentence alone; any that it gets wrong, and why>
- Dynamics: <how the result or state changes with each action or input>
- Constraints: <what holds in every history>
- Boundary conditions: <each edge; each one gets a constructed history>
- Authority: <document and section, or a decision: who (name and GitHub login), when, and the rule>
- Backing: stated | observed | open
- Rival: <a plausible different law>
- Witness: <a legal history where the law and the rival predict different observations>
- Checkpoint: <where the contract owes the observation>
```

## The fields

- **Examples** and **What varies, what stays.** For example, `parse_duration("2 hrs")` is `7_200_000` (README, Examples). The number, the spelling, and the spacing can change. The unit's length decides the answer.
- **Law.** One sentence over the domain. For example: "For every whole number `n` up to a million and every unit name `u` in the table, in any case and with or without a space, `parse_duration` of `n` followed by `u` is `n` times the length of `u`."
- **New case.** If you cannot write one, the law is still a list of examples. Write it again. A new case that only renames a value in the example, such as `/:id` for `/:name`, does not count.
- **Domain edges.** Wider than the examples. A block whose domain is only its own examples is not a law. Keep those examples as `.fixed(...)` histories, and as rebuilt examples of the general law that explains them.
- **Rebuilt examples.** An example that the law gets wrong shows a missing condition, a second law, or a source that disagrees. Say which.
- **Dynamics** are the model's rules, and the histories vary them. For a pure function, write "none: one call", and put the variation into the domain.
- **Constraints** hold whatever happens: a count never above its limit, an equality that is symmetric, a read that returns the last write. The check tests them at every checkpoint.
- **Boundary conditions** are the edges, where real behavior and most defects live: empty, zero, `-0.0`, `NaN`, an integer limit, the size limit, at capacity, the first and the last item, a multi-byte character, cleanup. A boundary that the law does not decide goes under open questions, and the grammar still generates it.
- **Backing.** The backing is `stated` if an authority states it, `observed` if production does it but nothing states it, and `open` if it is a question. A `stated` law is what you ask the developer to approve. It becomes adopted only when they do, and only adopted laws become expected results. An `observed` or `open` law goes to the developer as a question.
- **Production output is evidence, never authority.** A rule that you write only because production does it is model hacking. Mark that rule `observed`, and ask the developer. An analogy to another documented rule is not authority either. Mark that law `open`.

## Settle these too

- **What it assumes.** What providers, the environment, or neighboring code must supply.
- **What else witnesses it.** Other ways to observe the same law, such as an integration or a replay.
- **What public state it exposes.** Each readable field or getter needs a law or a stated limit.
- **What each probe found.** Each constraint, dynamic, or boundary becomes a law, a history dimension, or a constructed history. Keep a pointer to the probe that showed it.

The worksheet is done for a law when every field holds a value, the new case is one that no source lists, and every rebuilt example agrees with the law or names why it does not.
