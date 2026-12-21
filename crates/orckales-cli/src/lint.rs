use std::path::PathBuf;
use std::process::{Command, ExitCode};

use crate::gaps::protocol::{EXIT_ERROR, EXIT_REFUSED, exit};

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");
const TAG: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const LINTS: &str = "crates/orckales-lints";

#[derive(clap::Args)]
pub struct Args {
    /// The Cargo.toml of the workspace or of one of its packages
    #[arg(long, value_name = "PATH")]
    manifest_path: Option<PathBuf>,

    /// The package to lint. Default: every package of the workspace
    #[arg(short, long, value_name = "NAME")]
    package: Option<String>,

    /// A directory that holds the lints, in place of the ones of this
    /// release
    #[arg(long, value_name = "DIR")]
    lints: Option<PathBuf>,
}

pub fn run(args: Args) -> ExitCode {
    if let Some(missing) = missing_tool() {
        eprintln!("orckales: {missing} is not installed");
        eprintln!("orckales: fix: run `cargo install --locked cargo-dylint dylint-link`");
        return exit(EXIT_REFUSED);
    }

    match command(&args).status() {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(_) => ExitCode::from(1),
        Err(error) => {
            eprintln!("orckales: cannot run cargo dylint: {error}");
            exit(EXIT_ERROR)
        }
    }
}

fn missing_tool() -> Option<&'static str> {
    let runs = |program: &str, arguments: &[&str]| {
        Command::new(program)
            .args(arguments)
            .output()
            .is_ok_and(|output| output.status.success())
    };

    if !runs("cargo", &["dylint", "--version"]) {
        return Some("cargo-dylint");
    }
    if !runs("dylint-link", &["--version"]) {
        return Some("dylint-link");
    }

    None
}

fn command(args: &Args) -> Command {
    let mut command = Command::new("cargo");
    command.arg("dylint");

    match &args.lints {
        Some(directory) => command.arg("--path").arg(directory),
        None => command.args(["--git", REPOSITORY, "--tag", TAG, "--pattern", LINTS]),
    };
    if let Some(manifest) = &args.manifest_path {
        command.arg("--manifest-path").arg(manifest);
    }
    match &args.package {
        Some(package) => command.args(["--package", package, "--no-deps"]),
        None => command.arg("--workspace"),
    };
    command.args(["--", "--all-targets"]);

    command
}
