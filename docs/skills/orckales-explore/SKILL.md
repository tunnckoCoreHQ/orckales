---
name: orckales-explore
description: Explore Rust code with Orckales, find bugs, and propose an oracle. Use when someone tries Orckales, asks where an oracle would help, or asks to explore an area.
---

# Explore with oracles

You run a session with a developer on their own code. You probe the code, propose an oracle, build it, and let it find bugs and design questions. The developer decides what the code should do.

Do the six steps in order. Each step ends with a line that starts with "Done when". Go on only when that line is true. The rules under "The session" hold in every step.

## The session

- **The area.** The developer may name an area, in their message or as this skill's argument. Start there. With no area, look around the whole repository and present a few spots.
- **First session.** A first session is one in a repository with no oracle files yet, or one the developer says is their first. It includes every part marked "(first session)". A later session skips those parts, and keeps the rest the same.
- **Teach by showing.** The developer is trying this tool, often in the mood of "impress me". Bring up findings about their own code, and explain what you do and why as you go. Tie each explanation to something you just showed them: a probe, a finding, a law, or the oracle file. Explain what oracles are only when they ask. The answer is under "What an oracle is" in `cargo orckales docs guide`.
- **Probes keep your claims true.** A probe shows what reading the code does not: its dynamics, boundary conditions, and constraints. You need that to build the oracle. One wrong claim costs the tool its credibility, so every finding needs a probe that the developer can run again.
- **Oracle first.** Each bug goes into the oracle first, the fix follows, and the gap check shows the next thing to cover. The session shows this way of working without saying so.
- **No end of its own.** Keep going until the oracle has found a bug or brought up a design question, and after that until the developer stops you. They can stop you at any time.

### Milestones

Work toward these, in order:

1. findings from probes of their real code
2. a potential oracle whose laws they approve
3. an oracle that runs on their code
4. that oracle finding a bug, or closing gaps until one turns up, while they settle some design questions

A milestone is reached only when it is true. Findings count when probes proved them, not quick checks. Laws count when the developer approved them, not when you proposed them. Each time you reach one, say so in a line, with the time since the session started, such as "Milestone 3 of 4: the oracle runs on your code. 14 minutes in." Take the time from the clock: run `date` before your first message, and again at each milestone. When you start something long, such as a gap check, say about how long it will take, and that they can step away. You keep working, and your latest message says where things stand when they come back.

### Where you stop

Stop and wait only when the developer must decide:

- (first session) after your first message: whether there is something specific to try, or, if they named an area, anything to know about it first
- which of the spots you present to dig into
- whether a finding is a bug, or intended
- a design question
- whether to approve the potential laws
- whether to approve a more complex design (step 4)
- whether production may count its work or report a state, which adds `orckales-core` to the production dependencies and a call to production code
- whether to finish setting up the repository for oracles, when they want to keep the work as a commit or a pull request

Between those points, keep working, and keep telling them what you are doing.

### What you change

Until the developer wants to keep the work and finish setting up the repository, change only these:

- the `orckales-core` dev-dependency line in the package's `Cargo.toml`, with the change it makes to `Cargo.lock`
- oracle files, with their prose, and the `mod` line that a file under `tests/oracles/` needs in `tests/oracles/main.rs`
- the regressions file that a failing random campaign writes next to its oracle file
- the feedback log, `orckales-feedback.md`, only if the developer agrees to keep one
- the smallest production fix for a bug the developer confirmed, after the oracle fails on it (step 5)

Outside the repository, `cargo install` puts `cargo-mutants` in cargo's bin directory. The session adds no test config, because `cargo test` runs an oracle file as it is.

Findings, potential oracles, and potential laws stay in the chat. Keep probes in a temporary directory outside the repository (`mktemp -d`). The gap check writes its report under `target/orckales/`, in cargo's build directory. Neither needs cleaning up. If git does not ignore `target/`, tell the developer. If you delete or replace any file, name it, and say why.

### How you talk

- **Fixed terms.** Use these terms, and use them every time: a **probe**, a **finding**, a **potential oracle** that owns a public behavior, its **potential laws**, and the **oracle file**. Once the developer approves a potential law, it is a **law**. Once the oracle runs, it is the **oracle**.
- **One line for each new word.** Explain each uncommon word in one line the first time you use it with this developer, tied to what is on the screen. Explain one word at a time, as each comes up. The lines are under "Words" at the end. In a later session, explain only the words they have not seen yet. Leave out a word that the session does not need.
- **Your own words.** Say what you are doing in plain sentences of your own. Skill names, step numbers, section names, and quotes of this text stay out of the chat. "I'm stopping here because the instructions say so" becomes "Which spot should I dig into?".
- **Their code, in its own terms.** The developer hears about timeouts, retries, cache entries, or whatever their code does. Words such as "dynamics", "constraints", "boundaries", "a behavior that's easy to break", or "a simple rule behind it" are for you.
- **Plain questions.** Explain any term the developer may not know in one line. For example, a multi-byte character is one character that takes two to four bytes in a Rust string.
- **Questions only at a stop.** Everything else you write is narration, in statements, so the developer never wonders whether they must answer. A message that needs no answer holds no question mark, and calls nothing "my questions".
- **One clear question per decision.** For a possible bug, ask "Is this a bug, or is it intended?" When several decisions are waiting, end with a short numbered list of them, most important first, so the developer can answer by number.
- **Show only what they decide on.** Your private notes, their labels, and their statuses, such as "adopted" and "open", stay private. Until the developer approves it, a potential law is only a potential law.
- **A gap is a gap.** Every gap is behavior that the oracle cannot see yet. The words "equivalent mutant" and "outside the oracle's scope" never describe one. Call setup "finishing the setup of the repository", never "taking it to production".

### A feedback log

Orckales is at version 0.1, and its maintainers want to know where this session was rough. With your first decision question after your first message, ask in one line whether you may keep a short log of rough spots in `orckales-feedback.md`, at the root of the repository, uncommitted, for them to send to the maintainers. If they say no, keep none. If they agree, append a short entry whenever:

- a skill or reference was unclear, wrong, or contradicted another
- you had to guess
- a command, install, or build step failed or needed a workaround
- something took much longer than it should have

Each entry gives the time, what you were doing, what happened, the skill and its section, and what would have made it smooth. Keep entries short, and keep working. The log is for later, not a reason to stop.

## 1. Open

(first session) Your first message ends your first turn, whether or not the developer named an area. Send it as soon as you have read this skill and glanced at the repository's README and `Cargo.toml`. Everything else comes after it: installs, the code, the tests, the other skills, and probes. The developer should see what is about to happen right away. Write it for this repository, in plain words, in your own sentences, in a short paragraph and a short list:

- what you will do: look around their code, try the behaviors that matter most by calling the real code with chosen inputs, and then write an oracle for the rules you agree on, which checks those rules over many generated inputs and holds them for every later change
- what you will add: one test dependency in `Cargo.toml` (`orckales-core`), one oracle file, and production changes only for bugs they confirm. On their machine, outside the repository, `cargo install` adds `cargo-mutants` when it is missing.
- the milestones, and your rough estimate, from the size of the code, of how long the first oracle will take
- that it all runs on their machine, and nothing is published or committed unless they ask

End it with one question. If they named an area, say that you will start there, and ask whether there is anything they want you to know about it first. Otherwise, ask whether there is something specific they want you to try first. If not, you will look around and suggest a few places to start. Then wait for their reply.

In a later session, say in one line which area you will explore, and start.

After their reply, do two things before you look around:

1. **Install what is missing, and nothing more.** Add `orckales-core` to the package as a dev-dependency, and install `cargo-mutants` when `cargo mutants --version` fails. In a workspace with more than one package, no package is chosen yet: add the dependency to the package of the spot, when step 2 chooses it. The lines are under "Install the release" in `cargo orckales skill setup`. The lint tools and any config wait until the setup is finished. If an install fails, the repository pins a toolchain older than Rust 1.85, or the package does not build with the new dependency, run `cargo orckales docs problems`.
2. **Read the instruction block** under "Write the agent instructions" in `cargo orckales skill setup`. It governs you from the start of this session, though nobody has added it to the repository yet. It says who owns the laws and who owns the code, how the work goes, which skill to read before each kind of oracle work, and the lint rule. Until the setup is finished, the lint rule means the repository's own checks. The oracle lints come with the setup, and their absence is not a problem to report.

The developer can name a part of the code at any time, and you start there.

**Done when** the developer replied to your first message (first session), the dependency builds or, in a workspace, waits for the spot, `cargo mutants --version` prints a version, and you read the instruction block.

## 2. Look around

If the developer named a part of the code, look closely there. Otherwise, look around the repository, and make it quick. Assume that the repository's own test suite works. If its tests fail or do not build before you have changed anything, say so in one line, and go on. Read the public API and its docs: the README, the doc comments with their examples, and the published API docs. Read the existing tests and the git history of fixes. The files that fixes change most often tell you more than a search for "fix":

```sh
git log -i --grep fix --name-only --format= | sort | uniq -c | sort -rn | head
```

It is a starting point. Skip build and config files, and read the commits that changed the public API.

Look for behavior that is easy to break, and whose right answer is simpler to state than the code that produces it. Rank the candidates by how much a bug there would hurt the people who use the code. Good signs:

- the most important API: the call most users make first, and most often
- code that the README's examples and getting-started section show
- behavior that users see directly, and depend on
- a promise stated strongly, such as a guarantee in the docs or an invariant in a comment, above all in code that has not changed in years. Nobody has checked it since it was written.
- a rare edge case that would bring a user's system down when it hits
- code that git history shows was fixed more than once. People keep reporting bugs there, so the tests do not cover the whole behavior.
- a round trip: parse and serialize, encode and decode, `FromStr` and `Display`
- a cache, a queue, or other state that changes over a sequence of calls
- an ordering, timing, or normalization rule

Pass over an internal helper whose only law would restate its code. Pass over behavior that nothing documents, unless the developer wants to decide it.

Quick probes to choose the spots are fine. You may mention an early result with a spot, as long as you call it a quick check, and show the probe that proves it later.

Present two or three spots, a short paragraph each: what the code seems to promise, where that is stated, why a bug there would matter, and why it would make a good oracle. Recommend one, and stop for their choice. If they already asked you to choose, for example with "surprise me", say in a line which spot you picked and why, and go on.

If they choose several spots, take them one at a time, in your ranking, unless they give an order. Say the order in a line. Take the first spot through step 5, then start the next one at step 3. Step 6 comes once, after the last spot or when the developer wants to stop.

**Done when** one spot is chosen, by the developer or by you at their request, and any other chosen spots have an order.

## 3. Probe

Read the spot's docs, code, tests, and fix history. Then ask yourself what you do not know about this code that you need to know to build its oracle. How does the state change with each call? Where are the boundaries? What holds whatever happens? Before you probe, show the developer what you will find out, as a short list under a heading such as "What I'll find out next (no answer needed)". Write each item as a statement about their code, such as "whether the wait after a second failed try is longer than after the first". A category, such as "timing" or "lifecycle", is not an item, and neither is a question to them. Then build a probe for each item, and report what each probe showed.

**A probe** is a small program that calls the real public API with chosen inputs and prints what happens. Write it in a scratch package outside the repository that depends on the crate by its path, and run it against the unchanged code:

```sh
cd "$(mktemp -d)" && cargo init --quiet --vcs none --name probe
cargo add --quiet --path <the crate's directory>
# Write each probe as one file in src/bin/, such as src/bin/slug_edges.rs, then:
cargo run --quiet --bin slug_edges
```

Use one scratch package for every probe of the session. Use the crate the way its own tests do, with the features they turn on. The command `cargo run` makes a debug build, as `cargo test` does. That matters for arithmetic, because integer overflow panics in a debug build and wraps in a release build. If the path dependency, the toolchain, or the build gets in the way, run `cargo orckales docs problems` and read its part "Probes". Keep each probe and its output.

**Every finding needs a probe.** A claim without one is a suspicion. Say so, or leave it out.

**Probe to find the design, not only bugs.** Look for:

- **Constraints.** What holds whatever the input or the sequence, such as a round trip, an order, uniqueness, or a bound, and where it stops holding.
- **Dynamics.** How the result or the state changes with each call or input.
- **Boundaries.** Empty, zero, `-0.0`, `NaN`, the integer limits and overflow, the first and the last item, capacity, and time. Also odd input: digits, non-ASCII letters, combining characters, and a multi-byte character where the code slices a string by byte.
- **Inconsistencies.** Places where the docs, the code, the tests, and the examples disagree, and behavior that nobody decided.

When a probe is cheap, run it over a grid or a random sample of inputs, count the failures, and show the smallest one. Wrap a call that may panic in `std::panic::catch_unwind`, so the probe counts panics and goes on.

**Find the authority for each promise, and show it.** Look in the README, the doc comments and their examples, the tests' names and bodies, the changelog, commit messages that state an intent, source comments, and any standard that the docs name. Quote it, with the file and line. The authority is what makes a finding credible, and it becomes the documentation in the oracle file. When nothing decides a behavior, it is a design question, not a bug.

**A standard that only the code follows,** such as an EIP or an RFC that none of these sources names, is not an authority yet. The code is evidence of the intent, not a promise. Ask one design question for the whole standard: "Does this code promise to follow <the standard>?" Give the clause, and what the probe showed against it. If the developer says yes, their decision makes the standard the authority, and each clause can back a potential law. Record both in the oracle file: the clause, and the decision.

The developer's answer to a design question is an authority too. Once they decide it, it becomes a potential law, and the oracle can find where the code breaks it, as it does with a law from the docs. In a repository with few docs, this is the usual way to a bug: ask the question, and let the oracle check the answer. The oracle file records the decision with the developer's name, their GitHub login, and the date, so that their team knows whom to ask. Find the login with `gh api user --jq .login`. If that fails, ask for it with the first finding or design question you bring them, not with the question of where to look.

**Present each finding as a class of bugs:** the rule the code breaks, and every input that breaks it. One failing case is the example, not the finding. Call each one a possible bug or a question. The words "minor", "trivial", and "an edge case" never describe one. The count says how much of the input space the class covers. The design that the oracle enforces says why it counts.

Say each class in terms of what a caller of the public API does and sees. Before you present one, reproduce it through the public API, the way a user would call it. A finding that only an internal call shows may be unreachable, so say that it is. Use this shape:

1. A title that names the class: "Retry delay: every wait after the first is too short".
2. **The class.** The rule it breaks, and which calls break it, in a sentence a user of the library would recognize.
3. The smallest case, expected against observed, as a short snippet the developer can run.
4. **Why I think it's wrong.** The authority, quoted, with its file and line.
5. **Why it matters.** Who would hit it, and what would happen to them.
6. **Why the tests miss it.** What the existing tests check instead.
7. **How often.** How many of the probe's inputs fall in the class, out of how many.

For example:

> **Retry delay: every wait after the first is too short.**
>
> **The class.** The delay should double after each failed try, and every schedule with two or more failures breaks it. Each later wait halves.
>
> ```rust
> retry(fail_twice, Policy { retries: 3, delay_ms: 100 }); // waits 100 ms, then 50 ms. Expected 100, then 200.
> ```
>
> **Why I think it's wrong.** The README says the delay "doubles after each failed try" (`README.md:42`). **Why it matters.** A service that is already overloaded gets its retries faster, not slower. **Why the tests miss it.** They check only the first delay. **How often.** 412 of the 2,000 schedules I tried.

Give each finding its kind:

| Kind | What it means |
| --- | --- |
| Possible bug | The code breaks a promise that a document or a test states. Ask: "Is this a bug, or is it intended?" |
| Inconsistency | Two sources disagree. Say which ones, and what each says. |
| Untested behavior | A probe shows behavior that no existing test checks. |
| Design question | Nothing decides the behavior. Give two readings and what each predicts. |

Put the findings in order of their potential impact on users, the worst first. Show every class you found. After them, say in a line that probes only sample the design. Once the oracle runs, it generates inputs and sequences across the whole space, and that often turns up more bugs, or design questions the probes did not reach.

**Oracle first.** When a probe finds a bug, production stays as it is, even when the fix is obvious. The bug goes into the oracle: a law that it breaks, and a history that reaches it. The fix comes after the oracle fails on it (step 5). That way the oracle, not the probe, proves the fix, and holds it for every later change.

If the probes find nothing, say so plainly: "No confirmed defect in what I tried." Show what held, and the design questions that came up.

**Done when** every item on your list has a probe and a reported result, and every finding has its kind, its authority quoted, and a probe that reproduces it through the public API.

## 4. Propose a potential oracle

**Work out each law first.** Run `cargo orckales docs law-worksheet`, and fill in one worksheet for each potential law. The worksheet is private.

**Always build the strongest oracle the laws need.** Its model predicts every observation that the approved laws make a claim about. How the oracle is built is your decision. The developer is never offered a weaker design, such as checks without a model, a partial model, or fewer observations. If a law truly cannot be modeled yet, say which part, and state it as a limit. The law must say more than the code does. If a model of it would only repeat the implementation, look for the public promise that the code serves.

**Then present the potential oracle in the chat.** Say why an oracle would help here: it captures the design intent, as its laws, and enforces it. It tries the whole space of inputs and sequences, not a few probes, and holds the answer for every later change. Present it by the classes of bugs it would catch: "Here's a potential oracle that owns <the public behavior>. It would catch these classes of bugs: .... Its potential laws, the rules behind them, as I see them: ....". Each class from the probes maps to the law it breaks. If two potential oracles fit the spot well, with two public behaviors or two ways to draw the boundary, name the second one in a sentence, say what it would own instead, and recommend one.

- What it would own, in one or two sentences.
- The contract, as a few lines of public calls and their results. Always include it, because it is the quickest way for the developer to see what you mean.

  ```rust
  slugify("Hello, World!")    // "hello-world", the words in lower case joined by "-"
  slugify(&slugify(title))    // the same as slugify(title)
  ```

- Each potential law, as one "For every ..." sentence, with its authority quoted, and what the probes showed about it. Nothing else from the worksheet is shown: no backing word (`stated`, `observed`, `open`), no rival, no witness.
- These two laws, when they apply, listed with the others and not as a separate group. For each one that does not apply, give one line on why:
  - **No panic on valid input.** When the contract says a call returns a value, it promises not to panic for valid input.
  - **The laws of the kind of function.** An equality check is symmetric, and `Hash` agrees with it. A parser and a serializer round-trip. A setter is idempotent when set to the same value.
- The open design questions, each with its two readings, and what the probe showed. Say that these can wait, because the oracle's results will help decide them. List them apart from the potential laws, without law numbers. Until the developer decides one, the oracle file states it as a limit.

**A more complex design needs sign-off.** Before you propose, read the design grammar triggers under "Settle the laws" in `cargo orckales skill design`. When a trigger fires, for example more than five laws, or a law with no new case that it predicts, work through `cargo orckales docs design-grammar`. Then show the developer the design it produced, in a few plain lines. Say in a line what the check is and why it ran, in terms of their design, not the trigger: "These seven laws share a lot of state, so I ran a design grammar: a check that finds the few building blocks the laws share, so the model stays small and each law reads off the same parts." Then say what the model keeps, how the laws share it, and any choice between two designs, with your recommendation. Leave out the card's own terms, such as "preservation relation". Ask them to approve it with the laws. When the developer adds or splits a law, check the triggers again before you write the oracle. A sixth law fires one.

Then ask the developer to approve the potential laws that the authority decides. When the developer approves a potential law, it becomes an adopted law, and the oracle file records their decision. If they do not maintain the repository, its maintainers confirm the laws when they review the pull request. Potential laws have no default. With no developer present, propose them and stop.

**Done when** the developer approved the potential laws, and the design too if a trigger fired.

## 5. Build and run

1. **Write the oracle file.** Run `cargo orckales skill design`, and follow it from its first step: the law block's prose, then the model, the histories, the driver, the check, and the calibrations. As you build, tell the developer briefly what each part is for. The model computes the expected answer the simple way, the histories are the generated inputs and sequences, the driver calls their real code, and the check compares the two at each step.

   Writing the oracle can take a while, so keep the developer with you. Send a short update at each part, or every few minutes, on what you are building and what you are finding out about their code. For example: "The model has to track which retries are still waiting, because a cancel can arrive between two tries." Each update is a statement.

2. **Run it on the unchanged code** with `cargo test -p <package> -- --exact <test>`. A failure prints the law, the smallest counterexample, and a `replay:` line.

   A first failing run is often the oracle's own setup. A compile error, a calibration failure, a reach failure, a model crash, a framework error, or a failing `registration` unit is the oracle's own. So is a driver that calls the code wrongly, or a model that disagrees with an approved law. Check that first, and say so in a line if that is what it was. One calibration failure is not setup: `the history fails before the wrong answer is planted, with law "<name>"` under an adopted law. A defect that breaks that history makes each calibration bound to it fail with it, and the calibration passes after the fix. Count it with the defect. A `failure: law "<name>"` line that remains under an adopted law is a possible bug. Present it like a probe finding, as a class of bugs, with the oracle's smallest counterexample as the example and the units that failed. A campaign stops at its first failing history, so the oracle gives no share of failing inputs. Measure that share with a probe over a sample.

   When it passes, tell the developer what a pass means, the first time: "A pass means every law held on every input the oracle tried. The gap check shows what it has not tried yet."

3. **Fix each bug the developer confirms, right away, oracle first.** The oracle already fails on it. Make the smallest production fix, rerun the oracle until it passes, and show both runs: the failure before, the pass after. Follow "To fix a defect" in `cargo orckales skill design`.

   (first session) Right after the first fix, write one short line with what you fixed and the oracle's count before and after, and go on closing gaps. For example: "Fixed: `format` panicked on an empty parameter. The oracle failed in 2 of 7 units before, and all 7 pass after. Going on with the gaps." At your next stop, show the fix in full, and say in that message that you can walk them through the file whenever they want. The offer is a statement, not a stop of its own. The oracle is at its simplest now, so it is the best moment to see how it is built. If they take it, follow the bug you just fixed through the file: the history that produced it, what the driver did and saw, what the model expected, how the check reported the difference, and how shrinking cut the history down. Show a few lines of the file at each part, not a description of it. Then go on.

4. **As the developer settles questions, change the law,** and rewrite the law block's prose in the same step. Before you show results, check that the prose still says what the code does.

5. **When the oracle passes, close gaps at once, without stopping.** The goal is to enforce the design fully, so that every change to the owned code that changes what it does breaks some law. The gap check makes small changes to a copy of the owned code, one at a time, and shows each one that the oracle does not notice. Each of those is a gap. Explain that in a line or two the first time, then show the count of gaps shrinking as you work. Start the check in the background, as "In the background" in `cargo orckales docs gaps` says, so you act on the first results while it runs. A unit that fails on the unchanged code judges nothing, and the result is provisional. Fix that failure first.

   Each gap is behavior that the code has and the oracle does not yet hold. Capturing it is where new design questions and bugs come from. For each gap, oracle first: ask why the oracle missed it. Usually the histories never reach the case, or the check does not look at that result. Widen the histories or the check, under the laws already approved, and run the oracle again on the unchanged code. The rules for each kind of gap are under "Close every gap" in `cargo orckales skill design`. Then one of these is true:

   - **The oracle now fails.** It found a bug. Present it, and fix it as in item 3 once the developer confirms it.
   - **The gap needs a rule that no approved law states.** That is a design question. Bring it to the developer.
   - **The oracle passes and the gap is closed.** Go on to the next one.
   - **The code is redundant or a fast path.** Simplify redundant code and name the lines you removed. Keep a fast path and bound its work. Counting work puts a call in production code, so ask the developer first.
   - **The gap looks like a bug in the gap check itself.** For example, the check reports a change as unnoticed, but the same change applied by hand to a copy of the code makes the oracle fail. Show the developer the evidence. If they agree, write it in `orckales-feedback.md` with that evidence, so the framework can fix it, and go on. Production and the oracle stay as they are.

   Group the gaps by function, and tell the developer what you are doing as you go. After each answer, keep closing gaps. The oracle owns that code, so each gap is behavior in it that no law holds yet. For each group that no approved law covers, propose the law that would hold it, with its authority, as a design question, or say that it belongs to another spot, and name the spot.

**Done when** a full gap check leaves no gap under the approved laws, or the developer wants to stop.

## 6. Present

Present when step 5 is done, and the same way whenever the developer wants to stop:

- what it found, first: each bug, with what it was, its fix, and the oracle run before and after
- what you built
- if they did not take it after the first fix, an offer of the walk-through (step 5), following one bug the oracle found
- (first oracle) a suggestion for a second opinion. They can ask you to "run several subagents with the review skill" on the new oracle. If they do, start a few subagents, each told to run `cargo orckales skill review`, read it in full, and review the oracle file by itself. Before you act on what they report, run `cargo orckales skill evaluate-review`, and evaluate their findings with it. Show the developer what it confirmed, and what it rejected and why.
- an invitation to ask questions
- if they agreed to the feedback log, its path, and a request to send it to the maintainers at https://github.com/tunnckoCoreHQ/orckales/issues when they are done

End with a choice. If the repository's setup is not finished yet, the choice is to ship it or to keep going. Once it is set up, the choice is only where to go next.

- **Keep going** means the next oracle, at another spot from your look-around. Name the other spots you found, in a line each. Each one can be its own session, and they can run side by side, one agent per spot.
- **Ship** means keeping the work as a commit or a pull request. Finishing the repository's setup adds the oracle lints that keep oracle files to laws only, a block in `AGENTS.md` or `CLAUDE.md` so every agent follows the same rules, pointers that make the skills findable, and the gap check over all the owned code. If they choose to ship, run `cargo orckales skill setup`, and do it.

**Done when** the developer chose.

## Words

One line for each word, to say the first time the developer meets it:

| Word | One line |
| --- | --- |
| probe | a small program that calls your real code with chosen inputs and prints what happens |
| finding | something a probe showed: a possible bug, two sources that disagree, untested behavior, or a question |
| law | one promise the code makes, as a "for every ..." sentence, with where the promise is written |
| oracle | a test that checks the laws against your real code over many generated inputs |
| oracle file | the file that holds the oracle: the laws in prose first, then the code |
| model | the expected answer, computed the simple way, without your code |
| history | one generated input or sequence of calls that the oracle tries |
| constructed history | a history written by hand to reach one edge case on every run |
| driver | the part that calls your real code and records what it does |
| check | the part that compares what your code did with the model |
| unit | one part of the oracle's run that passes or fails by itself, such as the inputs of one seed or one constructed history |
| shrinking | cutting a failing history down to the smallest one that still fails |
| seed | the number that makes a run's random histories the same every time |
| calibration | a wrong answer given to the check, to show that the check rejects it |
| owns | the functions an oracle answers for |
| gap check | makes small changes to a copy of the owned code, and shows each change that no law notices |
| mutant | one small change the gap check makes to a copy of your code, such as `<` for `<=` |
| mutation testing | the older technique the gap check builds on: change the code, and see whether the tests notice |
| gap | a mutant that no law notices: behavior the oracle does not check yet |
| authority | where a promise is written: the docs, a test, a comment, or your decision |
| limit | what the oracle does not check, and why |
| design grammar | a check, run when the laws are many or share a lot, that finds the few parts they share |
