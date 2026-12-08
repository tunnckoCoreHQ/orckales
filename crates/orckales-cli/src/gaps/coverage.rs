//! The coverage of the owner tests with no mutant active. It tells a
//! surviving mutant that no history reaches from one that a history reaches
//! while no observation shows the change.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use orckales_core::evidence::{BASELINE_ENV, EVIDENCE_ENV};

use super::Run;
use super::baseline::Baseline;
use super::classify::{Class, Judged};
use super::process;
use super::protocol::{Stop, say};
use super::subjects::Mutant;

/// How many times the test of one owner ran each line that its coverage has
/// a record for, by file relative to the package.
type Hits = BTreeMap<String, BTreeMap<u32, u64>>;

/// Gives the class `unreached` to each `not-observed` mutant whose line no
/// history of its owners reaches. Coverage is optional: without
/// cargo-llvm-cov, or after a coverage run that fails, every mutant keeps
/// its class.
pub fn reclassify(run: &Run<'_>, baseline: &Baseline, judged: &mut [Judged]) -> Result<(), Stop> {
    let owners: BTreeSet<String> = judged
        .iter()
        .filter(|one| one.class == Class::NotObserved)
        .flat_map(|one| one.mutant.owners.iter().cloned())
        .collect();
    if owners.is_empty() {
        return Ok(());
    }

    let installed = run
        .workspace
        .cargo()
        .args(["llvm-cov", "--version"])
        .output()
        .is_ok_and(|output| output.status.success());
    // An interrupt from the terminal also ends this command, and then the
    // interrupt is the reason, not a tool that is not installed.
    run.signals.check()?;
    if !installed {
        say(
            "note",
            "cargo-llvm-cov is not installed, so the check cannot tell which not-observed mutants no history reaches; run `cargo install --locked cargo-llvm-cov`",
        );
        return Ok(());
    }

    let mut coverage = BTreeMap::new();
    for (index, owner) in owners.into_iter().enumerate() {
        let directory = run.out.join("coverage").join((index + 1).to_string());
        let Some(hits) = cover(run, baseline, &owner, &directory)? else {
            return Ok(());
        };

        coverage.insert(owner, hits);
    }

    for one in judged
        .iter_mut()
        .filter(|one| one.class == Class::NotObserved)
    {
        if unreached(&one.mutant, &coverage) {
            one.class = Class::Unreached;
            one.message = Some(message(&one.mutant));
        }
    }

    Ok(())
}

/// The coverage of the test of `owner`: a run of its own with no mutant
/// active, with the evidence environment and the seed of the baseline.
/// `None` when the run fails, after a `note` line that names its log.
fn cover(
    run: &Run<'_>,
    baseline: &Baseline,
    owner: &str,
    directory: &Path,
) -> Result<Option<Hits>, Stop> {
    std::fs::create_dir_all(directory).map_err(|error| {
        Stop::failed(
            format!("cannot create {}", directory.display()),
            error.to_string(),
        )
    })?;
    let log = directory.join("cargo-llvm-cov.log");
    let report = directory.join("lcov.info");

    let mut command = run.workspace.cargo();
    command
        .args(["llvm-cov", "test", "-p", &run.workspace.package, "--tests"])
        .args(run.args.features())
        .arg("--lcov")
        .arg("--output-path")
        .arg(&report)
        .args(["--", "--exact"])
        .args(baseline.test(owner));
    // The instrumented build has a directory of its own under `build`, so
    // that it replaces neither the build of the package nor that of the
    // mutants, and the next run uses it again.
    command
        .env("CARGO_LLVM_COV_TARGET_DIR", run.build().join("coverage"))
        .env(EVIDENCE_ENV, "1")
        .env("PROPTEST_RNG_SEED", run.args.seed.to_string())
        .env_remove(BASELINE_ENV);

    let (status, _) = process::run(command, &log, &run.signals)?;
    let lcov = match std::fs::read_to_string(&report) {
        Ok(lcov) if status.success() => lcov,
        _ => {
            say(
                "note",
                format!(
                    "the coverage run of `{owner}` failed, so the check cannot tell which not-observed mutants no history reaches; its log is {}",
                    log.display()
                ),
            );
            return Ok(None);
        }
    };
    let package = run.workspace.root.join(&run.workspace.package_dir);

    Ok(Some(hits(&lcov, &package)))
}

/// The `DA:<line>,<hits>` records of the lcov report `lcov`, for the files
/// of `package`.
fn hits(lcov: &str, package: &Path) -> Hits {
    let mut hits = Hits::new();
    let mut file = None;

    for record in lcov.lines() {
        if let Some(path) = record.strip_prefix("SF:") {
            file = Path::new(path)
                .strip_prefix(package)
                .ok()
                .and_then(Path::to_str);
            continue;
        }
        let (Some(file), Some(record)) = (file, record.strip_prefix("DA:")) else {
            continue;
        };

        let mut fields = record.split(',');
        let line = fields.next().and_then(|line| line.parse().ok());
        let count = fields.next().and_then(|count| count.parse::<u64>().ok());
        let (Some(line), Some(count)) = (line, count) else {
            continue;
        };

        *hits
            .entry(file.to_string())
            .or_default()
            .entry(line)
            .or_default() += count;
    }

    hits
}

/// Whether no history of the owners of `mutant` reaches its line: the
/// coverage of every owner has a record for the line, with no hit.
fn unreached(mutant: &Mutant, coverage: &BTreeMap<String, Hits>) -> bool {
    mutant.owners.iter().all(|owner| {
        let hits = coverage
            .get(owner)
            .and_then(|hits| hits.get(&mutant.file))
            .and_then(|lines| lines.get(&mutant.line));

        hits == Some(&0)
    })
}

fn message(mutant: &Mutant) -> String {
    let owners: Vec<String> = mutant
        .owners
        .iter()
        .map(|owner| format!("`{owner}`"))
        .collect();

    format!(
        "No history of {} reaches this code: line {} has no hit in the coverage of the owner tests. Add a history that reaches it: add the missing dimension to the history grammar, or add a constructed history.",
        owners.join(" or "),
        mutant.line
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const LCOV: &str = "\
SF:/work/fares/src/fare.rs
FN:8,fare
FNDA:6,fare
DA:8,6
DA:9,0
end_of_record
SF:/work/other/src/lib.rs
DA:9,3
end_of_record
";

    fn mutant(line: u32, owners: &[&str]) -> Mutant {
        Mutant {
            id: "m00000000".to_string(),
            name: format!("src/fare.rs:{line}:5: replace + with - in fare"),
            file: "src/fare.rs".to_string(),
            line,
            function: Some("fare".to_string()),
            change: "replace + with - in fare".to_string(),
            owners: owners.iter().map(|owner| owner.to_string()).collect(),
            author: None,
        }
    }

    fn coverage(of_owners: &[(&str, &str)]) -> BTreeMap<String, Hits> {
        of_owners
            .iter()
            .map(|(owner, lcov)| (owner.to_string(), hits(lcov, Path::new("/work/fares"))))
            .collect()
    }

    #[test]
    fn the_hits_of_a_report_are_those_of_the_files_of_the_package() {
        let hits = hits(LCOV, Path::new("/work/fares"));

        assert_eq!(
            hits,
            BTreeMap::from([("src/fare.rs".to_string(), BTreeMap::from([(8, 6), (9, 0)]))])
        );
    }

    #[test]
    fn a_line_with_no_hit_in_the_coverage_of_every_owner_is_unreached() {
        let reaching = LCOV.replace("DA:9,0", "DA:9,2");
        let coverage = coverage(&[("short-fare", LCOV), ("medium-fare", &reaching)]);

        assert!(unreached(&mutant(9, &["short-fare"]), &coverage));
        // A history of the second owner reaches the line.
        assert!(!unreached(
            &mutant(9, &["short-fare", "medium-fare"]),
            &coverage
        ));
        // Coverage has no record for the line, so it does not say.
        assert!(!unreached(&mutant(7, &["short-fare"]), &coverage));
    }
}
