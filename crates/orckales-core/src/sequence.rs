use std::cell::RefCell;
use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use proptest::collection::SizeRange;
use proptest::strategy::{BoxedStrategy, Strategy};
use proptest_state_machine::ReferenceStateMachine;

thread_local! {
    /// The broken precondition of the sequence that this thread refused last.
    static REFUSED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// A legal call sequence: an initial state and the transitions after it. The
/// reference state machine `M` decides legality, so every generated and
/// every shrunk sequence stays legal.
pub struct Sequence<M: ReferenceStateMachine> {
    initial: M::State,
    transitions: Vec<M::Transition>,
    seen: Option<Arc<AtomicUsize>>,
    /// The precondition of `M` that a sequence written by hand breaks.
    broken: Option<String>,
}

impl<M: ReferenceStateMachine> Sequence<M> {
    /// A sequence written by hand, for a constructed or a fixed history. It
    /// owes the preconditions of `M`, as a generated sequence does. When it
    /// breaks one, no model and no driver can read it: the read panics, and
    /// the runtime fails the history with a framework error.
    pub fn new(initial: M::State, transitions: Vec<M::Transition>) -> Self {
        let broken = broken_precondition::<M>(&initial, &transitions);

        Self {
            initial,
            transitions,
            seen: None,
            broken,
        }
    }

    pub fn initial(&self) -> &M::State {
        self.refuse_broken();

        &self.initial
    }

    /// The transitions, for a model.
    pub fn transitions(&self) -> &[M::Transition] {
        self.refuse_broken();

        &self.transitions
    }

    /// The transitions, for a driver: each one counts as applied when the
    /// iterator yields it, so shrinking first drops the ones that never ran.
    pub fn steps(&self) -> impl Iterator<Item = &M::Transition> + '_ {
        self.refuse_broken();

        self.transitions.iter().inspect(|_| {
            if let Some(seen) = &self.seen {
                seen.fetch_add(1, Ordering::SeqCst);
            }
        })
    }

    /// Keeps a call that `M` forbids away from the reader. The panic
    /// stops the reader, and the note tells the runtime why, also when the
    /// reader catches the panic.
    fn refuse_broken(&self) {
        let Some(broken) = &self.broken else {
            return;
        };

        REFUSED.with(|refused| *refused.borrow_mut() = Some(broken.clone()));
        panic!("{broken}");
    }
}

impl<M: ReferenceStateMachine> Clone for Sequence<M> {
    fn clone(&self) -> Self {
        Self {
            initial: self.initial.clone(),
            transitions: self.transitions.clone(),
            seen: self.seen.clone(),
            broken: self.broken.clone(),
        }
    }
}

impl<M: ReferenceStateMachine> fmt::Debug for Sequence<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Sequence")
            .field("initial", &self.initial)
            .field("transitions", &self.transitions)
            .finish()
    }
}

/// The history grammar of the legal call sequences of `M`, of `size`
/// transitions. Sequential only.
pub fn sequences<M: ReferenceStateMachine>(
    size: impl Into<SizeRange>,
) -> BoxedStrategy<Sequence<M>> {
    M::sequential_strategy(size)
        .prop_map(|(initial, transitions, seen)| Sequence {
            initial,
            transitions,
            seen,
            broken: None,
        })
        .boxed()
}

/// The broken precondition of the sequence that this thread refused since
/// the last call, if it refused one.
pub(crate) fn take_refused() -> Option<String> {
    REFUSED.with(|refused| refused.borrow_mut().take())
}

/// The first transition that is not legal in the state the earlier ones
/// lead to, in words.
fn broken_precondition<M: ReferenceStateMachine>(
    initial: &M::State,
    transitions: &[M::Transition],
) -> Option<String> {
    let mut state = initial.clone();
    for (position, transition) in transitions.iter().enumerate() {
        if !M::preconditions(&state, transition) {
            return Some(format!(
                "a sequence written by hand breaks a precondition of its history grammar: transition {} of {}, {transition:?}, is not legal in the state {state:?}",
                position + 1,
                transitions.len()
            ));
        }

        state = M::apply(state, transition);
    }

    None
}
