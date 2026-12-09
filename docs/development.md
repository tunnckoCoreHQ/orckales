---
updated: 2026-12-09
---

# Development

> Last updated: 2026-12-09

This file covers the tools a contributor needs, the commands that CI runs, and how to make a release.

## Prerequisites

| Tool | Needed for | Install |
| --- | --- | --- |
| rustup | Every build. `rust-toolchain.toml` picks the toolchain. | https://rustup.rs |
| cargo-mutants 27.1.0 | `cargo test`, because `crates/orckales-cli/tests/gaps.rs` runs the gap check. | `cargo install --locked cargo-mutants@27.1.0` |
| cargo-llvm-cov 0.9.4 | `cargo test`, because `crates/orckales-cli/tests/gaps.rs` asserts the class `unreached`, which the gap check gives only with coverage. | `cargo install --locked cargo-llvm-cov@0.9.4` |
| llvm-tools-preview | cargo-llvm-cov. It is a rustup component, and `rust-toolchain.toml` lists it. | `rustup component add llvm-tools-preview` |
| cargo-dylint and dylint-link 6.4.0 | The lints only. | `cargo install --locked cargo-dylint@6.4.0 dylint-link@6.4.0` |
| sampo 0.26.0 | Adding a changeset with `sampo add`. A changeset is also a file you can write by hand. | `cargo install --locked sampo@0.26.0` |

The gap check and its tests run on Unix only. They use process groups and signals.

## Testing

| Command | What it checks |
| --- | --- |
| `cargo fmt --check` | The format of the workspace |
| `cargo clippy --all-targets -- -D warnings` | The workspace without warnings |
| `cargo test` | The runtime, the gap check on the weak fixture, the skills, the reference documents, and the oracles of the demo |
| `cargo run -p orckales-cli -- orckales gaps -p orckales-demo --deny-gaps` | The demo has no gap |
| `cargo publish --workspace --dry-run` | The two published crates package and build |
| `cd crates/orckales-lints && cargo test` | The UI tests of the lints, on their nightly toolchain |
| `cargo test -p orckales-cli --test lint -- --ignored` | `cargo orckales lint` rejects the weak fixture and accepts the workspace |

`cargo publish --workspace --dry-run` builds `orckales-cli` against a packaged copy of `orckales-core`. cargo keeps that copy by name and version in two places: unpacked under `registry/src` of its home directory, and compiled under `target`. The version does not change between releases. So after a change to `orckales-core`, cargo builds against the old copy, and the dry run fails with items of `orckales-core` that it cannot find. CI removes both copies before the dry run. Do the same on a machine that ran the dry run before:

```sh
rm -rf "${CARGO_HOME:-$HOME/.cargo}"/registry/src/-*/orckales-*
cargo clean --workspace
```

The tests of `orckales-core` are in `crates/orckales-core/tests`, one file for each public behavior, and they use the public API only. A test that needs the records or a setting of a run declares its property with `hosted!` from `tests/support/mod.rs`. `hosted!` makes a test that `cargo test` ignores, because most of these properties fail on purpose. `records` and `units` in that file run the ignored test alone in a child process of the test binary, with `ORCKALES_EVIDENCE` set and `PROPTEST_RNG_SEED=11`, and they read the evidence lines from its stderr. A test that needs only the failure report calls `run` inside `caught` in its own process.

The weak fixture at `crates/orckales-cli/tests/fixtures/weak` has one weakness for each class of gap that `crates/orckales-cli/tests/gaps.rs` asserts. Its `label_text` property fails on purpose, so `cargo test` inside the fixture fails. The fixture at `crates/orckales-cli/tests/fixtures/outside` reads a file outside its own directory, so it does not build in the copy that cargo-mutants makes, and the gap check must end with an error there. The fixture at `crates/orckales-cli/tests/fixtures/unreached` has two properties that own one function, and no history of either reaches one branch of it. The gap check must give the class `unreached` there, and `not-observed` where a history of one owner reaches the code. Its `mutants` directory has one authored mutant of that branch, which must be `unreached` too.

The fixture at `crates/orckales-cli/tests/fixtures/authored` has the authored mutants of the tests in its `mutants` directory, one for each way an authored mutant can end. The gap check applies them to the source files of the fixture in place, so the tests on that fixture run one at a time, behind the lock `AUTHORED_FIXTURE` in `gaps.rs`. Its `pass-price` property fails on purpose. After `cargo test`, `git status` must show no change in the fixture.

A fixture names `orckales-core` by path in `[dependencies]` only. cargo-mutants 27 does not correct a relative path in `[dev-dependencies]` that leaves the package, and then no mutant builds.

To bless a UI test of the lints, run its test, then copy the `.stage-id.stderr` file that the failure names over `crates/orckales-lints/ui/<name>.stderr`.

## Conventions

- A skill is a Markdown file under `crates/orckales-cli/skills`, listed in `SKILLS` in `crates/orckales-cli/src/skill.rs`. A reference document is a Markdown file under `crates/orckales-cli/references`, listed in `REFERENCES` in `crates/orckales-cli/src/docs.rs`. The tests of those two files check the frontmatter of each skill and the heading of each reference document. The test of `crates/orckales-cli/src/document.rs` checks every `cargo orckales skill <name>` and every `cargo orckales docs <name>` that a document names.
- A lint message must not hold the letters `ui` in a row. The UI test tool replaces them with `$DIR`.
- A change to a `Record` in `crates/orckales-core/src/evidence.rs` raises `PROTOCOL`.
- A test of `orckales-core` goes in the file of `crates/orckales-core/tests` that covers its behavior. It reaches no crate-private item, and no item becomes public for it.
- An output line of the gap check is a variant of `Line` in `crates/orckales-cli/src/gaps/protocol.rs`, and a new kind of line is also a row of the table of output lines in `crates/orckales-cli/references/gaps.md`. The tests of `protocol.rs` check the kinds against that table, and the text of each form of a line.

## Release

[Sampo](https://github.com/bruits/sampo) versions the two published crates, `orckales-core` and `orckales-cli`, as one group: they always have the same version. `.sampo/config.toml` holds the setup. The demo is not published.

1. A PR that changes what users get adds a changeset: run `sampo add`, or write a file in `.sampo/changesets/` that names `cargo/orckales-core` and `cargo/orckales-cli` with `patch`, `minor`, or `major`, and a line for the changelog.
2. When a push to `master` adds a changeset, the job `nightly` publishes both crates as `<version>-nightly.<date>.<count>`, for example `0.1.0-nightly.20261209.27`. `<version>` is the version of the release PR, `<date>` is the UTC date of the commit as `YYYYMMDD`, and `<count>` is the number of commits. The job pushes the tag `v<version>-nightly.<date>.<count>`, which has no GitHub release. Cargo takes a nightly only by its exact version.
3. The job `nightly` then moves the tag `nightly` to the commit of that nightly and replaces the GitHub prerelease "Nightly" on it. The repository has one such prerelease, and it holds the last nightly. Its notes give the install command, the dependency line for `orckales-core`, the commit, and the changelog.
4. On every push to `master`, the job `release` opens or updates the release PR, "chore: release orckales", from the branch `release/master`. That PR sets the version and writes the `CHANGELOG.md` of each crate. Sampo makes the branch again from `master` on each run, with one commit, and pushes it with force. The job then adds a second commit, which updates `orckales-core` in the `Cargo.lock` of each fixture.
5. A merge of the release PR removes the last changesets. The job `release` then publishes both crates to crates.io, pushes the tags `v<version>` and `orckales-core-v<version>`, and creates the GitHub release `orckales v<version>`, marked as the latest.

The stable release and the prerelease "Nightly" have the same four assets: `cargo-orckales-x86_64-unknown-linux-gnu.tar.gz`, `cargo-orckales-aarch64-unknown-linux-gnu.tar.gz`, and the `.crate` file of each crate from `cargo package`. The job `binaries` builds each binary on a sandbox of its own architecture. The job `plan` lets it run only on a push that publishes: one that adds a changeset, or one that removes the last changesets.

`cargo orckales lint` fetches the lints at the tag `v<version>` of its own version, so every published version has that tag.

The crates.io token is the Depot CI secret `CARGO_REGISTRY_TOKEN`, for the branch `master` of this repository only.

## Changes Log

- 2026-12-08: Initial documentation
- 2026-12-08: The reference documents are listed in `docs.rs`, and the test of `document.rs` checks the commands that a document names
- 2026-12-08: Added the `authored` fixture
- 2026-12-09: cargo-llvm-cov and `llvm-tools-preview` are prerequisites of `cargo test`, and the fixture `unreached`
- 2026-12-09: What to remove before the publish dry run after a change to `orckales-core`, and the convention for an output line of the gap check
- 2026-12-09: Releases go through Sampo changesets, a nightly on each merge that adds one, and a release PR
- 2026-12-09: Where the tests of `orckales-core` are, and how one runs a property in a child process
