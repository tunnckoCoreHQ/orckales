use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use serde::Deserialize;

use super::Run;
use super::process;
use super::protocol::Stop;
use super::source::Position;

const IGNORE_MUTANTS_TOML: &str = "--no-config";
const CARGO_TEST_ARGUMENTS: [&str; 3] = ["--", "--tests", "--no-fail-fast"];
const TEST_BINARY_ARGUMENTS: [&str; 2] = ["--", "--exact"];
const RESULTS: &str = "mutants.out";
/// cargo-mutants exits with 2 when a mutant was missed and with 3 when one
/// timed out. Both are results.
const RESULT_CODES: [i32; 3] = [0, 2, 3];
/// cargo-mutants exits with 4 when the package fails with no mutant active.
const BASELINE_FAILED: i32 = 4;

pub struct Listed {
    pub name: String,
    pub file_in_workspace: String,
    pub function: Option<String>,
    pub from: Position,
    pub to: Position,
}

impl Listed {
    pub fn change(&self) -> &str {
        change(&self.name)
    }
}

#[derive(Deserialize)]
struct ListEntry {
    name: String,
    file: String,
    function: Option<ListedFunction>,
    span: Span,
}

#[derive(Deserialize)]
struct ListedFunction {
    function_name: String,
}

#[derive(Deserialize)]
struct Span {
    start: Position,
    end: Position,
}

pub struct TestRun<'a> {
    pub mutants: &'a [String],
    pub test: Option<&'a str>,
    pub timeout: u64,
    pub directory: &'a Path,
}

pub struct Finished {
    pub name: String,
    pub ending: Ending,
    pub log: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ending {
    Tested,
    Timeout,
    Unviable,
}

impl Ending {
    pub fn with(self, other: Ending) -> Ending {
        match (self, other) {
            (Ending::Unviable, _) | (_, Ending::Unviable) => Ending::Unviable,
            (Ending::Timeout, _) | (_, Ending::Timeout) => Ending::Timeout,
            (Ending::Tested, Ending::Tested) => Ending::Tested,
        }
    }
}

#[derive(Deserialize)]
struct Outcomes {
    outcomes: Vec<Outcome>,
}

#[derive(Deserialize)]
struct Outcome {
    scenario: Scenario,
    summary: String,
    log_path: String,
}

#[derive(Deserialize)]
enum Scenario {
    Baseline,
    Mutant(ScenarioMutant),
}

#[derive(Deserialize)]
struct ScenarioMutant {
    name: String,
}

pub fn require_installed(run: &Run<'_>) -> Result<(), Stop> {
    let mut command = run.workspace.cargo();
    command.args(["mutants", "--version"]);

    let found = process::output(command, &run.signals)?.is_ok_and(|output| output.status.success());
    if found {
        return Ok(());
    }

    Err(Stop::refused(
        "cargo-mutants is not installed",
        "run `cargo install --locked cargo-mutants`",
    ))
}

pub fn list(run: &Run<'_>) -> Result<Vec<Listed>, Stop> {
    let mut command = on_the_package(run);
    command.args(["--list", "--json"]);

    let output = process::output(command, &run.signals)?
        .map_err(|error| Stop::failed("cannot start cargo-mutants", error.to_string()))?;
    if !output.status.success() {
        return Err(Stop::failed(
            "cargo-mutants cannot list the mutants",
            String::from_utf8_lossy(&output.stderr),
        ));
    }

    let entries: Vec<ListEntry> = serde_json::from_slice(&output.stdout).map_err(|error| {
        Stop::failed(
            "cannot read the mutant list of cargo-mutants",
            error.to_string(),
        )
    })?;

    Ok(entries
        .into_iter()
        .map(|entry| Listed {
            name: entry.name,
            file_in_workspace: entry.file,
            function: entry
                .function
                .map(|function| plain_path(&function.function_name)),
            from: entry.span.start,
            to: entry.span.end,
        })
        .collect())
}

pub fn test_run(run: &Run<'_>, asked: &TestRun<'_>) -> Command {
    let mut command = on_the_package(run);
    command
        .arg("--baseline=skip")
        .arg(format!("--timeout={}", asked.timeout))
        .arg("--output")
        .arg(asked.directory);
    if let Some(jobs) = run.args.jobs {
        command.arg(format!("--jobs={jobs}"));
    }
    for name in asked.mutants {
        command.arg("--re").arg(only(name));
    }
    command
        .args(CARGO_TEST_ARGUMENTS)
        .args(TEST_BINARY_ARGUMENTS)
        .args(asked.test);

    command
}

pub fn finished(directory: &Path, waiting: &[String]) -> Vec<Finished> {
    let results = directory.join(RESULTS);
    let Ok(text) = std::fs::read_to_string(results.join("outcomes.json")) else {
        return Vec::new();
    };
    // cargo-mutants rewrites the file after each mutant. A read in the middle
    // of a write is not JSON, and the next read is.
    let Ok(outcomes) = serde_json::from_str::<Outcomes>(&text) else {
        return Vec::new();
    };

    outcomes
        .outcomes
        .into_iter()
        .filter_map(|outcome| {
            let Scenario::Mutant(scenario) = outcome.scenario else {
                return None;
            };
            if !waiting.contains(&scenario.name) {
                return None;
            }

            let ending = match outcome.summary.as_str() {
                "Timeout" => Ending::Timeout,
                "Unviable" => Ending::Unviable,
                _ => Ending::Tested,
            };
            let log = std::fs::read_to_string(results.join(&outcome.log_path)).ok()?;

            Some(Finished {
                name: scenario.name,
                ending,
                log,
            })
        })
        .collect()
}

pub fn has_results(status: ExitStatus) -> bool {
    status
        .code()
        .is_some_and(|code| RESULT_CODES.contains(&code))
}

pub fn copy_build_failure(run: &Run<'_>, mutant: &str) -> Result<Option<String>, Stop> {
    let mut command = on_the_package(run);
    command
        .arg("--check")
        .arg("--output")
        .arg(run.out.join("copy-check"))
        .arg("--re")
        .arg(only(mutant));

    let check = process::run(command, &run.out.join("copy-check.log"), &run.signals)?;
    let copy_builds = check.status.code() != Some(BASELINE_FAILED);

    Ok((!copy_builds).then_some(check.output))
}

fn on_the_package(run: &Run<'_>) -> Command {
    let mut command = run.workspace.cargo();
    command
        .args([
            "mutants",
            "-p",
            &run.workspace.package,
            "--colors=never",
            IGNORE_MUTANTS_TOML,
        ])
        .args(run.args.features());

    let one_job_at_a_time = run.args.jobs.unwrap_or(1) <= 1;
    if one_job_at_a_time {
        command.env("CARGO_TARGET_DIR", shared_build_directory(run));
    }

    command
}

fn shared_build_directory(run: &Run<'_>) -> PathBuf {
    run.out.join("build")
}

fn change(name: &str) -> &str {
    match name.split_once(": ") {
        Some((_place, change)) => change,
        None => name,
    }
}

fn plain_path(function_name: &str) -> String {
    let implemented = function_name.strip_prefix("<impl ").and_then(|rest| {
        let end = closing_angle(rest)?;
        let (header, tail) = rest.split_at(end);
        let subject = header.rsplit(" for ").next().unwrap_or(header);

        Some(format!("{subject}{}", &tail[1..]))
    });
    let path = implemented.as_deref().unwrap_or(function_name);

    let mut plain = String::new();
    let mut depth = 0usize;
    for character in path.chars() {
        match character {
            '<' => depth += 1,
            '>' => depth = depth.saturating_sub(1),
            _ if depth == 0 => plain.push(character),
            _ => {}
        }
    }

    plain
}

fn closing_angle(text: &str) -> Option<usize> {
    let mut depth = 1usize;
    for (index, character) in text.char_indices() {
        match character {
            '<' => depth += 1,
            '>' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return Some(index);
        }
    }

    None
}

fn only(name: &str) -> String {
    format!("^{}$", escape(name))
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        if r"\.+*?()|[]{}^$#&-~".contains(character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }

    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_function_path_drops_generics_and_trait_impl_headers() {
        assert_eq!(plain_path("is_slug"), "is_slug");
        assert_eq!(plain_path("Memo<K, V>::get"), "Memo::get");
        assert_eq!(plain_path("<impl Display for Slug<T>>::fmt"), "Slug::fmt");
        assert_eq!(plain_path("<impl Memo<K, V>>::touch"), "Memo::touch");
    }

    #[test]
    fn a_change_is_the_name_of_a_mutant_without_its_place() {
        assert_eq!(
            change("src/slug.rs:23:9: replace is_slug -> bool with true"),
            "replace is_slug -> bool with true"
        );
        assert_eq!(change("no place"), "no place");
    }

    #[test]
    fn a_mutant_name_becomes_a_pattern_that_matches_only_itself() {
        assert_eq!(
            escape("src/memo.rs:23:9: replace Memo<K, V>::get -> V with Default::default()"),
            r"src/memo\.rs:23:9: replace Memo<K, V>::get \-> V with Default::default\(\)"
        );
        assert_eq!(
            escape("replace || with && in is_slug"),
            r"replace \|\| with \&\& in is_slug"
        );
        assert_eq!(
            escape("replace += with *= in width"),
            r"replace \+= with \*= in width"
        );
    }

    #[test]
    fn a_mutant_that_no_owner_built_is_unviable_and_a_timeout_outlasts_a_test() {
        assert_eq!(Ending::Tested.with(Ending::Tested), Ending::Tested);
        assert_eq!(Ending::Tested.with(Ending::Timeout), Ending::Timeout);
        assert_eq!(Ending::Timeout.with(Ending::Tested), Ending::Timeout);
        assert_eq!(Ending::Timeout.with(Ending::Unviable), Ending::Unviable);
        assert_eq!(Ending::Unviable.with(Ending::Tested), Ending::Unviable);
    }
}
