# Only a law verdict that replays kills a mutant

The gap check counts a mutant as killed only when a check reported a violation of a named law, in a unit that runs the same histories in every `cargo test`. Every other failure is a gap.

cargo-mutants counts a mutant as caught when any test fails. In the gap check, a unit runs the same histories in every `cargo test` when it has a fixed seed, a constructed history, a fixed history, or an enumerated history. A panic, a reach failure, a timeout, and a verdict in the random campaign alone are gaps, each with its own class. We chose this because a panic does not say which promise broke, and a random campaign does not find the same counterexample with the next seed.

## Consequences

The rule changes how the runs compare and what a result means.

- The baseline and every mutant run with one seed, so their units compare one to one.
- A suite can fail every mutant in cargo-mutants and still have gaps in Orckales.
