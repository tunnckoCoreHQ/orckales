# Only a law verdict that replays kills a mutant

cargo-mutants counts a mutant as caught when any test fails. The gap check counts a mutant as killed only when a check reported a violation of a named law in a unit that runs the same histories in every `cargo test`: a fixed seed, a constructed history, a fixed history, or an enumerated history. A panic, a reach failure, a timeout, and a verdict in the random campaign alone are gaps, each with its own class. We chose this because a panic does not say which promise broke, and a random campaign does not find the same counterexample with the next seed.

## Consequences

- The baseline and every mutant run with one seed, so their units compare one to one.
- A suite can fail every mutant in cargo-mutants and still have gaps in Orckales.
