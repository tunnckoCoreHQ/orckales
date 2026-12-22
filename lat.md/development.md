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

The queue runs the jobs of [[.depot/workflows/ci.yml]] again on top of `master` through the trigger `merge_group`, then lands the PR. So a PR needs no rebase before it enters, and no check runs again on `master`: the queue tested the same commit.

The commit on `master` is the commit of the queue, so it lists the jobs of the queue next to the jobs of [[.depot/workflows/release.yml]].

The label "do not merge" holds a PR. While it is there, the required job `label` of [[.depot/workflows/hold.yml]] fails. Without it, that job is skipped, which GitHub counts as passed. A label on a PR that is already in the queue comes too late.

### The release PR runs no checks

The job `scope` of [[.depot/workflows/ci.yml]] finds the release PR, on the PR and in the queue. The other jobs then skip, and GitHub counts a skipped required job as passed.

The release PR is the one that the bot `depot-code-access[bot]` opened from the branch `release/master` of this repo. The job asks GitHub for the author, because the event of the queue has only the number of the PR. A PR of anybody else with the same title or branch name runs every job. The jobs also run when `scope` fails.

The two test jobs are not a matrix, because a skipped matrix does not report `ci / test (tests)` and `ci / test (demo)`, which the branch rules require. Depot CI names each check `<workflow> / <job>`, so a new name of a workflow or a job changes the names in the rules too.

The preview of the site is not a job of this workflow, because a skipped job shows on the pull request. The workflow [[.depot/workflows/preview.yml]] runs only for a change to what the site shows, so no other pull request lists it, and a release PR does not either. It is not required.

### The cache of the checks

A PR and the queue read only the caches of their own branch and of `master`, and `master` runs no check.

So the speed does not come from a cache of `master`. sccache keeps every compiled crate in Depot Cache for all branches, and the cargo tools are downloaded as binaries. The nightly site saves the pnpm store on `master` for the other jobs.

## Release

Sampo versions orckales from changesets, and CI makes each release. A release has every crate on crates.io, and a GitHub release with the binary for Linux.

Every published crate takes one version from [[Cargo.toml]], and [[.sampo/config.toml]] holds them in one fixed group. A release tags each crate: `v<version>` for `orckales-cli`, and `<crate>-v<version>` for the others. A crate names another crate of the workspace with a `version` and a `path`, because crates.io takes no dependency without a version.

### Add a changeset

A pull request that changes what a user gets adds one Markdown file in `.sampo/changesets/`. A pull request that changes only the docs, the tests, or CI adds none.

```md
---
cargo/orckales-cli: patch
cargo/orckales-core: patch
---

The command `cargo orckales lint` lints every package of the workspace.
```

- The changeset names both published crates with one level: `patch` for a fix, `minor` for a new feature, and `major` for a change that breaks a user. The notes of a release come from the changelog of `orckales-cli`, which gets only the lines of the changesets that name it.
- The text says what a user gets, in one line of the notes.
- The job `check` fails for a changeset that leaves a published crate out, and for one outside the fixed group. So a pull request that adds a crate adds it to the group and to each changeset that waits.

The command `sampo add` writes the file. Install it with `cargo install --locked sampo@0.28.0`.

### What a push to master does

The workflow [[.depot/workflows/release.yml]] ships either a nightly or a release. Its jobs are `plan`, `build`, `site`, and `publish`, and each waits for the one before it. So a commit that does not build ships nothing.

The script [[.depot/plan.sh]] picks the channel. The push is `prod` when it sets the version of the workspace to one that has a changelog, which only the merge of the release PR does. Else it is `nightly`. A trigger cannot tell the two apart, and a skipped job shows on the commit. So both channels run the same jobs, named `nightly publish` or `prod publish`, and the steps differ.

1. A nightly deploys the site to `nightly.orckales.wgw.lol`. A push that adds a changeset also publishes every crate to crates.io with a version such as `0.1.0-nightly.20261220.31`, tags it `v<version>`, and replaces the prerelease "Nightly". Each crate of a nightly needs the exact version of the others.
2. While a changeset waits, the job `publish` then opens or updates the pull request "chore: release orckales" from the branch `release/master`. It removes the changesets, sets the new version, and writes the changelogs. GitHub signs its commit, because `master` takes only signed commits. The job adds a second commit, which updates `orckales-core` in the `Cargo.lock` of each fixture, because the fixtures are outside the workspace. It approves the last commit as `olstenlarck`.
3. A merge of that pull request makes the release: the site at `orckales.wgw.lol`, the crates on crates.io, the tags, and the GitHub release `orckales v<version>`. The user starts it with "Merge when ready". No job does, because a version on crates.io stays there for good.

When a job of a release fails, retry it with `depot ci retry`. The next push does not finish the release, because it is a nightly.

A release has the archive `cargo-orckales-<arch>-unknown-linux-gnu.tar.gz` for `x86_64` and `aarch64`, the `.crate` file of each crate, and `badge.json` for the badges of the README.

The job `publish` reads two secrets of Depot CI: `CARGO_REGISTRY_TOKEN` for crates.io, and `OLSTENLARCK_HQ_PAT` for the approval. Both apply to the branch `master` only, so no pull request reads them. The job `check` runs `cargo publish --workspace --dry-run`, so a crate that crates.io would refuse for its manifest or its files fails before it lands.

The demo is not published, so its manifest has `publish = false`, and the packaging and the check of the changesets leave it out.

The command `cargo orckales lint` fetches the lints at the tag `v<version>` of its own version, so every published version has that tag, a nightly too.

The badges of the README read `badge.json` through `badgen.net/https/`, from `releases/latest/download/` and `releases/download/nightly/`. Badgen has no badge for the newest prerelease of a crate, and its crates.io badge shows the highest version, nightly or stable.

The page of the site describes its deploys. See [[website#Deploy]].
