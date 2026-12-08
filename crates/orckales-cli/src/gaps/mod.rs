mod baseline;
mod campaign;
mod cargo_mutants;
mod classify;
mod out;
mod ownership;
pub mod process;
pub mod protocol;
mod report;
mod source;
mod subjects;
mod workspace;

use std::path::PathBuf;
use std::process::ExitCode;

use self::out::OutDirectory;
use self::process::Signals;
use self::protocol::{
    Done, EXIT_ERROR, EXIT_GAPS, EXIT_REFUSED, Line, Output, StandardOutput, Stop, exit,
};
use self::workspace::Workspace;

const DEFAULT_SEED: u64 = u32::from_be_bytes(*b"orck") as u64;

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
    pub out: OutDirectory,
    pub signals: Signals,
    pub output: &'a dyn Output,
}

pub fn run(args: Args) -> ExitCode {
    let output = StandardOutput;
    let mut out = None;

    match check(&args, &output, &mut out) {
        Ok(gaps) if gaps > 0 && args.deny_gaps => exit(EXIT_GAPS),
        Ok(_) => ExitCode::SUCCESS,
        Err(Stop::Refused { cause, fix }) => refuse(&output, &cause, &fix),
        Err(Stop::Failed { message, log }) => {
            output.say(Line::Error(&message));
            let kept = keep_error(out.as_ref(), &message, &log);
            output.say(Line::Done(Done::Error {
                log: kept.as_deref(),
            }));

            exit(EXIT_ERROR)
        }
        Err(Stop::Interrupted(interrupt)) => {
            output.say(Line::Done(Done::Stopped(interrupt)));

            exit(interrupt.exit_code())
        }
    }
}

fn refuse(output: &dyn Output, cause: &str, fix: &str) -> ExitCode {
    output.say(Line::Refused(cause));
    output.say(Line::Fix(fix));
    output.say(Line::Done(Done::Refused));

    exit(EXIT_REFUSED)
}

pub fn refuse_arguments(error: &clap::Error) -> ExitCode {
    let message = error.to_string();
    let cause = message
        .lines()
        .next()
        .unwrap_or("the arguments are not valid");

    refuse(
        &StandardOutput,
        cause.trim_start_matches("error: "),
        "run `cargo orckales gaps --help`",
    )
}

fn keep_error(out: Option<&OutDirectory>, message: &str, log: &str) -> Option<PathBuf> {
    let path = out?.error_log();
    std::fs::write(&path, format!("{message}\n\n{log}\n")).ok()?;

    Some(path)
}

fn check(
    args: &Args,
    output: &dyn Output,
    kept_out: &mut Option<OutDirectory>,
) -> Result<usize, Stop> {
    let signals = Signals::listen()
        .map_err(|error| Stop::failed("cannot listen for signals", error.to_string()))?;
    let workspace = Workspace::locate(args, &signals)?;
    let out = OutDirectory::prepare(args, &workspace)?;
    *kept_out = Some(out.clone());
    let run = Run {
        args,
        workspace,
        out,
        signals,
        output,
    };
    output.say(Line::Config {
        package: &run.workspace.package,
        seed: args.seed,
        out: run.out.path(),
    });
    cargo_mutants::require_installed(&run)?;

    let baseline = baseline::run(&run)?;
    run.signals.check()?;

    let subjects = subjects::collect(&run, &baseline)?;
    subjects.say_those_not_judged(output);
    run.signals.check()?;

    let mut judged = campaign::run(&run, &baseline, subjects.judged)?;
    judged.extend(subjects.blocked.into_iter().map(classify::blocked));
    judged.extend(subjects.excluded.into_iter().map(classify::excluded));

    report::finish(&run, &baseline, judged, &subjects.unowned)
}
