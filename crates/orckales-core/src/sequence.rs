use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use proptest::collection::SizeRange;
use proptest::strategy::{BoxedStrategy, Strategy};
use proptest_state_machine::ReferenceStateMachine;

/// A legal call sequence: an initial state and the transitions after it. The
/// reference state machine `M` decides legality, so every generated and
/// every shrunk sequence stays legal.
pub struct Sequence<M: ReferenceStateMachine> {
    initial: M::State,
    transitions: Vec<M::Transition>,
    seen: Option<Arc<AtomicUsize>>,
}

impl<M: ReferenceStateMachine> Sequence<M> {
    /// A sequence written by hand, for a constructed or a fixed history.
    pub fn new(initial: M::State, transitions: Vec<M::Transition>) -> Self {
        Self {
            initial,
            transitions,
            seen: None,
        }
    }

    pub fn initial(&self) -> &M::State {
        &self.initial
    }

    /// The transitions, for a model.
    pub fn transitions(&self) -> &[M::Transition] {
        &self.transitions
    }

    /// The transitions, for a driver: each one counts as applied when the
    /// iterator yields it, so shrinking first drops the ones that never ran.
    pub fn steps(&self) -> impl Iterator<Item = &M::Transition> + '_ {
        self.transitions.iter().inspect(|_| {
            if let Some(seen) = &self.seen {
                seen.fetch_add(1, Ordering::SeqCst);
            }
        })
    }
}

impl<M: ReferenceStateMachine> Clone for Sequence<M> {
    fn clone(&self) -> Self {
        Self {
            initial: self.initial.clone(),
            transitions: self.transitions.clone(),
            seen: self.seen.clone(),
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
        })
        .boxed()
}
