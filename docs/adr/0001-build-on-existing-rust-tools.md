# Build on existing Rust tools

Orckales generates and shrinks histories with proptest, generates call sequences with proptest-state-machine, makes and runs mutants with cargo-mutants, and loads its lints with dylint. It adds only what those tools lack: the law record, calibration, reach, ownership, the law that rejected each mutant, and the work bound. We chose this over our own engines because each of the four is maintained and known to Rust users, and a second generator or mutation engine would be the largest and least useful part of the code.

## Consequences

- Call sequences are sequential only, because proptest-state-machine has no parallel mode.
- The gap check needs the `cargo-mutants` binary, and it reads its JSON files. CI pins its version.
- The lints need a nightly toolchain, so `crates/orckales-lints` is outside the workspace.
