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
        Err(error) if rejects_arguments_of_gaps(&error) => return gaps::refuse_arguments(&error),
        Err(error) => error.exit(),
    };

    match command {
        Command::Gaps(args) => gaps::run(args),
        Command::Skill(args) => skill::run(args),
        Command::Docs(args) => docs::run(args),
        Command::Lint(args) => lint::run(args),
    }
}

fn rejects_arguments_of_gaps(error: &clap::Error) -> bool {
    let for_gaps = std::env::args()
        .nth(2)
        .is_some_and(|command| command == "gaps");
    let is_help_or_version = !error.use_stderr();

    for_gaps && !is_help_or_version
}
// Test of the PR checks. Not for merge.
