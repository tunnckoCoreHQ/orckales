//! The result of a gap check: `results.json`, `summary.md`, and the last
//! lines of the output.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use orckales_core::evidence::{PROTOCOL, PropertyRecord};
use serde::Serialize;

use super::Run;
use super::baseline::Baseline;
use super::classify::{Class, Judged};
use super::protocol::{Stop, say};
use super::subjects::Mutant;

#[derive(Serialize)]
struct Results<'a> {
    protocol: u32,
    package: &'a str,
    seed: u64,
    /// Whether an oracle file failed with no mutant active.
    provisional: bool,
    /// Whether `--only`, `--source`, or `--property` restricted the run. The
    /// counts of such a run are not the result of the package.
    partial: bool,
    counts: Counts,
    properties: &'a [PropertyRecord],
    mutants: &'a [Judged],
    unowned: &'a [Mutant],
}

#[derive(Serialize)]
struct Counts {
    mutants: usize,
    killed: usize,
    gaps: usize,
    unviable: usize,
    unowned: usize,
    by_class: BTreeMap<&'static str, usize>,
}

/// Writes the result and says it. Returns how many gaps the run found.
pub fn finish(
    run: &Run<'_>,
    baseline: &Baseline,
    mut judged: Vec<Judged>,
    unowned: &[Mutant],
) -> Result<usize, Stop> {
    judged.sort_by(|a, b| {
        (&a.mutant.file, a.mutant.line, &a.mutant.name).cmp(&(
            &b.mutant.file,
            b.mutant.line,
            &b.mutant.name,
        ))
    });
    let counts = counts(&judged, unowned);
    let restrictions = run.args.restrictions();

    let results = Results {
        protocol: PROTOCOL,
        package: &run.workspace.package,
        seed: run.args.seed,
        provisional: baseline.provisional(),
        partial: !restrictions.is_empty(),
        counts,
        properties: &baseline.properties,
        mutants: &judged,
        unowned,
    };
    let json = serde_json::to_string_pretty(&results).expect("the results are data");
    write(&run.out.join("results.json"), &json)?;

    let summary = run.out.join("summary.md");
    write(&summary, &markdown(&results, baseline, &restrictions))?;

    say_result(&results);
    say(
        "done",
        format!(
            "completed, {} gaps, report {}",
            results.counts.gaps,
            summary.display()
        ),
    );

    Ok(results.counts.gaps)
}

fn counts(judged: &[Judged], unowned: &[Mutant]) -> Counts {
    let mut by_class: BTreeMap<&'static str, usize> = BTreeMap::new();
    for one in judged {
        *by_class.entry(one.class.name()).or_default() += 1;
    }

    Counts {
        mutants: judged.len(),
        killed: judged
            .iter()
            .filter(|one| one.class == Class::Killed)
            .count(),
        gaps: judged.iter().filter(|one| one.class.is_gap()).count(),
        unviable: judged
            .iter()
            .filter(|one| one.class == Class::Unviable)
            .count(),
        unowned: unowned.len(),
        by_class,
    }
}

fn write(path: &Path, text: &str) -> Result<(), Stop> {
    std::fs::write(path, text).map_err(|error| {
        Stop::failed(
            format!("cannot write {}", path.display()),
            error.to_string(),
        )
    })
}

/// The totals, one legend line for each class of gap that is present, and
/// every gap once under its function.
fn say_result(results: &Results<'_>) {
    let counts = &results.counts;
    say(
        "summary",
        format!(
            "{} mutants in owned code: {} killed, {} gaps, {} unviable; {} unowned{}{}",
            counts.mutants,
            counts.killed,
            counts.gaps,
            counts.unviable,
            counts.unowned,
            if results.partial { " (partial)" } else { "" },
            if results.provisional {
                " (provisional)"
            } else {
                ""
            }
        ),
    );

    let gaps: Vec<&Judged> = results
        .mutants
        .iter()
        .filter(|one| one.class.is_gap())
        .collect();
    let classes: BTreeSet<Class> = gaps.iter().map(|gap| gap.class).collect();
    for class in classes {
        say("legend", format!("{}: {}", class.name(), legend(class)));
    }

    let mut place = String::new();
    for gap in gaps {
        if gap.mutant.place() != place {
            place = gap.mutant.place();
            say("function", &place);
        }
        say(
            "gap",
            format!(
                "{} L{} {} {}",
                gap.class.name(),
                gap.mutant.line,
                gap.mutant.id,
                gap.mutant.change
            ),
        );
    }
}

/// What a class of gap is and the one thing to do about it.
fn legend(class: Class) -> &'static str {
    match class {
        Class::NotObserved => {
            "No observation changed, and no unit did more work. Observe the value the code changes in the driver of its owner, and let a law compare it; or add a constructed history on which the changed code gives a different result."
        }
        Class::Unreached => {
            "No history of the owners reaches the code: the line of the mutant has no hit in the coverage of the owner tests. Add a history that reaches it: add the missing dimension to the history grammar, or add a constructed history."
        }
        Class::NotJudged => {
            "An observation changed, and every check accepted it. Make a law of the owner reject the changed observation."
        }
        Class::ExtraWork => {
            "No observation changed, and a unit did more work: the mutant lost a shortcut. Declare `work: Some(<ratio>)` on the owner, so that its work bound rejects the mutant."
        }
        Class::RandomOnlyKill => {
            "A law rejected the mutant only in the random campaign, which another seed does not repeat. Keep the counterexample as a fixed history."
        }
        Class::Crashed => {
            "Production panicked, or the test process ended, where no law judged it: a gap, not a kill. Record the panic as an observation with `caught`, and state the law that decides the outcome."
        }
        Class::FrameworkError => {
            "Only a framework check failed, such as reach, and it judges no behavior. State the law that decides the outcome, and let it reject the change."
        }
        Class::Timeout => {
            "The owner tests did not end in time. Bound their run, and let a law reject a run that does not end."
        }
        Class::Blocked => {
            "Every owner fails with no mutant active, so nothing judged the mutant. Make the owner pass, then check again."
        }
        Class::Excluded => {
            "A `mutants::skip` attribute hides owned code from cargo-mutants, so no mutant of it was judged. Remove the attribute."
        }
        Class::DoesNotApply => {
            "An authored mutant has no place in its source, or the package does not build with it, so nothing judged it. Correct the file of the mutant."
        }
        Class::Killed | Class::Unviable => "Not a gap.",
    }
}

fn markdown(results: &Results<'_>, baseline: &Baseline, restrictions: &[&str]) -> String {
    let counts = &results.counts;
    let mut lines = vec![
        format!("# Gap check of `{}`", results.package),
        String::new(),
    ];
    if results.partial {
        lines.push(format!(
            "- **Partial run.** {} restricted this run to a part of the package, so its counts are not the result of the package. Run the check without `--only`, `--source`, and `--property` for that result.",
            code_list(restrictions)
        ));
    }
    lines.extend([
        format!("- Seed: `{}`. The baseline and every mutant ran with it.", results.seed),
        match baseline.provisional() {
            false => format!("- Baseline: all {} oracle files pass.", baseline.files),
            true => format!(
                "- Baseline: {} of {} oracle files failed. This result is provisional: the blocked mutants wait for them.",
                baseline.failed_files, baseline.files
            ),
        },
        format!(
            "- Mutants in owned code: {}. Killed: {}. Gaps: {}. Unviable: {}.",
            counts.mutants, counts.killed, counts.gaps, counts.unviable
        ),
        format!("- Mutants in the selected files that no property owns: {}.", counts.unowned),
        String::new(),
        "A gap is owned production code that a mutant changed while no law rejected the change on a route that replays. There is no list of accepted gaps: close a gap with an observation, a law, a history, or a work bound, or remove the code.".to_string(),
        String::new(),
    ]);

    gaps_section(&mut lines, results.mutants);
    laws_section(&mut lines, results.mutants);
    killed_section(&mut lines, results.mutants);
    authored_section(&mut lines, results.mutants);
    unowned_section(&mut lines, results.unowned);

    lines.join("\n")
}

fn gaps_section(lines: &mut Vec<String>, judged: &[Judged]) {
    lines.push("## Gaps".to_string());
    lines.push(String::new());

    let gaps: Vec<&Judged> = judged.iter().filter(|one| one.class.is_gap()).collect();
    if gaps.is_empty() {
        lines.push("None.".to_string());
        lines.push(String::new());
        return;
    }

    let mut place = String::new();
    for gap in gaps {
        if gap.mutant.place() != place {
            place = gap.mutant.place();
            lines.push(format!("### `{place}`"));
            lines.push(String::new());
        }

        lines.push(format!(
            "- **{}** `{}` line {}: {}",
            gap.class.name(),
            gap.mutant.id,
            gap.mutant.line,
            gap.mutant.change
        ));
        if !gap.mutant.owners.is_empty() {
            lines.push(format!("  - Owners: {}", code_list(&gap.mutant.owners)));
        }
        if let Some(message) = &gap.message {
            lines.push(format!("  - {message}"));
        }
        lines.push(String::new());
    }
}

/// How many mutants each law rejected first, which shows the laws that
/// carry the suite and the laws that reject nothing.
fn laws_section(lines: &mut Vec<String>, judged: &[Judged]) {
    let mut firsts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for rejection in judged
        .iter()
        .filter(|one| one.class == Class::Killed)
        .filter_map(Judged::first_law)
    {
        *firsts
            .entry((&rejection.property, &rejection.law))
            .or_default() += 1;
    }

    lines.push("## First law to reject, by law".to_string());
    lines.push(String::new());
    if firsts.is_empty() {
        lines.push("No law rejected a mutant.".to_string());
        lines.push(String::new());
        return;
    }

    lines.push("| Property | Law | Mutants |".to_string());
    lines.push("| --- | --- | --- |".to_string());
    for ((property, law), mutants) in firsts {
        lines.push(format!("| `{property}` | {law} | {mutants} |"));
    }
    lines.push(String::new());
}

fn killed_section(lines: &mut Vec<String>, judged: &[Judged]) {
    let killed: Vec<&Judged> = judged
        .iter()
        .filter(|one| one.class == Class::Killed)
        .collect();
    if killed.is_empty() {
        return;
    }

    lines.push("## Killed mutants".to_string());
    lines.push(String::new());
    lines.push("| Mutant | Place | Change | First law to reject | In |".to_string());
    lines.push("| --- | --- | --- | --- | --- |".to_string());
    for one in killed {
        let Some(first) = one.first_law() else {
            continue;
        };
        lines.push(format!(
            "| `{}` | `{}` line {} | {} | `{}`: {} | {} |",
            one.mutant.id,
            one.mutant.place(),
            one.mutant.line,
            one.mutant.change.replace('|', "\\|"),
            first.property,
            first.law,
            first.unit
        ));
    }
    lines.push(String::new());
}

/// Every authored mutant that the run judged, with who wrote it.
fn authored_section(lines: &mut Vec<String>, judged: &[Judged]) {
    let authored: Vec<(&Judged, &str)> = judged
        .iter()
        .filter_map(|one| Some((one, one.mutant.author.as_deref()?)))
        .collect();
    if authored.is_empty() {
        return;
    }

    lines.push("## Authored mutants".to_string());
    lines.push(String::new());
    lines.push("| Mutant | Author | Place | Intent | Class |".to_string());
    lines.push("| --- | --- | --- | --- | --- |".to_string());
    for (one, author) in authored {
        lines.push(format!(
            "| `{}` | {} | `{}` line {} | {} | {} |",
            one.mutant.id,
            author.replace('|', "\\|"),
            one.mutant.place(),
            one.mutant.line,
            one.mutant.change.replace('|', "\\|"),
            one.class.name()
        ));
    }
    lines.push(String::new());
}

fn unowned_section(lines: &mut Vec<String>, unowned: &[Mutant]) {
    if unowned.is_empty() {
        return;
    }

    lines.push("## Unowned mutants".to_string());
    lines.push(String::new());
    lines.push("No property answers for this code, so nothing judged these mutants. Add the code to the `owns` of the property whose law covers it.".to_string());
    lines.push(String::new());
    for mutant in unowned {
        lines.push(format!(
            "- `{}` line {}: {}",
            mutant.place(),
            mutant.line,
            mutant.change
        ));
    }
    lines.push(String::new());
}

fn code_list(items: &[impl std::fmt::Display]) -> String {
    items
        .iter()
        .map(|item| format!("`{item}`"))
        .collect::<Vec<_>>()
        .join(", ")
}
