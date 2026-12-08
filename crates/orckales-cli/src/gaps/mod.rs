//! The gap check: which owned production code can change with no law
//! rejecting the change.

mod baseline;
mod campaign;
mod classify;
mod process;
mod protocol;
mod report;
mod subjects;
mod workspace;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use self::process::Signals;
use self::protocol::{EXIT_ERROR, EXIT_GAPS, EXIT_REFUSED, Stop, exit, say};
use self::workspace::Workspace;

/// The seed of the random campaign when `--seed` gives none: "orck" as a
/// number. It is fixed so that two runs of the same code agree.
const DEFAULT_SEED: u64 = 0x6f72_636b;

/// What a run leaves in its output directory. A new run removes them first.
const OUTPUT_FILES: [&str; 7] = [
    "results.json",
    "summary.md",
    "error.log",
    "baseline.log",
    "baseline.jsonl",
    "cargo-mutants.log",
    "copy-check.log",
];
const OUTPUT_DIRECTORIES: [&str; 3] = ["mutants.out", "mutants.out.old", "copy-check"];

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
    #[arg(long, value_name = "ID")]
    pub only: Vec<String>,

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

pub fn run(args: Args) -> ExitCode {
    let mut out = None;

    match check(&args, &mut out) {
        Ok(gaps) if gaps > 0 && args.deny_gaps => exit(EXIT_GAPS),
        Ok(_) => ExitCode::SUCCESS,
        Err(Stop::Refused { cause, fix }) => refuse(&cause, &fix),
        Err(Stop::Failed { message, log }) => {
            say("error", &message);
            let kept = out
                .map(|out| out.join("error.log"))
                .filter(|path| std::fs::write(path, format!("{message}\n\n{log}\n")).is_ok());
            match kept {
                Some(path) => say("done", format!("error, log {}", path.display())),
                None => say("done", "error, log not written"),
            }

            exit(EXIT_ERROR)
        }
        Err(Stop::Signalled(signal)) => {
            let name = if signal == signal_hook::consts::SIGINT {
                "SIGINT"
            } else {
                "SIGTERM"
            };
            say("done", format!("stopped ({name})"));

            exit(128 + signal as u8)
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

fn check(args: &Args, kept_out: &mut Option<PathBuf>) -> Result<usize, Stop> {
    let signals = Signals::listen()
        .map_err(|error| Stop::failed("cannot listen for signals", error.to_string()))?;
    let workspace = Workspace::locate(args)?;
    let out = prepare_out(args, &workspace)?;
    *kept_out = Some(out.clone());
    say(
        "config",
        format!(
            "package {}, seed {}, out {}",
            workspace.package,
            args.seed,
            out.display()
        ),
    );
    require_cargo_mutants(&workspace)?;

    let baseline = baseline::run(&workspace, args, &out, &signals)?;
    let subjects = subjects::collect(&workspace, &baseline, args)?;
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

    let mut judged = campaign::run(&workspace, &baseline, subjects.judged, args, &out, &signals)?;
    judged.extend(subjects.blocked.into_iter().map(classify::blocked));

    report::finish(&workspace, &baseline, args, judged, &subjects.unowned, &out)
}

/// The output directory, without the files of an earlier run.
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
