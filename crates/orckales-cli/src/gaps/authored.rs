//! Authored mutants: wrong implementations that a person or an agent wrote
//! as patches, for the mistakes that cargo-mutants does not make.
//!
//! cargo-mutants cannot apply a patch, so the check applies each one itself:
//! in place in the package, one at a time, after the runs of cargo-mutants.
//! It judges an applied mutant as those runs judge theirs.

use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use orckales_core::evidence::{self, BASELINE_ENV, EVIDENCE_ENV, Record};
use serde::Deserialize;

use super::Run;
use super::baseline::Baseline;
use super::campaign::{self, Progress};
use super::cargo_mutants::Ending;
use super::classify::{self, Judged, classify};
use super::journal::Applied;
use super::process::{self, Running};
use super::protocol::Stop;
use super::subjects::Subject;
use super::workspace::Workspace;

/// The start of the id of every authored mutant.
pub const ID_PREFIX: &str = "authored:";

/// One authored mutant, as its file gives it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Authored {
    pub id: String,
    /// The file to change, relative to the package.
    pub source: String,
    /// The text that occurs exactly once in `source`.
    pub find: String,
    /// The wrong code that takes the place of `find`.
    pub replace: String,
    /// What the mutant gets wrong, in words.
    pub intent: String,
    pub author: String,
}

/// Where an authored mutant changes its source file.
pub struct Place {
    /// The text of the file.
    pub original: String,
    /// The text of the file with `replace` in the place of `find`.
    pub patched: String,
    /// The line where the changed code starts, counted from 1.
    pub line: u32,
}

impl Authored {
    /// The place of the mutant in the package at `package`, or the
    /// correction when it has none.
    pub fn place(&self, package: &Path) -> Result<Place, String> {
        let source = &self.source;
        let original = std::fs::read_to_string(package.join(source)).map_err(|error| {
            format!(
                "Name a text file of the package in the `source` of this authored mutant, relative to the package: `{source}` cannot be read ({error})."
            )
        })?;

        let once = "Update the `find` text of this authored mutant so that it occurs exactly once in the source.";
        let Some(at) = original.find(&self.find) else {
            return Err(format!("{once} It does not occur in `{source}`."));
        };
        let after = at + self.find.chars().next().map_or(0, char::len_utf8);
        if original[after..].contains(&self.find) {
            return Err(format!("{once} It occurs more than once in `{source}`."));
        }

        let end = at + self.find.len();
        let patched = format!("{}{}{}", &original[..at], self.replace, &original[end..]);
        let code = end - self.find.trim_start().len();
        let line = original[..code].matches('\n').count() as u32 + 1;

        Ok(Place {
            original,
            patched,
            line,
        })
    }
}

/// An authored mutant of the run, with its owners.
pub struct Placed {
    pub mutant: Subject,
    pub authored: Authored,
    /// The correction, when the mutant has no place in its source.
    pub misplaced: Option<String>,
}

/// Reads the authored mutants of `directory`: one from each `*.json` file,
/// in the order of the file names.
pub fn load(directory: &Path, workspace: &Workspace) -> Result<Vec<Authored>, Stop> {
    let no_mutants = |reason: String| {
        Stop::refused(
            format!("--mutants names {}, {reason}", directory.display()),
            "give the directory that holds the authored mutants, one `*.json` file for each",
        )
    };

    let entries = std::fs::read_dir(directory)
        .map_err(|error| no_mutants(format!("which is not a directory to read: {error}")))?;
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect();
    files.sort();
    if files.is_empty() {
        return Err(no_mutants("which holds no `*.json` file".to_string()));
    }

    let mut mutants = Vec::new();
    let mut names: BTreeMap<String, String> = BTreeMap::new();
    for file in files {
        let name = file
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let mutant = read(&file, &name, workspace)?;

        if let Some(first) = names.insert(mutant.id.clone(), name.clone()) {
            return Err(Stop::refused(
                format!("{first} and {name} both have the id \"{}\"", mutant.id),
                "give each authored mutant an id of its own",
            ));
        }
        mutants.push(mutant);
    }

    Ok(mutants)
}

/// The authored mutant of the file `file`, which the output calls `name`.
fn read(file: &Path, name: &str, workspace: &Workspace) -> Result<Authored, Stop> {
    let not_one = |reason: String| {
        Stop::refused(
            format!("{name} is not an authored mutant: {reason}"),
            "write it as one JSON object with the text fields `id`, `source`, `find`, `replace`, `intent`, and `author`, none empty, and no other field",
        )
    };

    let text = std::fs::read_to_string(file).map_err(|error| not_one(error.to_string()))?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|error| not_one(format!("it is not JSON: {error}")))?;
    if !value.is_object() {
        return Err(not_one("it is not a JSON object".to_string()));
    }
    let mut mutant: Authored =
        serde_json::from_value(value).map_err(|error| not_one(error.to_string()))?;

    let fields = [
        ("id", &mutant.id),
        ("source", &mutant.source),
        ("find", &mutant.find),
        ("replace", &mutant.replace),
        ("intent", &mutant.intent),
        ("author", &mutant.author),
    ];
    if let Some((field, _)) = fields.iter().find(|(_, text)| text.is_empty()) {
        return Err(not_one(format!("the field `{field}` is empty")));
    }
    // The output names these three on one line each.
    let one_line = [fields[1], fields[4], fields[5]];
    if let Some((field, _)) = one_line
        .iter()
        .find(|(_, text)| text.chars().any(char::is_control))
    {
        return Err(not_one(format!(
            "the field `{field}` has a line break or another control character"
        )));
    }

    let plain = |character: char| character.is_ascii_alphanumeric() || "-_".contains(character);
    if !mutant.id.chars().all(plain) {
        return Err(Stop::refused(
            format!(
                "{name}: the id {:?} has a character other than a letter, a digit, `-`, and `_`",
                mutant.id
            ),
            "write the id with those characters only: `--only` and the directory of its logs name the mutant by it",
        ));
    }
    if mutant.find == mutant.replace {
        return Err(Stop::refused(
            format!(
                "{name}: `find` and `replace` are the same text, so the mutant changes nothing"
            ),
            "write in `replace` the wrong code that takes the place of `find`",
        ));
    }
    let Some(source) = inside(&mutant.source) else {
        return Err(Stop::refused(
            format!(
                "{name}: `source` is {}, which leaves package {}",
                mutant.source, workspace.package
            ),
            "write the path relative to the package, such as src/lib.rs",
        ));
    };
    mutant.source = source;

    Ok(mutant)
}

/// `source` as the check names a file of the package, without `.` and `..`
/// parts. There is none for a path that leaves the package.
fn inside(source: &str) -> Option<String> {
    let mut parts = Vec::new();
    for component in Path::new(source).components() {
        match component {
            Component::Normal(part) => parts.push(part.to_str()?),
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }

    Some(parts.join("/"))
}

/// Applies each mutant of `mutants` in place and judges it with the test of
/// each of its owners, then gives the source file its content back.
pub fn run(
    run: &Run<'_>,
    baseline: &Baseline,
    mutants: Vec<Placed>,
    progress: &mut Progress<'_>,
) -> Result<(), Stop> {
    for one in mutants {
        run.signals.check()?;

        let judged = match one.misplaced {
            Some(correction) => classify::does_not_apply(one.mutant, correction),
            None => judge(run, baseline, one.mutant, &one.authored, progress)?,
        };
        progress.push(judged);
    }

    Ok(())
}

/// The class of one mutant that had a place when the check looked for its
/// owners. The source file holds the mutant only inside this function.
fn judge(
    run: &Run<'_>,
    baseline: &Baseline,
    mutant: Subject,
    authored: &Authored,
    progress: &mut Progress<'_>,
) -> Result<Judged, Stop> {
    let package = run.workspace.root.join(&run.workspace.package_dir);
    let place = match authored.place(&package) {
        Ok(place) => place,
        Err(correction) => return Ok(classify::does_not_apply(mutant, correction)),
    };
    let logs = run.out.path().join("authored").join(&authored.id);
    std::fs::create_dir_all(&logs).map_err(|error| {
        Stop::failed(
            format!("cannot create {}", logs.display()),
            error.to_string(),
        )
    })?;
    let owners: Vec<&str> = mutant
        .owners
        .iter()
        .map(String::as_str)
        .filter(|owner| baseline.judging(owner).next().is_some())
        .collect();

    let file = package.join(&authored.source);
    let applied = Applied::apply(run.out.path(), &file, place.original, &place.patched)?;

    let build_log = logs.join("build.log");
    if !builds(run, &build_log, owners[0], progress)? {
        applied.restore()?;

        let correction = format!(
            "Correct the `replace` text of this authored mutant so that the package builds with it. The build errors are in {}.",
            build_log.display()
        );
        return Ok(classify::does_not_apply(mutant, correction));
    }

    let mut ending = Ending::Tested;
    let mut records = Vec::new();
    for (index, owner) in owners.iter().enumerate() {
        let log = logs.join(format!("test-{}.log", index + 1));
        let (ended, seen) = test(run, baseline, owner, &log, progress)?;

        ending = campaign::of_every_owner(ending, ended);
        records.extend(seen);
    }
    applied.restore()?;

    Ok(classify(mutant, ending, &records, baseline))
}

/// Whether the tests of the package build with the mutant in place: with
/// the cargo command of the baseline, in its target directory. The build
/// directory of cargo-mutants is not for this build. Cargo decides by
/// modification times whether a build is still good, and a directory that
/// the copies of cargo-mutants and the package itself share can give the
/// build of the one for the build of the other.
fn builds(
    run: &Run<'_>,
    log: &Path,
    owner: &str,
    progress: &mut Progress<'_>,
) -> Result<bool, Stop> {
    let mut command = run.cargo_test();
    command.arg("--no-run");

    // The time limit is for the test of an owner. A build has none.
    let status = Running::start(command, log)?.wait_within(&run.signals, Duration::MAX, || {
        progress.busy(owner);
    })?;

    Ok(status.is_some_and(|status| status.success()))
}

/// Runs the test of `owner` alone, as a run of cargo-mutants runs it: with
/// the evidence environment, the seed, and the time limit of the baseline.
fn test(
    run: &Run<'_>,
    baseline: &Baseline,
    owner: &str,
    log: &Path,
    progress: &mut Progress<'_>,
) -> Result<(Ending, Vec<Record>), Stop> {
    let mut command = run.cargo_test();
    command
        .args(["--no-fail-fast", "--", "--exact"])
        .args(baseline.test(owner))
        .env(EVIDENCE_ENV, "1")
        .env(BASELINE_ENV, &baseline.records)
        .env("PROPTEST_RNG_SEED", run.args.seed.to_string());
    let limit = Duration::from_secs(campaign::time_limit(run, baseline));

    let status = Running::start(command, log)?.wait_within(&run.signals, limit, || {
        progress.busy(owner);
    })?;
    let ending = match status {
        Some(_) => Ending::Tested,
        None => Ending::Timeout,
    };

    Ok((ending, evidence::read(&process::read(log)?)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mutant(find: &str, replace: &str) -> Authored {
        Authored {
            id: "sample".to_string(),
            source: "fee.rs".to_string(),
            find: find.to_string(),
            replace: replace.to_string(),
            intent: "a sample".to_string(),
            author: "the tests".to_string(),
        }
    }

    fn place(text: &str, find: &str, replace: &str) -> Result<Place, String> {
        let package = tempfile::tempdir().unwrap();
        std::fs::write(package.path().join("fee.rs"), text).unwrap();

        mutant(find, replace).place(package.path())
    }

    #[test]
    fn the_patch_takes_the_place_of_the_one_occurrence() {
        let text = "fn base() -> u64 {\n    500\n}\n\nfn fee() -> u64 {\n    base() + 1\n}\n";

        let place = place(text, "base() + 1", "base()").unwrap();

        assert_eq!(place.original, text);
        assert_eq!(
            place.patched,
            "fn base() -> u64 {\n    500\n}\n\nfn fee() -> u64 {\n    base()\n}\n"
        );
        assert_eq!(place.line, 6);
    }

    #[test]
    fn the_line_is_where_the_changed_code_starts() {
        let text = "fn fee() -> u64 {\n    let base = 500;\n\n    base + 1\n}\n";

        // The text to find starts with the end of line 2.
        let place = place(text, "\n\n    base + 1", "\n    base").unwrap();

        assert_eq!(place.line, 4);
    }

    #[test]
    fn a_text_that_does_not_occur_exactly_once_has_no_place() {
        let text = "fn fee() -> u64 { 1 + 1 + 1 }\n";
        let once = "Update the `find` text of this authored mutant so that it occurs exactly once in the source.";

        let absent = place(text, "2 + 2", "4").err().unwrap();
        assert_eq!(absent, format!("{once} It does not occur in `fee.rs`."));

        // Two occurrences that share a character are two occurrences.
        let twice = place(text, "1 + 1", "2").err().unwrap();
        assert_eq!(
            twice,
            format!("{once} It occurs more than once in `fee.rs`.")
        );
    }

    #[test]
    fn a_source_that_is_no_file_has_no_place() {
        let package = tempfile::tempdir().unwrap();

        let correction = mutant("a", "b").place(package.path()).err().unwrap();

        assert!(
            correction.starts_with("Name a text file of the package in the `source`"),
            "{correction}"
        );
    }

    #[test]
    fn a_source_stays_in_the_package() {
        assert_eq!(inside("src/lib.rs").as_deref(), Some("src/lib.rs"));
        assert_eq!(inside("./src/../src/lib.rs").as_deref(), Some("src/lib.rs"));

        assert_eq!(inside("../lib.rs"), None);
        assert_eq!(inside("src/../../lib.rs"), None);
        assert_eq!(inside("/etc/hosts"), None);
    }
}
