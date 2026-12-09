---
description: The six styles of model, each with an example
---

# Model styles, by example

A model has one of six styles. Take them in this order, and use the first style that can state the law. This document gives one small example of each. The examples use made-up domains. Copy the shape, not the domain.

| Style | Use it when |
| --- | --- |
| 1. A pure function | The observation is a function of the inputs or of the whole history. This is the default. |
| 2. A naive reference structure | Production is a data structure with a simple abstract view. |
| 3. A transition table | The law names the phases of a lifecycle or a protocol. |
| 4. A pure step function | A stateful API answers by what came before, without named phases. |
| 5. Relations between runs | The exact output is hard to compute. |
| 6. An allowed set | The contract leaves a choice open. |

Two rules hold for every style:

- **Each model rule is one sentence of the law.** A reviewer can point from a sentence of `law.statement` to the rule that enforces it, and back.
- **Legality is not the model.** If the grammar needs state to pick legal actions, such as counts, phases, or open handles, keep that state in the grammar, as the `State` of a `ReferenceStateMachine` with its `transitions` and its `preconditions`. Keep the model a pure function from the history to the expected result.

The samples use these imports:

```rust
use orckales_core::proptest::prelude::*;
use orckales_core::serde_json::{Value, json};
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Trace, Verdict, differs,
    oracle_property, violation,
};
```

For the whole library, run `cargo orckales docs api`. For the techniques behind a model, run `cargo orckales docs guide`.

## 1. A pure function of the inputs or the whole history

Use this by default. The expected observation is a formula over the history.

The law is "A page holds the ids of the rows that match the tag, in ascending order, from `offset`, at most `limit` ids."

```rust
#[derive(Clone, Debug)]
struct Row {
    id: u32,
    tag: String,
}

#[derive(Clone, Debug)]
struct PageQuery {
    rows: Vec<Row>,
    tag: String,
    offset: usize,
    limit: usize,
}

fn expected_page(query: &PageQuery) -> Vec<u32> {
    let mut ids: Vec<u32> =
        query.rows.iter().filter(|row| row.tag == query.tag).map(|row| row.id).collect();
    ids.sort_unstable();

    ids.into_iter().skip(query.offset).take(query.limit).collect()
}
```

The model ignores how production finds the rows, such as an index, a cursor, or a cache. A formula like this also forces you to state the edge cases: an `offset` past the end gives an empty page, and a `limit` of 0 gives an empty page.

The function plugs into the oracle as its model. The driver calls production, here a function `page`, and the check compares the two:

```rust
struct PageRows;

impl Oracle for PageRows {
    type History = PageQuery;
    type Expected = Vec<u32>;

    fn model(&self, query: &PageQuery, _trace: &Trace) -> Vec<u32> {
        expected_page(query)
    }

    fn driver(&self, query: &PageQuery, observe: &mut Observer) {
        let rows: Vec<(u32, String)> =
            query.rows.iter().map(|row| (row.id, row.tag.clone())).collect();

        observe.observe("page", page(&rows, &query.tag, query.offset, query.limit));
    }

    fn check(&self, _query: &PageQuery, trace: &Trace, expected: &Vec<u32>) -> Verdict {
        differs("page", "page rows", trace.first("page"), Some(expected))
    }
}
```

The other styles plug in the same way. Their samples show the model only, and what else changes.

## 2. A naive reference structure and an abstraction

Use this for a data structure with a simple abstract view. Keep a plain copy of that view, and compare it with what production shows at each checkpoint.

The law is "A cache of capacity `n` keeps the `n` most recently used keys. A call of `get` returns the stored value of a kept key, and `None` otherwise."

```rust
#[derive(Clone, Debug)]
enum CacheAction {
    Set { key: String, value: u32 },
    Get { key: String },
}

fn expected_reads(capacity: usize, actions: &[CacheAction]) -> Vec<Option<u32>> {
    // The reference: `(key, value)` from the least to the most recently used.
    let mut kept: Vec<(String, u32)> = Vec::new();
    let mut reads = Vec::new();

    for action in actions {
        match action {
            CacheAction::Set { key, value } => {
                kept.retain(|(held, _)| held != key);
                kept.push((key.clone(), *value));
                if kept.len() > capacity {
                    kept.remove(0);
                }
            }
            CacheAction::Get { key } => {
                let position = kept.iter().position(|(held, _)| held == key);
                let used = position.map(|position| kept.remove(position));

                reads.push(used.as_ref().map(|(_, value)| *value));
                kept.extend(used);
            }
        }
    }

    reads
}
```

The history is `(usize, Vec<CacheAction>)`, which holds the capacity and the actions. The driver records only what the contract exposes, which is the result of each `get`, and the check compares the whole list with `differs("get", "keeps the most recently used", trace.at("get"), expected)`. If the contract also promises an iteration order, the driver records the key order at the same checkpoint. That order is the abstraction of production's state.

## 3. A transition table for a lifecycle

Use this when the law names phases. Each rule is one row, with an id and its authority. Reach is the set of rows that fired, so transition coverage is measured, not guessed.

The law is "A connection opens only from `idle`. A failure while connecting returns it to `idle`. Closing is final."

```rust
type Phase = &'static str;

const IDLE: Phase = "idle";
const CONNECTING: Phase = "connecting";
const OPEN: Phase = "open";
const CLOSED: Phase = "closed";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Event {
    Connect,
    Connected,
    Fail,
    Close,
}

struct Rule {
    id: &'static str,
    from: &'static [Phase],
    event: Event,
    to: Phase,
    authority: &'static str,
}

const RULES: [Rule; 4] = [
    Rule { id: "connect", from: &[IDLE], event: Event::Connect, to: CONNECTING, authority: "README, Lifecycle" },
    Rule { id: "connected", from: &[CONNECTING], event: Event::Connected, to: OPEN, authority: "README, Lifecycle" },
    Rule { id: "fail", from: &[CONNECTING], event: Event::Fail, to: IDLE, authority: "README, Lifecycle" },
    Rule { id: "close", from: &[IDLE, CONNECTING, OPEN], event: Event::Close, to: CLOSED, authority: "README, Lifecycle" },
];

struct Owed {
    phases: Vec<Phase>,
    fired: Vec<String>,
}

fn expected_phases(events: &[Event]) -> Owed {
    let mut phase = IDLE;
    let mut owed = Owed { phases: Vec::new(), fired: Vec::new() };

    for event in events {
        let rule = RULES.iter().find(|rule| rule.event == *event && rule.from.contains(&phase));
        // No rule means that the event has no effect in this phase.
        if let Some(rule) = rule {
            phase = rule.to;
            owed.fired.push(rule.id.to_string());
        }
        owed.phases.push(phase);
    }

    owed
}
```

The oracle has `type Expected = Owed`. The driver records the phase of production after each event, under the same names, and the check compares the lists. The method `reached` returns the rows that fired, so each rule id is a state:

```rust
fn check(&self, _events: &Vec<Event>, trace: &Trace, owed: &Owed) -> Verdict {
    differs("phase", "lifecycle", trace.at("phase"), &owed.phases)
}

fn reached(&self, _events: &Vec<Event>, _trace: &Trace, owed: &Owed) -> Vec<String> {
    owed.fired.clone()
}
```

Every state that `reached` returns must be declared with `.state(...)` or counted with `.measured(...)`, and a constructed history must enter each declared one:

```rust
histories: Histories::generated(events())
    .fixed_seeds(&[1])
    .state("connect")
    .state("connected")
    .state("fail")
    .measured("close")
    .constructed("a connection that opens", &["connect", "connected"], |base| {
        after(&[Event::Connect, Event::Connected], base)
    })
    .constructed("a connection that fails", &["connect", "fail"], |base| {
        after(&[Event::Connect, Event::Fail], base)
    }),
```

Here `events()` is the strategy of the event lists, and `after(prefix, base)` returns the events of `prefix` followed by the events of `base`. A rule that never fires shows a missing history, or a rule that the law does not need.

A table costs more lines than a formula. Use it when the phases are part of the contract, or when you need to show which transitions the histories cover. A table may also call a formula for one rule, such as a timeout guard.

## 4. A pure step function

Use this for a stateful API whose answers depend on what came before, without named phases. The step function handles every legal action.

The law is "A withdrawal succeeds only when it does not exceed the balance. A deposit always succeeds. Each call returns the new balance, or `None` for a rejected withdrawal."

```rust
#[derive(Clone, Copy, Debug)]
enum AccountAction {
    Deposit(u64),
    Withdraw(u64),
}

/// The new balance, and what the call returns: the new balance, or `None`
/// for a rejected withdrawal.
fn step(balance: u64, action: AccountAction) -> (u64, Option<u64>) {
    match action {
        AccountAction::Deposit(amount) => (balance + amount, Some(balance + amount)),
        AccountAction::Withdraw(amount) if amount <= balance => {
            (balance - amount, Some(balance - amount))
        }
        AccountAction::Withdraw(_) => (balance, None),
    }
}

fn expected_results(actions: &[AccountAction]) -> Vec<Option<u64>> {
    let mut balance = 0;

    actions
        .iter()
        .map(|action| {
            let (next, expected) = step(balance, *action);
            balance = next;
            expected
        })
        .collect()
}
```

There is one `match` on the kind of action. A rejected withdrawal is an expected result, not an illegal history, so the grammar generates it.

The sum `balance + amount` can pass `u64::MAX`. A model that panics is a model crash, not a verdict. Either the grammar keeps the amounts small and `limits` says so, or the law decides what an overflow owes and the model predicts it.

## 5. Relations between runs

Use this when the exact output is hard to compute. State a relation that must hold between two runs, or between a run and its inverse.

The law is "`parse(serialize(entry))` equals `entry` for every entry in the domain."

```rust
#[derive(Clone, Debug)]
struct Entry {
    name: String,
    tags: Vec<String>,
}

struct RoundTrip;

impl Oracle for RoundTrip {
    type History = Entry;
    type Expected = Value;

    fn model(&self, entry: &Entry, _trace: &Trace) -> Value {
        json!({ "name": entry.name, "tags": entry.tags })
    }

    fn driver(&self, entry: &Entry, observe: &mut Observer) {
        let back = parse(&serialize(&entry.name, &entry.tags));

        observe.observe("round trip", json!({ "name": back.name, "tags": back.tags }));
    }

    fn check(&self, _entry: &Entry, trace: &Trace, expected: &Value) -> Verdict {
        differs("round trip", "round trip", trace.first("round trip"), Some(expected))
    }
}
```

The driver records the value that came back, as data, and the check compares it with the value that went in. Compare the structure, element by element. A comparison of the joined tags would accept `[""]` for `[]`, which loses information.

A relation can hold for a useless implementation. A `serialize` that returns `""` and a `parse` that returns a fixed value satisfy many symmetries. So each relation needs a calibration that shows it can fail. A good one here is a trace whose tags lost an empty string:

```rust
.calibrate_trace("an empty tag lost", "round trip", HistoryRef::Fixed("one empty tag"), |trace, entry| {
    trace.replace("round trip", json!({ "name": entry.name, "tags": [] }))
})
```

The fixed history `one empty tag` is `Entry { name: "a".to_string(), tags: vec![String::new()] }`. Another good one is a trace in which one tag became two.

Two other useful relations are that an incremental result equals a recompute from the start, and that the order of independent updates does not change the final state.

## 6. An allowed set of outcomes

Use this when the contract leaves a choice open. Predict every allowed outcome, cite the clause for each, and accept any member.

The law is "After `save`, the store notifies `written` and `indexed`, in either order (README, Events: the two listeners are independent)."

```rust
fn allowed_notices() -> Vec<Vec<&'static str>> {
    vec![vec!["written", "indexed"], vec!["indexed", "written"]]
}

struct SaveNotices;

impl Oracle for SaveNotices {
    type History = u32;
    type Expected = Vec<Vec<&'static str>>;

    fn model(&self, _value: &u32, _trace: &Trace) -> Vec<Vec<&'static str>> {
        allowed_notices()
    }

    fn driver(&self, value: &u32, observe: &mut Observer) {
        let mut store = Store::new();
        store.save(*value);
        for notice in &store.notices {
            observe.observe("notice", notice);
        }
    }

    fn check(&self, _value: &u32, trace: &Trace, allowed: &Vec<Vec<&'static str>>) -> Verdict {
        let observed = json!(trace.at("notice"));
        if allowed.iter().any(|order| json!(order) == observed) {
            return Verdict::Pass;
        }

        violation("notice", "notifies both", "the notices are not in an allowed order")
    }
}
```

The check accepts any member of the set, and it reports a violation with `violation`, because `differs` compares with one exact value.

Never pick the order that production happens to use. That would reject a valid implementation. A mutant that only switches production to the other allowed order survives a sound oracle, and the gap check reports it as `not-judged`, because an observation changed and the check accepted it. The law already answers the question, so report the mutant as an allowed alternative, with its id, the clause, and the history. Keep the law as it is. The gap check has no class for an allowed alternative, so the gap stays in its report.

## Mixing styles

Mix styles when one law has parts of different shapes. For example, a lifecycle table can call a formula for its timeout rule:

```rust
/// The guard of one rule, as a formula in place of more rows.
fn retires_now(unheld_since: u64, now: u64, gc_time: u64) -> bool {
    now > unheld_since + gc_time
}
```

The formula states the timing rule in one line. The table keeps the phases and makes each transition a row.
