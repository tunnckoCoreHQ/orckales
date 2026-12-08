//! The gap check: which owned production code can change with no law
//! rejecting the change.

mod authored;
mod baseline;
mod campaign;
mod classify;
mod coverage;
mod journal;
pub mod process;
pub mod protocol;
mod report;
mod source;
mod subjects;
mod workspace;

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use self::campaign::Progress;
use self::process::Signals;
use self::protocol::{EXIT_ERROR, EXIT_GAPS, EXIT_REFUSED, Stop, exit, say};
use self::workspace::Workspace;

/// The seed of the random campaign when `--seed` gives none: "orck" as a
/// number. It is fixed so that two runs of the same code agree.
const DEFAULT_SEED: u64 = 0x6f72_636b;

/// What a run leaves in its output directory. A new run removes them first.
/// The directory `build` stays: it holds the compiled dependencies, which
/// the next run uses again. The journal stays until the new run has restored
/// its file, and the lock stays for the run that holds it.
const OUTPUT_FILES: [&str; 7] = [
    "results.json",
    "summary.md",
    "error.log",
    "baseline.log",
    "baseline.jsonl",
    "copy-check.log",
    journal::DRAFT,
];
const OUTPUT_DIRECTORIES: [&str; 4] = ["mutants", "authored", "copy-check", "coverage"];
const LOCK: &str = "lock";

#[derive(clap::Args)]
pub struct Args {
    /// The Cargo.toml of the package or of its workspace
    #[arg(long, value_name = "PATH")]
    pub manifest_path: Option<PathBuf>,

    /// The package to check, when the workspace has more than one
    #[arg(short, long, value_name = "NAME")]
    pub package: Option<String>,

    /// A production file to check, relative to the package. Default: every
    /// file that a property owns
    #[arg(long = "source", value_name = "FILE")]
    pub sources: Vec<String>,

    /// A property to check with, by id. Default: every property
    #[arg(long = "property", value_name = "ID")]
    pub properties: Vec<String>,

    /// A directory of authored mutants, one JSON file for each
    #[arg(long, value_name = "DIR")]
    pub mutants: Option<PathBuf>,

    /// A mutant to run again, by its id, separated by commas. Default: every
    /// mutant
    #[arg(long = "only", value_name = "ID", value_delimiter = ',')]
    pub only: Vec<String>,

    /// The features of the package to build with, separated by commas
    #[arg(short = 'F', long, value_name = "FEATURES")]
    pub features: Vec<String>,

    /// Build with every feature of the package
    #[arg(long)]
    pub all_features: bool,

    /// Build without the default features of the package
    #[arg(long)]
    pub no_default_features: bool,

    /// The seed of the random campaign, for the baseline and every mutant
    #[arg(long, value_name = "N", default_value_t = DEFAULT_SEED)]
    pub seed: u64,

    /// Where the report goes. Default: target/orckales/<package>
    #[arg(long, value_name = "DIR")]
    pub out: Option<PathBuf>,

    /// How many mutants cargo-mutants tests at a time
    #[arg(short, long, value_name = "N")]
    pub jobs: Option<usize>,

    /// The seconds the tests of one mutant may run. Default: 5 times the
    /// baseline, and at least 20
    #[arg(long, value_name = "SECONDS")]
    pub timeout: Option<u64>,

    /// Exit with 1 when the run completes with gaps
    #[arg(long)]
    pub deny_gaps: bool,
}

impl Args {
    /// The feature flags, as `cargo test` and `cargo mutants` both take them.
    pub fn features(&self) -> Vec<String> {
        let mut flags: Vec<String> = self
            .features
            .iter()
            .map(|features| format!("--features={features}"))
            .collect();
        if self.all_features {
            flags.push("--all-features".to_string());
        }
        if self.no_default_features {
            flags.push("--no-default-features".to_string());
        }

        flags
    }

    /// The flags of this run that restrict it to a part of the package. A
    /// run with one of them is partial: its counts are not the result of
    /// the package.
    pub fn restrictions(&self) -> Vec<&'static str> {
        let flags = [
            ("--only", !self.only.is_empty()),
            ("--source", !self.sources.is_empty()),
            ("--property", !self.properties.is_empty()),
        ];

        flags
            .into_iter()
            .filter(|(_, given)| *given)
            .map(|(flag, _)| flag)
            .collect()
    }
}

/// What every step of one run works with.
pub struct Run<'a> {
    pub args: &'a Args,
    pub workspace: Workspace,
    pub out: PathBuf,
    pub signals: Signals,
}

impl Run<'_> {
    /// `cargo test` on the test targets of the package, with the features
    /// of the run, in the target directory of the workspace. The baseline
    /// and the authored mutants build and run with it.
    pub fn cargo_test(&self) -> std::process::Command {
        let mut command = self.workspace.cargo();
        command
            .args(["test", "-p", &self.workspace.package, "--tests"])
            .args(self.args.features());

        command
    }

    /// `cargo mutants` on the package, with the features and the build
    /// directory of the run. It does not read `.cargo/mutants.toml`: a
    /// file there could take mutants out of the check.
    pub fn cargo_mutants(&self) -> std::process::Command {
        let mut command = self.workspace.cargo();
        command
            .args([
                "mutants",
                "-p",
                &self.workspace.package,
                "--colors=never",
                "--no-config",
            ])
            .args(self.args.features());

        // One build directory for every run of cargo-mutants, so that the
        // dependencies compile once. With more than one job each job keeps a
        // directory of its own, as cargo-mutants does by default: two jobs in
        // one directory would overwrite the binaries of each other.
        if self.args.jobs.unwrap_or(1) <= 1 {
            command.env("CARGO_TARGET_DIR", self.build());
        }

        command
    }

    /// The build directory that every run of cargo-mutants shares.
    pub fn build(&self) -> PathBuf {
        self.out.join("build")
    }
}

pub fn run(args: Args) -> ExitCode {
    let mut out = None;

    match check(&args, &mut out) {
        Ok(gaps) if gaps > 0 && args.deny_gaps => exit(EXIT_GAPS),
        Ok(_) => ExitCode::SUCCESS,
        Err(Stop::Refused { cause, fix }) => refuse(&cause, &fix),
        Err(Stop::Failed { message, log }) => {
            say("error", &message);
            match keep_error(out.as_deref(), &message, &log) {
                Some(path) => say("done", format!("error, log {}", path.display())),
                None => say("done", "error, log not written"),
            }

            exit(EXIT_ERROR)
        }
        Err(Stop::Interrupted(interrupt)) => {
            say("done", format!("stopped ({})", interrupt.name()));

            exit(interrupt.exit_code())
        }
    }
}

/// The three lines of a run that cannot start as asked.
pub fn refuse(cause: &str, fix: &str) -> ExitCode {
    say("refused", cause);
    say("fix", fix);
    say("done", "refused");

    exit(EXIT_REFUSED)
}

/// Writes `error.log` and returns its path, when the run has an output
/// directory and the file can be written.
fn keep_error(out: Option<&Path>, message: &str, log: &str) -> Option<PathBuf> {
    let path = out?.join("error.log");
    std::fs::write(&path, format!("{message}\n\n{log}\n")).ok()?;

    Some(path)
}

fn check(args: &Args, kept_out: &mut Option<PathBuf>) -> Result<usize, Stop> {
    let signals = Signals::listen()
        .map_err(|error| Stop::failed("cannot listen for signals", error.to_string()))?;
    let workspace = Workspace::locate(args)?;
    let out = prepare_out(args, &workspace)?;
    *kept_out = Some(out.clone());
    let run = Run {
        args,
        workspace,
        out,
        signals,
    };
    let partial = match args.restrictions().as_slice() {
        [] => String::new(),
        flags => format!(", partial ({})", flags.join(", ")),
    };
    say(
        "config",
        format!(
            "package {}, seed {}, out {}{partial}",
            run.workspace.package,
            args.seed,
            run.out.display()
        ),
    );
    if let Some(file) = journal::recover(&run.out)? {
        say(
            "note",
            format!(
                "restored {} from the journal of a run that did not end: an authored mutant was in it",
                file.display()
            ),
        );
    }
    let authored = match &args.mutants {
        Some(directory) => authored::load(directory, &run.workspace)?,
        None => Vec::new(),
    };
    require_cargo_mutants(&run.workspace)?;

    let baseline = baseline::run(&run)?;
    run.signals.check()?;

    let subjects = subjects::collect(&run, &baseline, &authored)?;
    for mutant in &subjects.unowned {
        say(
            "note",
            format!(
                "unowned {} L{} {}",
                mutant.place(),
                mutant.line,
                mutant.change
            ),
        );
    }
    for mutant in &subjects.blocked {
        say(
            "blocked",
            format!(
                "{} L{} {} {}",
                mutant.place(),
                mutant.line,
                mutant.id,
                mutant.change
            ),
        );
    }
    for mutant in &subjects.excluded {
        say(
            "excluded",
            format!(
                "{} L{} {} mutants::skip",
                mutant.place(),
                mutant.line,
                mutant.id
            ),
        );
    }
    if subjects.probe_only > 0 {
        say(
            "note",
            format!(
                "{} mutants of probe-only code are left out: the arguments of `probe`, `work::add`, and `work::tick` report to the oracle and change no behavior",
                subjects.probe_only
            ),
        );
    }
    run.signals.check()?;

    let mut progress = Progress::new(subjects.judged.len() + subjects.authored.len());
    campaign::run(&run, &baseline, subjects.judged, &mut progress)?;
    authored::run(&run, &baseline, subjects.authored, &mut progress)?;

    let mut judged = progress.judged;
    coverage::reclassify(&run, &baseline, &mut judged)?;
    judged.extend(subjects.blocked.into_iter().map(classify::blocked));
    judged.extend(subjects.excluded.into_iter().map(classify::excluded));

    report::finish(&run, &baseline, judged, &subjects.unowned)
}

/// The output directory, locked for this run and without the files of an
/// earlier run.
fn prepare_out(args: &Args, workspace: &Workspace) -> Result<PathBuf, Stop> {
    let out = match &args.out {
        Some(out) => std::path::absolute(out).map_err(|error| {
            Stop::refused(format!("--out is not a path: {error}"), "give a directory")
        })?,
        None => workspace.target.join("orckales").join(&workspace.package),
    };
    let cannot = |path: &Path, error: std::io::Error| {
        Stop::refused(
            format!("cannot prepare {}: {error}", path.display()),
            "give a directory that this user can write with --out",
        )
    };

    std::fs::create_dir_all(&out).map_err(|error| cannot(&out, error))?;
    let lock = out.join(LOCK);
    let held = File::create(&lock).map_err(|error| cannot(&lock, error))?;
    match held.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            return Err(Stop::refused(
                format!(
                    "another gap check runs with the output directory {}",
                    out.display()
                ),
                "wait for that run to end, or give this run a directory of its own with --out",
            ));
        }
        Err(TryLockError::Error(error)) => return Err(cannot(&lock, error)),
    }
    // The kernel holds the lock for as long as the file is open, and it
    // releases the lock when the process ends, in any way. The file stays
    // open to that end, so no run can leave a lock behind.
    std::mem::forget(held);

    for file in OUTPUT_FILES {
        let path = out.join(file);
        if path.is_file() {
            std::fs::remove_file(&path).map_err(|error| cannot(&path, error))?;
        }
    }
    for directory in OUTPUT_DIRECTORIES {
        let path = out.join(directory);
        if path.is_dir() {
            std::fs::remove_dir_all(&path).map_err(|error| cannot(&path, error))?;
        }
    }

    Ok(out)
}

fn require_cargo_mutants(workspace: &Workspace) -> Result<(), Stop> {
    let found = workspace
        .cargo()
        .args(["mutants", "--version"])
        .output()
        .is_ok_and(|output| output.status.success());
    if found {
        return Ok(());
    }

    Err(Stop::refused(
        "cargo-mutants is not installed",
        "run `cargo install --locked cargo-mutants`",
    ))
}
