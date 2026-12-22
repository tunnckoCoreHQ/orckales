# Development

This page covers the tools a contributor needs, the commands that CI runs, the conventions of the code and the documents, and how to make a release.

## Prerequisites

The Rust tools build and test the crates. Node and pnpm build the site and check this vault.

| Tool | Needed for | Install |
| --- | --- | --- |
| rustup | Every build. The file [[rust-toolchain.toml]] picks the toolchain. | https://rustup.rs |
| cargo-mutants 27.1.0 | `cargo test`, because [[crates/orckales-cli/tests/gaps.rs]] runs the gap check. | `cargo install --locked cargo-mutants@27.1.0` |
| cargo-llvm-cov 0.9.4 | `cargo test`, because the same tests assert the class `unreached`, which the gap check gives only with coverage. | `cargo install --locked cargo-llvm-cov@0.9.4` |
| llvm-tools-preview | cargo-llvm-cov. It is a rustup component, and `rust-toolchain.toml` lists it. | `rustup component add llvm-tools-preview` |
| cargo-dylint and dylint-link 6.4.0 | The lints only. | `cargo install --locked cargo-dylint@6.4.0 dylint-link@6.4.0` |
| sampo 0.28.0 | Adding a changeset with `sampo add`. A changeset is also a file you can write by hand. | `cargo install --locked sampo@0.28.0` |
| Node and pnpm | The site and `lat-core check`. The file [[site/.node-version]] pins Node, and [[site/package.json]] pins pnpm. | https://nodejs.org and https://pnpm.io |

The gap check and its tests run on Unix only. They use process groups and signals.

## Testing

CI runs each of these commands. Run the ones that cover your change before you report it as done.

| Command | What it checks |
| --- | --- |
| `cargo fmt --check` | The format of the workspace |
| `cargo clippy --all-targets -- -D warnings` | The workspace without warnings |
| `cargo test` | The runtime, the gap check on the weak fixture, the skills, the reference documents, and the oracles of the demo |
| `cargo run -p orckales-cli -- orckales gaps -p orckales-demo --deny-gaps` | The demo has no gap |
| `cargo publish --workspace --dry-run` | The two published crates package and build |
| `cd crates/orckales-lints && cargo test` | The UI tests of the lints, on their nightly toolchain |
| `cargo test -p orckales-cli --test lint -- --ignored` | `cargo orckales lint` rejects the weak fixture and a member behind a root package, and accepts the workspace |
| `cd site && pnpm lat` | Every link and every section of this vault, with `lat-core check` |
| `cd site && pnpm build` | The site builds from the product documents |

### The publish dry run

The dry run builds `orckales-cli` against a packaged copy of `orckales-core`, and cargo can reuse an old copy.

Cargo keeps that copy by name and version in two places: unpacked under `registry/src` of its home directory, and compiled under `target`. The version does not change between releases. So after a change to `orckales-core`, cargo builds against the old copy, and the dry run fails with items of `orckales-core` that it cannot find. CI removes both copies before the dry run. Do the same on a machine that ran the dry run before:

```sh
rm -rf "${CARGO_HOME:-$HOME/.cargo}"/registry/src/-*/orckales-*
cargo clean --workspace
```

The dry run also proves that the crate packs the product documents. The folder `crates/orckales-cli/docs` is a link to the root `docs`, and cargo packs the files behind the link as plain files. See [[0007-the-site-and-the-binary-publish-one-docs-folder]].

### The tests of the library

The tests of `orckales-core` are in [[crates/orckales-core/tests]], one file for each public behavior. They use the public API only.

A test that needs the records or a setting of a run declares its property with the macro `hosted!` from [[crates/orckales-core/tests/support/mod.rs]]. The macro makes a test that `cargo test` ignores, because most of these properties fail on purpose. The functions `records` and `units` in that file run the ignored test alone in a child process of the test binary, with `ORCKALES_EVIDENCE` set and `PROPTEST_RNG_SEED=11`, and they read the evidence lines from its stderr. A test that needs only the failure report calls `run` inside `caught` in its own process.

### The fixtures

Each fixture under [[crates/orckales-cli/tests/fixtures]] is a small crate with one job in the tests of the gap check.

- The fixture `weak` has one weakness for each class of gap that `gaps.rs` asserts. Its `label_text` property fails on purpose, so `cargo test` inside the fixture fails. Do not strengthen its oracles.
- The fixture `outside` reads a file outside its own directory, so it does not build in the copy that cargo-mutants makes, and the gap check must end with an error there.
- The fixture `unreached` has two properties that own one function, and no history of either reaches one branch of it. The gap check must give the class `unreached` there, and `not-observed` where a history of one owner reaches the code. Its `mutants` directory has one authored mutant of that branch, which must be `unreached` too.
- The fixture `authored` has the authored mutants of the tests in its `mutants` directory, one for each way an authored mutant can end. The gap check applies them to the source files of the fixture in place, so the tests on that fixture run one at a time, behind the lock `AUTHORED_FIXTURE` in `gaps.rs`. Its `pass-price` property fails on purpose. After `cargo test`, `git status` must show no change in the fixture.

A fixture names `orckales-core` by path in `[dependencies]` only. cargo-mutants 27 does not correct a relative path in `[dev-dependencies]` that leaves the package, and then no mutant builds.

### The lints

To bless a UI test of the lints, run its test, then copy the `.stage-id.stderr` file that the failure names over `crates/orckales-lints/ui/<name>.stderr`.

## Conventions

These rules keep the code, the product documents, and this vault in step.

### Product documents

The documents in [[docs]] are what users and their agents read. A change to a flag, an output line, a class, or a public type updates them in the same commit.

- A skill is the file `docs/skills/<name>/SKILL.md`, listed in `SKILLS` in [[crates/orckales-cli/src/skill.rs]]. Its frontmatter has the `name` and the `description`.
- A reference document is a Markdown file under `docs/reference`, listed in `REFERENCES` in [[crates/orckales-cli/src/docs.rs]]. Its frontmatter has the `description` that `cargo orckales docs` lists.
- The tests of those two files check the frontmatter of each skill, and the description and the heading of each reference document. The test of [[crates/orckales-cli/src/document.rs]] checks every `cargo orckales skill <name>` and every `cargo orckales docs <name>` that a document names.
- A page of the guide is a Markdown file under `docs/guide`, listed in the sidebar of [[site/blume.config.ts]]. A link between two documents is a relative link to the `.md` file, so it works on GitHub and on the site.
- No sentence starts with a code span or a symbol. The terms come from the glossary.

### Code

Three rules of the code have a test or a tool behind them.

- A lint message must not hold the letters `ui` in a row. The UI test tool replaces them with `$DIR`.
- A change to a `Record` in [[crates/orckales-core/src/evidence.rs]] raises `PROTOCOL`.
- A test of `orckales-core` goes in the file of `crates/orckales-core/tests` that covers its behavior. It reaches no crate-private item, and no item becomes public for it.
- An output line of the gap check is a variant of [[crates/orckales-cli/src/gaps/protocol.rs#Line]], and a new kind of line is also a row of the table of output lines in [[docs/reference/gaps.md]]. The tests of `protocol.rs` check the kinds against that table, and the text of each form of a line.

### This vault

The pages in `lat.md/` follow the lat.md format, and `lat-core check` enforces it.

- Each section starts with a paragraph of at most 250 characters.
- A link to another page, to a file, or to a Rust symbol is a wiki link, such as `[[architecture#Data flow]]` or `[[crates/orckales-core/src/run/mod.rs#run]]`. The check fails when the target is gone.
- Each folder has an index page with its own name that lists its pages: [[lat]] for the vault and [[adr]] for the decisions.
- A page says what the code does now. It has no change log.

## Merging

The branch `master` has a merge queue, and the repo has auto-merge. A PR enters the queue when the other account of the org approved it and its required checks pass.

The queue runs the jobs of [[.depot/workflows/ci.yml]] again on top of `master` through the trigger `merge_group`, then lands the PR. So a PR needs no rebase before it enters.

The workflow [[.depot/workflows/release.yml]] runs on a push to `master` only, so a PR lists none of its jobs. Its job `ci` calls `ci.yml` on the pushed commit, and the jobs `nightly` and `release` publish nothing until it passes.

The label "do not merge" holds a PR. While it is there, the required job `label` of [[.depot/workflows/hold.yml]] fails. Without it, that job is skipped, which GitHub counts as passed. A label on a PR that is already in the queue comes too late.

## Release

[Sampo](https://github.com/bruits/sampo) versions the two published crates, `orckales-core` and `orckales-cli`, as one group: they always have the same version.

The file [[.sampo/config.toml]] holds the setup. The demo is not published.

1. A PR that changes what users get adds a changeset: run `sampo add`, or write a file in `.sampo/changesets/` that names `cargo/orckales-core` and `cargo/orckales-cli` with `patch`, `minor`, or `major`, and a line for the changelog.
2. When a push to `master` adds a changeset, the job `nightly` publishes both crates as `<version>-nightly.<date>.<count>`, for example `0.1.0-nightly.20261209.27`. The part `<version>` is the version of the release PR, `<date>` is the UTC date of the commit as `YYYYMMDD`, and `<count>` is the number of commits. The job pushes the tag `v<version>-nightly.<date>.<count>`, which has no GitHub release. Cargo takes a nightly only by its exact version.
3. The job `nightly` then moves the tag `nightly` to the commit of that nightly and replaces the GitHub prerelease "Nightly" on it. The repository has one such prerelease, and it holds the last nightly. Its notes give the install command, the dependency line for `orckales-core`, the commit, and the changelog.
4. On every push to `master`, the job `release` opens or updates the release PR, "chore: release orckales", from the branch `release/master`. That PR sets the version and writes the `CHANGELOG.md` of each crate. Sampo makes the branch again from `master` on each run, with one commit. The job then adds a second commit, which updates `orckales-core` in the `Cargo.lock` of each fixture. Both commits go through the GitHub API, which signs them, because `master` takes only signed commits.
5. A merge of the release PR removes the last changesets. The job `release` then publishes both crates to crates.io, pushes the tags `v<version>` and `orckales-core-v<version>`, and creates the GitHub release `orckales v<version>`, marked as the latest.

The stable release and the prerelease "Nightly" have the same four assets: `cargo-orckales-x86_64-unknown-linux-gnu.tar.gz`, `cargo-orckales-aarch64-unknown-linux-gnu.tar.gz`, and the `.crate` file of each crate from `cargo package`. The job `binaries` builds each binary on a sandbox of its own architecture. The job `plan` lets it run only on a push that publishes: one that adds a changeset, or one that removes the last changesets.

Each of the two releases also has the asset `badge.json`, with the version in the JSON format of badgen. The stable and nightly badges of the README read it through `badgen.net/https/`, from `releases/latest/download/badge.json` and `releases/download/nightly/badge.json`. Badgen has no badge for the newest prerelease of a crate, and its crates.io badge shows the highest version, nightly or stable.

The command `cargo orckales lint` fetches the lints at the tag `v<version>` of its own version, so every published version has that tag.

The crates.io token is the Depot CI secret `CARGO_REGISTRY_TOKEN`, for the branch `master` of this repository only.

The site has its own deploy, which no release starts. See [[website#Deploy]].
