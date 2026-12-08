mod baseline;
mod campaign;
mod cargo_mutants;
mod classify;
mod ownership;
pub mod process;
pub mod protocol;
mod report;
mod source;
mod subjects;
mod workspace;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use self::process::Signals;
use self::protocol::{EXIT_ERROR, EXIT_GAPS, EXIT_REFUSED, Stop, exit, say};
use self::workspace::Workspace;

const DEFAULT_SEED: u64 = u32::from_be_bytes(*b"orck") as u64;

const OUTPUT_FILES: [&str; 6] = [
    "results.json",
    "summary.md",
    "error.log",
    "baseline.log",
    "baseline.jsonl",
    "copy-check.log",
];
const OUTPUT_DIRECTORIES: [&str; 2] = ["mutants", "copy-check"];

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
}

pub struct Run<'a> {
    pub args: &'a Args,
    pub workspace: Workspace,
    pub out: PathBuf,
    pub signals: Signals,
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

fn refuse(cause: &str, fix: &str) -> ExitCode {
    say("refused", cause);
    say("fix", fix);
    say("done", "refused");

    exit(EXIT_REFUSED)
}

pub fn refuse_arguments(error: &clap::Error) -> ExitCode {
    let message = error.to_string();
    let cause = message
        .lines()
        .next()
        .unwrap_or("the arguments are not valid");

    refuse(
        cause.trim_start_matches("error: "),
        "run `cargo orckales gaps --help`",
    )
}

fn keep_error(out: Option<&Path>, message: &str, log: &str) -> Option<PathBuf> {
    let path = out?.join("error.log");
    std::fs::write(&path, format!("{message}\n\n{log}\n")).ok()?;

    Some(path)
}

fn check(args: &Args, kept_out: &mut Option<PathBuf>) -> Result<usize, Stop> {
    let signals = Signals::listen()
        .map_err(|error| Stop::failed("cannot listen for signals", error.to_string()))?;
    let workspace = Workspace::locate(args, &signals)?;
    let out = prepare_out(args, &workspace)?;
    *kept_out = Some(out.clone());
    let run = Run {
        args,
        workspace,
        out,
        signals,
    };
    say(
        "config",
        format!(
            "package {}, seed {}, out {}",
            run.workspace.package,
            args.seed,
            run.out.display()
        ),
    );
    cargo_mutants::require_installed(&run)?;

    let baseline = baseline::run(&run)?;
    run.signals.check()?;

    let subjects = subjects::collect(&run, &baseline)?;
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

    let mut judged = campaign::run(&run, &baseline, subjects.judged)?;
    judged.extend(subjects.blocked.into_iter().map(classify::blocked));
    judged.extend(subjects.excluded.into_iter().map(classify::excluded));

    report::finish(&run, &baseline, judged, &subjects.unowned)
}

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
