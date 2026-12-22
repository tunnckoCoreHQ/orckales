# Structure

The repository is a Cargo workspace with a docs site next to it. This page covers the directory tree, the key files, and what each module owns.

The published crates are under `crates/`, and a small crate under oracle tests is under `examples/`. Two kinds of package stay outside the workspace on purpose: the lints, which need a nightly toolchain, and the fixtures, which the tests of the gap check run on alone.

## Directory tree

The tree shows each folder and file that a contributor needs to know, with what it holds.

```
orckales/
├── Cargo.toml                      # The workspace: members, shared version and license
├── rust-toolchain.toml             # The stable toolchain of the workspace
├── crates/
│   ├── orckales-core/              # The library that oracle files are written with
│   │   ├── src/
│   │   │   ├── lib.rs              # Public exports, features, `oracle_property!`
│   │   │   ├── oracle.rs           # The `Oracle` trait: model, driver, check, reached
│   │   │   ├── property.rs         # `Property`, `Law`, and the rules a property must meet
│   │   │   ├── histories.rs        # `Histories`: generated and enumerated sources, states
│   │   │   ├── calibration.rs      # `Calibrated`, `HistoryRef` and the history it selects, the calibrate methods
│   │   │   ├── sequence.rs         # `Sequence` and `sequences`, on proptest-state-machine
│   │   │   ├── trace.rs            # `Observer`, `Trace`, `Observation`, `float`, `caught`
│   │   │   ├── verdict.rs          # `Verdict`, `Violation`, `differs`, `violation`
│   │   │   ├── ambient.rs          # `work::tick`, `work::add`, `probe`, for production code
│   │   │   ├── evidence.rs         # The evidence records and their line format
│   │   │   └── run/                # The runtime, one file for each of its three jobs
│   │   │       ├── mod.rs          # `run`, `Site`, the settings of a run, the kinds of failure
│   │   │       ├── judge.rs        # One history: the driver, the model, the check, and the failure that comes first
│   │   │       ├── units.rs        # The units, their order, shrinking, calibration, determinism, the work bound
│   │   │       └── report.rs       # The evidence records of a run and the failure report
│   │   └── tests/                  # The tests of the library, through its public API only
│   │       ├── units.rs            # The units of a run, their order, and what refuses or fails one
│   │       ├── failures.rs         # What a failing unit tells: the law, the counterexample, the replay, the report
│   │       ├── failure_order.rs    # Which failure a history gets when more than one applies
│   │       ├── calibration.rs      # When a calibration passes and when it fails
│   │       ├── sequences.rs        # Call sequences as histories
│   │       ├── work_bound.rs       # The work bound of a mutant run and its baseline file
│   │       ├── evidence.rs         # The records of a run, the baseline file, the rules of a route, the hash
│   │       ├── comparison.rs       # How `differs` and a trace compare values
│   │       └── support/mod.rs      # The properties that the files share, and `hosted!` with the child process that runs a property
│   ├── orckales-cli/               # The binary `cargo-orckales`
│   │   ├── src/
│   │   │   ├── main.rs             # The commands
│   │   │   ├── skill.rs            # `skill`: print, `--json`, `--write`
│   │   │   ├── docs.rs             # `docs`: list, print, `--json`
│   │   │   ├── document.rs         # What `skill` and `docs` share: a document, its frontmatter, and its output
│   │   │   ├── lint.rs             # `lint`: runs `cargo dylint` with the oracle lints
│   │   │   └── gaps/               # `gaps`: the gap check
│   │   │       ├── mod.rs          # Arguments, the order of the run, exit codes
│   │   │       ├── protocol.rs     # Each kind of output line, where the lines go, and the ways a run stops
│   │   │       ├── process.rs      # Child processes, process groups, signals
│   │   │       ├── workspace.rs    # The package under check, from `cargo metadata`, and its features, from `cargo tree`
│   │   │       ├── out.rs          # The report directory, its lock, and the files that a new run removes
│   │   │       ├── baseline.rs     # The tests with no mutant active
│   │   │       ├── cargo_mutants.rs # cargo-mutants: its commands, its files, its exit codes
│   │   │       ├── source.rs       # The functions, calls, probe calls, skip attributes, and `cfg` attributes of the package
│   │   │       ├── ownership.rs    # Which properties answer for a place in the source
│   │   │       ├── subjects.rs     # The mutants, the authored mutants, and the `excluded` entries of the checked files, sorted by who judges them
│   │   │       ├── campaign.rs     # One run of cargo-mutants for each owner, read as it goes
│   │   │       ├── authored.rs     # The authored mutants: their files, their patches, their runs
│   │   │       ├── journal.rs      # The patch of one source file, and its restore
│   │   │       ├── classify.rs     # The class of each mutant and of each `excluded` entry
│   │   │       ├── coverage.rs     # cargo-llvm-cov: the coverage of the owner tests, for the class `unreached`
│   │   │       └── report.rs       # `results.json`, `summary.md`, the last lines
│   │   ├── clippy.toml             # No `println!` or `print!` in the crate
│   │   ├── docs                    # A link to `../../docs`, so the crate packs the documents that the binary embeds
│   │   └── tests/
│   │       ├── skill.rs            # `skill` through the real binary
│   │       ├── docs.rs             # `docs` through the real binary
│   │       ├── gaps.rs             # `gaps` through the real binary, on the fixtures
│   │       ├── lint.rs             # `lint` through the real binary (ignored by default)
│   │       └── fixtures/
│   │           ├── weak/           # A crate whose oracles are weak on purpose
│   │           ├── scoped/         # Two properties that reach the same function
│   │           ├── calls/          # Ownership through calls, probe-only code, code that a feature leaves out, a skip attribute
│   │           ├── authored/       # A crate with authored mutants in `mutants/`, one for each way one ends
│   │           ├── outside/        # A crate that does not build in a copy, with `greeting.txt`
│   │           └── unreached/      # A crate whose histories leave one branch out, with one authored mutant of it
│   └── orckales-lints/             # The dylint library, outside the workspace
│       ├── rust-toolchain.toml     # The nightly toolchain of the lints
│       ├── src/lib.rs              # The four lints
│       └── ui/                     # One UI test and its expected output for each lint
├── examples/demo/                  # A crate under oracle tests with no gap
├── docs/                           # The product documents, for users and their agents
│   ├── index.md                    # The introduction, the first page of the site under `/docs`
│   ├── guide/                      # The guide: install, a property, the gap check, the commands, coding agents
│   ├── reference/                  # The reference documents, which `cargo orckales docs` prints
│   └── skills/<name>/SKILL.md      # The agent skills, which `cargo orckales skill` prints
├── skills                          # A link to `docs/skills`, where skill tools look for skills
├── site/                           # The docs site: Blume, the landing page, and static assets on Cloudflare
│   ├── blume.config.ts             # The site: content from `../docs`, navigation, theme, agents
│   ├── cloudflare.config.ts        # The Worker of static assets: its name, its domain, its previews
│   ├── vite.config.ts              # Vite hands `dist/` to Cloudflare as the static assets
│   ├── theme.css                   # The width of the layout, the current sidebar link, the shadcn colors
│   ├── pages/index.astro           # The landing page at `/`
│   ├── components/ui/              # The shadcn components of the landing page, on Base UI
│   ├── components.json             # The shadcn setup that `shadcn add` reads
│   ├── public/                     # The two logos
│   └── .node-version               # The Node version of the site and of its CI job
├── lat.md/                         # This knowledge base and the ADRs
├── GLOSSARY.md                     # A link to `docs/reference/glossary.md`
├── .sampo/                         # The Sampo setup, `config.toml`, and the pending changesets
├── .github/assets/                 # The hero of the README and the social preview of the repository, both screenshots of the landing page
└── .depot/
    ├── workflows/ci.yml            # The checks of a pull request and of the merge queue
    ├── workflows/preview.yml       # The preview of the site for a pull request: deploys it, updates it, deletes it on close
    ├── workflows/release.yml       # The nightly or the release, on a push to `master`
    ├── plan.sh                     # Tells a push that ships a nightly from the merge of the release PR
    ├── version.sh                  # Writes the `/version.json` of a deploy, and checks it on the public address
    ├── actions/setup/              # The toolchain, sccache, cargo tools, and rust-cache of a CI job
    ├── actions/setup-site/         # Node, pnpm, and the packages of the site
    ├── actions/build-site/         # Builds the site with its `/version.json`, ready to deploy
    ├── actions/publish-nightly/    # The crates, the tag, and the GitHub prerelease of a nightly
    └── actions/update-release-pr/  # Opens or updates the release PR, and approves it
```

## Key files

These files hold the rules that the rest of the code depends on.

| File | Role |
| --- | --- |
| [[crates/orckales-core/src/run/units.rs]] | Runs a property: the units, their order, shrinking, calibration, determinism, the work bound |
| [[crates/orckales-core/src/run/judge.rs]] | Judges one history, and decides which failure it gets when more than one applies |
| [[crates/orckales-core/src/evidence.rs]] | The contract between the library and the binary: `Record`, `PROTOCOL`, `MARKER`, the baseline file, the rules of a route and of an `owns` entry, the outcome of a unit with the law of a violation, the name of an outcome in a report, the replay command, and `Fnv1a`, the hash that a trace hash and an id of the gap check come from |
| [[crates/orckales-cli/src/gaps/mod.rs]] | The order of a gap check and its exit codes |
| [[crates/orckales-cli/src/gaps/protocol.rs]] | Every output line of the gap check: its kind, its facts, and its text |
| [[crates/orckales-cli/src/gaps/classify.rs]] | Which class a mutant or an `excluded` entry gets, and the message of each gap |
| [[crates/orckales-cli/src/gaps/journal.rs]] | The only code that changes a source file of the package under check, and the code that restores it |
| [[crates/orckales-cli/src/gaps/ownership.rs]] | Which properties answer for a mutant, by `owns` entry and by call |
| [[crates/orckales-cli/src/gaps/cargo_mutants.rs]] | Everything the gap check asks of cargo-mutants and reads from it |
| [[crates/orckales-cli/src/skill.rs]] | The list of skills in the binary |
| [[crates/orckales-cli/src/docs.rs]] | The list of reference documents in the binary |
| [[docs/reference/glossary.md]] | The terms. The root `GLOSSARY.md` links to it |
| [[crates/orckales-lints/src/lib.rs]] | What an oracle file is, and the four lints |
| [[examples/demo/tests/slug_oracle.rs]] | A whole property over a pure function, with a work bound |
| [[examples/demo/tests/memo_oracle.rs]] | A whole property over call sequences |
| [[site/blume.config.ts]] | What the site publishes, and under which paths |

## Module boundaries

Each rule names the one module that owns a job. A change that moves a job updates the rule.

### Crates

The crates depend on each other in one direction.

- The crate `orckales-core` depends on no other crate of the workspace.
- The crate `orckales-cli` depends on `orckales-core` with the `evidence` feature only. It reads records, and it never runs an oracle.
- The crate `orckales-lints` depends on neither. It finds oracle files by their text.
- The demo in `examples/demo` and the fixtures under `crates/orckales-cli/tests/fixtures` depend on `orckales-core` by path. The production code of the demo uses it with `default-features = false`.

### The library

Inside `orckales-core`, one function finds a history and one module calls an oracle.

- Only [[crates/orckales-core/src/calibration.rs#HistoryRef#select]] finds the history that a `HistoryRef` names. The module `property.rs` asks it whether a calibration selects a history, and `run/units.rs` asks it for the history to corrupt.
- In `orckales-core/src/run`, only `judge.rs` calls the model, the driver, and the check of an oracle. The module `units.rs` runs the units and writes no record. The module `report.rs` turns a finished unit into its record and into the failure report. The module `mod.rs` joins the three behind `run`.
- The tests of `orckales-core` are in [[crates/orckales-core/tests]] only, and they use its public API only. The folder `src` holds no test, and no item is public for a test. A test that needs the records or a setting of a run gets them as the gap check does: from the evidence lines and the environment variables of a process that runs the property.

### The gap check

Inside `orckales-cli/src/gaps`, each outside tool and each kind of file has one owner.

- Only `protocol.rs` gives an output line its kind and its form. A step makes a `Line` or an `Under` from the facts of the line, and gives it to the `Output` of the run. The type `StandardOutput` prints the line in the binary, and `Collector` keeps it in a unit test. The step that refuses or fails writes the cause, the correction, or the message as a sentence in a `Stop`, and `protocol.rs` prints that sentence after the kind `refused`, `fix`, or `error`.
- Only `out.rs` prepares the report directory and takes its lock. It names the files of the baseline, of the copy check, of the runs of cargo-mutants, and of the report, and the other modules ask `OutDirectory` for each of those paths. The modules `authored.rs`, `journal.rs`, and `coverage.rs` name their own files under `OutDirectory::path`, and `OutDirectory::prepare` names what a new run removes. The files that cargo-mutants writes under `mutants/<n>/` keep their names in `cargo_mutants.rs`.
- Only `process.rs` starts the child processes that run long: the runs of cargo-mutants, the build and the tests of an authored mutant, and the coverage runs. A child that ends at once goes through `process::output`, so an interrupt is the reason a run stops, and never the failure of the child that the interrupt ended. The module `coverage.rs` asks for the version of cargo-llvm-cov itself, and checks the signals after that command. The method `Running::wait_within` ends a child and its process group at a time limit.
- Only `cargo_mutants.rs` knows the flags, the files, and the exit codes of cargo-mutants. The module `campaign.rs` decides which mutants each owner tests and when a mutant has every result. Only `coverage.rs` knows the command and the report of cargo-llvm-cov.
- Only `ownership.rs` decides which properties answer for a place in the source. The module `subjects.rs` asks it for each mutant of cargo-mutants and for the place of each authored mutant, and `source.rs` gives it the functions and their calls. The module `subjects.rs` also asks `source.rs` whether a `cfg` attribute takes the code of a mutant out of the build with the features of the run.
- Only `journal.rs` writes to a source file of the package under check. The module `authored.rs` asks it to apply a patch, and the file gets its content back on every way out of the run.
- A file of the package has one name in the gap check, relative to the package. The method [[crates/orckales-cli/src/gaps/workspace.rs#Workspace#file]] gives it for each `owns` entry and each `--source`, however the path is written. The module `authored.rs` checks the `source` of an authored mutant itself: it takes a path relative to the package, and the file can be missing.

### The commands

Every command of `orckales-cli` shares its exit codes and its way to print.

- Every command names its exit codes with the constants of `gaps/protocol.rs`.
- The modules `skill.rs` and `docs.rs` print through [[crates/orckales-cli/src/document.rs]], which ends the command with the exit code 141 when the reader of the output is gone. The file [[crates/orckales-cli/clippy.toml]] makes clippy refuse `println!` and `print!` in the crate, because both panic when that reader is gone.
- A skill and a reference document carry their own description as frontmatter. The module `document.rs` reads it, and it removes the frontmatter from what a command prints.

### The documents

One folder holds what users read, and one folder holds what contributors read.

- Only [[docs]] holds the product documents. The binary embeds them through the link `crates/orckales-cli/docs`, and the site reads them as its content. See [[website#Content]].
- Only `lat.md/` holds how Orckales is built. The check `lat-core check` fails CI when a link from this vault to a file or a symbol does not resolve.
