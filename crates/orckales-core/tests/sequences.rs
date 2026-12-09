//! Call sequences as histories: shrinking, a mutant run, and the
//! preconditions that a sequence written by hand owes.

#![cfg(feature = "oracle")]

mod support;

use orckales_core::evidence::Outcome;
use orckales_core::proptest::prelude::*;
use orckales_core::proptest_state_machine::ReferenceStateMachine;
use orckales_core::{
    Calibrated, Histories, HistoryRef, Law, Observer, Oracle, Property, Sequence, Trace, Verdict,
    differs, sequences,
};

use support::{baseline_file, failed, hosted, mutant_units, unit, units};

struct StackCalls;

#[derive(Clone, Debug, PartialEq)]
enum Call {
    Push(u8),
    Pop,
}

impl ReferenceStateMachine for StackCalls {
    type State = usize;
    type Transition = Call;

    fn init_state() -> BoxedStrategy<usize> {
        Just(0).boxed()
    }

    fn transitions(depth: &usize) -> BoxedStrategy<Call> {
        if *depth == 0 {
            return any::<u8>().prop_map(Call::Push).boxed();
        }

        prop_oneof![any::<u8>().prop_map(Call::Push), Just(Call::Pop)].boxed()
    }

    fn apply(depth: usize, call: &Call) -> usize {
        match call {
            Call::Push(_) => depth + 1,
            Call::Pop => depth - 1,
        }
    }

    fn preconditions(depth: &usize, call: &Call) -> bool {
        *call != Call::Pop || *depth > 0
    }
}

struct StackOrder {
    broken: bool,
}

impl Oracle for StackOrder {
    type History = Sequence<StackCalls>;
    type Expected = Vec<u8>;

    fn model(&self, history: &Self::History, _trace: &Trace) -> Vec<u8> {
        let mut stack = Vec::new();
        let mut popped = Vec::new();
        for call in history.transitions() {
            match call {
                Call::Push(number) => stack.push(*number),
                Call::Pop => popped.extend(stack.pop()),
            }
        }

        popped
    }

    fn driver(&self, history: &Self::History, observe: &mut Observer) {
        let mut stack: Vec<u8> = Vec::new();
        for call in history.steps() {
            match call {
                Call::Push(number) => stack.push(*number),
                Call::Pop if self.broken && stack.len() >= 3 => {
                    observe.observe("pop", stack.remove(0));
                }
                Call::Pop => observe.observe("pop", stack.pop()),
            }
        }
    }

    fn check(&self, _history: &Self::History, trace: &Trace, expected: &Vec<u8>) -> Verdict {
        differs("pop", "last in, first out", trace.at("pop"), expected)
    }
}

fn stack_histories() -> Histories<Sequence<StackCalls>> {
    Histories::generated(sequences::<StackCalls>(1..20))
        .fixed_seeds(&[1])
        .fixed(
            "push then pop",
            Sequence::new(0, vec![Call::Push(4), Call::Pop]),
            &[],
        )
}

fn stack_order(broken: bool, histories: Histories<Sequence<StackCalls>>) -> Calibrated<StackOrder> {
    Property {
        id: "stack-order",
        law: Law {
            statement: "pop returns the number pushed last",
            authority: "the test suite of orckales-core",
            limits: "sequences of at most 20 calls",
        },
        owns: &["src/stack.rs#Stack"],
        oracle: StackOrder { broken },
        histories,
        work: None,
    }
    .calibrate_trace(
        "another number",
        "last in, first out",
        HistoryRef::Fixed("push then pop"),
        |trace, history| trace.replace("pop", history.transitions().len()),
    )
}

hosted!(stack, stack_order(false, stack_histories()));
hosted!(broken_stack, stack_order(true, stack_histories()));

#[test]
fn a_call_sequence_shrinks_to_the_shortest_legal_failure() {
    let correct = units("stack", &[]);
    assert!(failed(&correct).is_empty(), "{:?}", failed(&correct));

    let broken = units("broken_stack", &[]);
    let campaign = unit(&broken, "fixed seed 1");

    assert_eq!(campaign.outcome.law(), Some("last in, first out"));

    let history = campaign.history.as_deref().unwrap();
    assert_eq!(history.matches("Push").count(), 3, "{history}");
    assert_eq!(history.matches("Pop").count(), 1, "{history}");
}

#[test]
fn a_mutant_run_over_a_failing_call_sequence_reports_the_law() {
    let directory = tempfile::tempdir().unwrap();
    let baseline = baseline_file(&directory, "stack");

    let broken = mutant_units("broken_stack", &baseline);

    for campaign in ["fixed seed 1", "random seed"] {
        let campaign = unit(&broken, campaign);
        assert_eq!(
            campaign.outcome.law(),
            Some("last in, first out"),
            "{campaign:?}"
        );
    }
}

hosted!(
    stack_with_forbidden_calls,
    stack_order(
        false,
        stack_histories()
            .constructed("pop first", &[], |_| Sequence::new(0, vec![Call::Pop]))
            .fixed(
                "pop twice",
                Sequence::new(0, vec![Call::Push(4), Call::Pop, Call::Pop]),
                &[],
            ),
    )
);

#[test]
fn a_sequence_written_by_hand_owes_the_preconditions_of_its_grammar() {
    let units = units("stack_with_forbidden_calls", &[]);
    let failed = failed(&units);

    // The forbidden call reaches neither the driver nor the model, so no law
    // judges it, and the legal history after it still passes.
    let names: Vec<&str> = failed.iter().map(|unit| unit.unit.as_str()).collect();
    assert_eq!(names, ["constructed: pop first", "fixed: pop twice"]);
    assert!(failed.iter().all(|unit| unit.outcome == Outcome::Framework));
    assert!(
        failed[1]
            .detail
            .as_deref()
            .unwrap()
            .contains("transition 3 of 3, Pop, is not legal in the state 0"),
        "{:?}",
        failed[1].detail
    );
}
