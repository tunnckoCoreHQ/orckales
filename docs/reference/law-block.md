---
description: How to write the law block that opens an oracle file
---

# The law block

The law block is the opening `//!` comment of an oracle file. Write it before the code. The design skill, `cargo orckales skill design`, says when to write it and when to rewrite it.

The oracle file is a literate program, so the block is prose. Its reader is a maintainer, or a developer who uses the library seriously and knows the codebase. Name internal parts without introducing them. Spend the words on what such a reader could get wrong, and state the case itself. Leave out the language, the library's basic ideas, and what a reader of the code can see at once.

## The parts, in order

Write continuous prose in this order. The names of the parts are for you. The file carries none of them as a label, and it holds no pasted template fields and no list of law names.

1. **What this oracle owns**, in one or two plain sentences, about 40 words in all. Give the concrete promise it maintains, the public entry point and the checkpoints where the promise is owed, and the owned code. A reader who stops here knows what the file is for. Name the promise itself. "The output matches what the README documents" names no promise. For example: "This oracle owns the text that `slugify(input)` returns, checked on the returned `String`. It owns `src/slug.rs`."

2. **The contract at a glance.** A short code block, right after those sentences, that shows the public API promises this oracle maintains. A reader takes it in at one look. Give it no title, and no sentence that introduces it. Mark the fence `text`. Write each line as a call, then a comment with its result:
   - the call is the public API, written the way a caller writes it, with concrete values where they make the promise clear.
   - the result is what the caller gets back or sees, as a value or a short phrase.
   - a condition goes at the end of the line, as "when ...".
   - an open law ends with `(open)`.
   - when several laws share one call, write the call once, and put one comment line under it for each law.

   Keep it to about five results. A call may span several lines. The block holds calls and results only. An assertion, a test helper, a checkpoint expression, and the way production computes the answer belong in the code. For example:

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

## Rules for the whole block

- **Length.** About 40 lines of prose, plus the contract code block.
- **Two openings fail.** A summary that says the code does what its documentation promises names no promise. A law that restates the implementation has a model that is the same code, so it cannot catch a defect.
- **Decided rules only.** The block states each developer's decision as the rule it made. A point that the developer has not decided appears only as a limit, with its reason. The reason is about the code, such as "`slugify` drops every character outside ASCII". The session stays out of the block: no review, no open question, and no phrase such as "the maintainer approved", "the developer deferred", or "as the probe showed".
- **A decision as authority.** When a developer's decision is the authority for a law, write it as "Decision by <name> (GitHub <login>), <date>: <the rule>", the same way in `Law.authority`. On a team, a reader needs to know whom to ask. Take the login from `gh api user --jq .login`, or ask the developer. Write the login without an `@`, so that a copy into a pull request notifies nobody.

## Check the law block

The block is done when every line here is true:

- From the prose alone, a reader can predict one observation of each law. For a no-panic law, the observation is that the call returns.
- It starts with one or two sentences on what the oracle owns, then the contract code block: public API calls and their results, with no assertion or helper. Each line states the same law as its sentence.
- No law restates the code.
- Each law sentence matches the law that the developer approved. If they disagree, the adopted law decides. Fix the prose, and tell the developer. A new heading for a law is not a law change. A changed sentence, domain, or checkpoint is.
