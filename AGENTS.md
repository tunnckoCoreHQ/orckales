# Agents

This repo is part of the tunnckoCoreHQ T3 Code project, the `~/github/tunnckoCoreHQ` folder. Agents launch from that folder, which loads the org skills from the `skills` repo and the root `AGENTS.md`. This repo has no skills folder of its own.

Orckales is an oracle testing toolkit for Rust: the library `orckales-core`, the cargo subcommand `cargo orckales` from `orckales-cli`, and the dylint library `orckales_lints`.

## Read first

- `docs/index.md` lists the docs. Read `docs/overview.md`, then the doc that covers your change.
- `GLOSSARY.md` owns the terms. Use them as written.
- `docs/adr/` holds the decisions. Read the ADR before you change what it decided.

## Checks

Run all of these before you report a change as done. CI runs the same commands.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -p orckales-cli -- orckales gaps -p orckales-demo --deny-gaps
cargo publish --workspace --dry-run
```

`cargo test` needs `cargo-mutants` 27.1.0 and `cargo-llvm-cov` 0.9.4 on the path. `docs/development.md` has the commands for the lints, which need a nightly toolchain and dylint.

## Rules of this repo

- The skills in `crates/orckales-cli/skills` and the documents in `crates/orckales-cli/references` are the product's documents for users and their agents. A change to a flag, an output line, a class, or a public type updates them in the same commit.
- The example in `examples/demo` has no gap, and CI fails when it gets one. A change to the runtime or to the gap check keeps it at zero gaps.
- The fixture in `crates/orckales-cli/tests/fixtures/weak` is weak on purpose. Do not strengthen its oracles.
- A change to `orckales-core` or `orckales-cli` that users see adds a changeset: `sampo add`, or a file in `.sampo/changesets/`. `docs/development.md` covers the release.
