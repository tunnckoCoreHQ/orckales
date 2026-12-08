use std::num::NonZeroUsize;

use orckales_core::proptest::prelude::*;
use orckales_core::proptest_state_machine::ReferenceStateMachine;
use orckales_core::serde_json::{Value, json};
use orckales_core::{
    Histories, HistoryRef, Law, Observer, Oracle, Property, Sequence, Trace, Verdict, differs,
    oracle_property, sequences,
};
use orckales_demo::memo::Memo;

const HIT: &str = "hit";
const EVICTION: &str = "eviction";
const RELOAD: &str = "reload after eviction";
const FORGOTTEN: &str = "forgot a remembered key";

#[derive(Clone, Debug)]
enum Call {
    Get(u8),
    Forget(u8),
}

/// The grammar of the calls. The state holds the capacity and the keys that
/// were used, so that later calls use them again.
#[derive(Clone, Debug)]
struct Calls {
    capacity: usize,
    used: Vec<u8>,
}

impl Calls {
    fn of_capacity(capacity: usize) -> Self {
        Self {
            capacity,
            used: Vec::new(),
        }
    }
}

impl ReferenceStateMachine for Calls {
    type State = Calls;
    type Transition = Call;

    fn init_state() -> BoxedStrategy<Calls> {
        (1usize..4).prop_map(Calls::of_capacity).boxed()
    }

    fn transitions(state: &Calls) -> BoxedStrategy<Call> {
        let any_key = 0u8..8;
        if state.used.is_empty() {
            return any_key.prop_map(Call::Get).boxed();
        }

        let used_key = prop::sample::select(state.used.clone());
        prop_oneof![
            3 => any_key.prop_map(Call::Get),
            2 => used_key.clone().prop_map(Call::Get),
            1 => used_key.prop_map(Call::Forget),
        ]
        .boxed()
    }

    fn apply(mut state: Calls, call: &Call) -> Calls {
        if let Call::Get(key) = call
            && !state.used.contains(key)
        {
            state.used.push(*key);
        }

        state
    }
}

/// What the contract owes for each call, and the states the calls entered.
struct Owed {
    calls: Vec<Value>,
    lengths: Vec<Value>,
    states: Vec<String>,
}

struct MemoRemembers;

impl Oracle for MemoRemembers {
    type History = Sequence<Calls>;
    type Expected = Owed;

    /// A list of `(key, load number)` in order of use, searched in full for
    /// each call.
    fn model(&self, history: &Self::History, _trace: &Trace) -> Owed {
        let capacity = history.initial().capacity;
        let mut remembered: Vec<(u8, u64)> = Vec::new();
        let mut evicted: Vec<u8> = Vec::new();
        let mut loads = 0;
        let mut owed = Owed {
            calls: Vec::new(),
            lengths: Vec::new(),
            states: Vec::new(),
        };

        for call in history.transitions() {
            match call {
                Call::Get(key) => {
                    let position = remembered.iter().position(|(held, _)| held == key);
                    let load = match position {
                        Some(position) => {
                            owed.states.push(HIT.to_string());
                            remembered.remove(position).1
                        }
                        None => {
                            loads += 1;
                            if evicted.contains(key) {
                                owed.states.push(RELOAD.to_string());
                            }
                            if remembered.len() == capacity {
                                owed.states.push(EVICTION.to_string());
                                evicted.push(remembered.remove(0).0);
                            }
                            loads
                        }
                    };

                    remembered.push((*key, load));
                    owed.calls
                        .push(json!({ "value": [key, load], "loaded": position.is_none() }));
                }
                Call::Forget(key) => {
                    let position = remembered.iter().position(|(held, _)| held == key);
                    if let Some(position) = position {
                        owed.states.push(FORGOTTEN.to_string());
                        remembered.remove(position);
                    }

                    owed.calls.push(json!({ "forgot": position.is_some() }));
                }
            }

            owed.lengths
                .push(json!({ "length": remembered.len(), "empty": remembered.is_empty() }));
        }

        owed
    }

    fn driver(&self, history: &Self::History, observe: &mut Observer) {
        let capacity = NonZeroUsize::new(history.initial().capacity).expect("a capacity above 0");
        let mut memo: Memo<u8, (u8, u64)> = Memo::new(capacity);
        let mut loads = 0;

        for call in history.steps() {
            match call {
                Call::Get(key) => {
                    let mut loaded = false;
                    let value = memo.get(*key, |key| {
                        loads += 1;
                        loaded = true;
                        (*key, loads)
                    });

                    observe.observe("call", json!({ "value": value, "loaded": loaded }));
                }
                Call::Forget(key) => {
                    observe.observe("call", json!({ "forgot": memo.forget(key) }));
                }
            }

            observe.observe(
                "length",
                json!({ "length": memo.len(), "empty": memo.is_empty() }),
            );
        }
    }

    fn check(&self, _history: &Self::History, trace: &Trace, owed: &Owed) -> Verdict {
        differs("call", "remembers", trace.at("call"), &owed.calls)
            .and(|| differs("length", "capacity", trace.at("length"), &owed.lengths))
    }

    fn reached(&self, _history: &Self::History, _trace: &Trace, owed: &Owed) -> Vec<String> {
        owed.states.clone()
    }
}

/// The calls of `base`, then `calls`, on a memo of capacity `capacity`.
fn after(base: &Sequence<Calls>, capacity: usize, calls: &[Call]) -> Sequence<Calls> {
    let mut transitions = base.transitions().to_vec();
    transitions.extend_from_slice(calls);

    Sequence::new(Calls::of_capacity(capacity), transitions)
}

oracle_property!(
    memo_remembers,
    Property {
        id: "memo-remembers",
        law: Law {
            statement: "get(key) returns the value of the last load of key and loads only a key that is not remembered; the memo remembers the keys used most recently, up to its capacity",
            authority: "the doc comments of `Memo` in examples/demo/src/memo.rs",
            limits: "keys 0 to 7 and three more, capacities 1 to 3, at most 20 generated calls; one thread",
        },
        owns: &["src/memo.rs"],
        oracle: MemoRemembers,
        histories: Histories::generated(sequences::<Calls>(1..20))
            .fixed_seeds(&[1, 2])
            .state(HIT)
            .state(EVICTION)
            .state(RELOAD)
            .state(FORGOTTEN)
            .constructed("the same key twice", &[HIT], |base| {
                after(base, 3, &[Call::Get(100), Call::Get(100)])
            })
            .constructed("a key that a later key evicts", &[EVICTION, RELOAD], |base| {
                after(base, 1, &[Call::Get(100), Call::Get(101), Call::Get(100)])
            })
            .constructed("a used key outlives an unused one", &[HIT, EVICTION, RELOAD], |base| {
                let calls = [
                    Call::Get(100),
                    Call::Get(101),
                    Call::Get(100),
                    Call::Get(102),
                    Call::Get(100),
                    Call::Get(101),
                ];

                after(base, 2, &calls)
            })
            .constructed("a forgotten key", &[FORGOTTEN], |base| {
                after(base, 2, &[Call::Get(100), Call::Forget(100), Call::Get(100)])
            }),
        work: None,
    }
    .calibrate_trace(
        "a load that the memo did not need",
        "remembers",
        HistoryRef::Constructed("the same key twice"),
        |trace, _| {
            let mut observations = trace.observations().to_vec();
            let last_call =
                observations.iter_mut().rfind(|observation| observation.checkpoint == "call")?;
            last_call.value["loaded"] = json!(true);

            Some(Trace::new(observations))
        },
    )
    .calibrate_trace(
        "one key more than the capacity",
        "capacity",
        HistoryRef::Constructed("a key that a later key evicts"),
        |trace, history| {
            let mut observations = trace.observations().to_vec();
            let last_length =
                observations.iter_mut().rfind(|observation| observation.checkpoint == "length")?;
            last_length.value = json!({ "length": history.initial().capacity + 1, "empty": false });

            Some(Trace::new(observations))
        },
    )
);
