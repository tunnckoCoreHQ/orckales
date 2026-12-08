//! `cargo orckales`: the gap check, the lints, and the agent skills of
//! Orckales.

mod docs;
mod document;
mod gaps;
mod lint;
mod skill;

use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cargo", bin_name = "cargo")]
enum Cargo {
    /// Oracle testing for Rust: the gap check, the lints, and the agent
    /// skills
    #[command(subcommand, version)]
    Orckales(Command),
}

#[derive(Subcommand)]
enum Command {
    /// Find the owned production code that can change with no law rejecting
    /// the change
    Gaps(gaps::Args),
    /// Print or write the agent skills of this release
    Skill(skill::Args),
    /// List or print the reference documents of this release
    Docs(docs::Args),
    /// Run the oracle lints on a package
    Lint(lint::Args),
}

fn main() -> ExitCode {
    let command = match Cargo::try_parse() {
        Ok(Cargo::Orckales(command)) => command,
        Err(error) => return usage(error),
    };

    match command {
        Command::Gaps(args) => gaps::run(args),
        Command::Skill(args) => skill::run(args),
        Command::Docs(args) => docs::run(args),
        Command::Lint(args) => lint::run(args),
    }
}

/// A gap check that cannot read its arguments still ends with the lines of
/// its protocol. Help, a version, and the other commands print as clap does.
fn usage(error: clap::Error) -> ExitCode {
    let for_gaps = std::env::args()
        .nth(2)
        .is_some_and(|command| command == "gaps");
    if !for_gaps || !error.use_stderr() {
        error.exit();
    }

    let message = error.to_string();
    let cause = message
        .lines()
        .next()
        .unwrap_or("the arguments are not valid");

    gaps::refuse(
        cause.trim_start_matches("error: "),
        "run `cargo orckales gaps --help`",
    )
}
