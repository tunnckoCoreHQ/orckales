mod authored;
mod baseline;
mod campaign;
mod cargo_mutants;
mod classify;
mod coverage;
mod journal;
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

use self::campaign::Progress;
use self::out::OutDirectory;
use self::process::Signals;
use self::protocol::{
    Done, EXIT_ERROR, EXIT_GAPS, EXIT_REFUSED, Line, Note, Output, StandardOutput, Stop, exit,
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

pub struct Run<'a> {
    pub args: &'a Args,
    pub workspace: Workspace,
    pub out: OutDirectory,
    pub signals: Signals,
    pub output: &'a dyn Output,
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
        restrictions: &args.restrictions(),
    });
    if let Some(file) = journal::recover(run.out.path())? {
        output.say(Line::Note(Note::RestoredFromTheJournal { file: &file }));
    }
    let authored = match &args.mutants {
        Some(directory) => authored::load(directory, &run.workspace)?,
        None => Vec::new(),
    };
    cargo_mutants::require_installed(&run)?;

    let baseline = baseline::run(&run)?;
    run.signals.check()?;

    let subjects = subjects::collect(&run, &baseline, &authored)?;
    subjects.say_those_not_judged(output);
    run.signals.check()?;

    let mut progress = Progress::new(subjects.judged.len() + subjects.authored.len(), output);
    campaign::run(&run, &baseline, subjects.judged, &mut progress)?;
    authored::run(&run, &baseline, subjects.authored, &mut progress)?;

    let mut judged = progress.judged;
    coverage::reclassify(&run, &baseline, &mut judged)?;
    judged.extend(subjects.blocked.into_iter().map(classify::blocked));
    judged.extend(subjects.excluded.into_iter().map(classify::excluded));

    report::finish(&run, &baseline, judged, &subjects.unowned)
}
