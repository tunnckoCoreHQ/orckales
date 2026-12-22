# Agents

This repo is part of the tunnckoCoreHQ T3 Code project, the `~/github/tunnckoCoreHQ` folder. Agents launch from that folder, which loads the org skills from the `skills` repo and the root `AGENTS.md`. The folder `skills` of this repo is a link to `docs/skills`, the skills of the product for users of Orckales.

Orckales is an oracle testing toolkit for Rust: the library `orckales-core`, the cargo subcommand `cargo orckales` from `orckales-cli`, and the dylint library `orckales_lints`.

## Read first

- The page `lat.md/lat.md` lists the pages of the knowledge base. Read `lat.md/overview.md`, then the page that covers your change.
- The glossary `GLOSSARY.md` owns the terms. Use them as written.
- The folder `lat.md/adr/` holds the decisions. Read the ADR before you change what it decided.

## Checks

Run all of these before you report a change as done. CI runs the same commands.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -p orckales-cli -- orckales gaps -p orckales-demo --deny-gaps
cargo publish --workspace --dry-run
```

The command `cargo test` needs `cargo-mutants` 27.1.0 and `cargo-llvm-cov` 0.9.4 on the path. The page `lat.md/development.md` has the commands for the lints, which need a nightly toolchain and dylint.

A change to `lat.md`, `docs`, or `site` also runs these commands in the folder `site`. They need Node and pnpm.

```sh
pnpm install
pnpm lat
pnpm build
```

## Rules of this repo

- The folder `docs` holds the product's documents for users and their agents: the guide, the reference documents in `docs/reference`, and the skills in `docs/skills`. The binary embeds the skills and the reference documents, and the site publishes the whole folder. A change to a flag, an output line, a class, or a public type updates them in the same commit.
- The folder `lat.md` is the knowledge base of this repo, in the format of lat.md. A change to the behavior, the architecture, or a decision updates it in the same commit. The command `pnpm lat` runs `lat-core check`, which must pass.
- The example in `examples/demo` has no gap, and CI fails when it gets one. A change to the runtime or to the gap check keeps it at zero gaps.
- The fixture in `crates/orckales-cli/tests/fixtures/weak` is weak on purpose. Do not strengthen its oracles.
- A pull request that changes what a user gets adds a changeset: one file in `.sampo/changesets/` that names every published crate. The section "Release" of `lat.md/development.md` gives the format and says how a release happens.
- Never merge the release pull request from `release/master`, because its merge publishes to crates.io and deploys the site. CI approves it, and only the user merges it.
