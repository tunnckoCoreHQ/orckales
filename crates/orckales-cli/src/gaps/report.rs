use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use orckales_core::evidence::{PROTOCOL, PropertyRecord};
use serde::Serialize;

use super::Run;
use super::baseline::Baseline;
use super::classify::{Class, Judged};
use super::protocol::{Done, Line, Output, Stop};
use super::subjects::Mutant;

#[derive(Serialize)]
struct Results<'a> {
    protocol: u32,
    package: &'a str,
    seed: u64,
    provisional: bool,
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

    let results = Results {
        protocol: PROTOCOL,
        package: &run.workspace.package,
        seed: run.args.seed,
        provisional: baseline.provisional(),
        counts,
        properties: &baseline.properties,
        mutants: &judged,
        unowned,
    };
    let json = serde_json::to_string_pretty(&results).expect("the results are data");
    write(&run.out.results(), &json)?;

    let summary = run.out.summary();
    write(&summary, &markdown(&results, baseline))?;

    say_result(&results, run.output);
    run.output.say(Line::Done(Done::Completed {
        gaps: results.counts.gaps,
        report: &summary,
    }));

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

fn say_result(results: &Results<'_>, output: &dyn Output) {
    let counts = &results.counts;
    output.say(Line::Summary {
        mutants: counts.mutants,
        killed: counts.killed,
        gaps: counts.gaps,
        unviable: counts.unviable,
        unowned: counts.unowned,
        provisional: results.provisional,
    });

    let gaps: Vec<&Judged> = results
        .mutants
        .iter()
        .filter(|one| one.class.is_gap())
        .collect();
    let classes: BTreeSet<Class> = gaps.iter().map(|gap| gap.class).collect();
    for class in classes {
        output.say(Line::Legend(class));
    }

    let mut place = String::new();
    for gap in gaps {
        if gap.mutant.place() != place {
            place = gap.mutant.place();
            output.say(Line::Function(&place));
        }
        output.say(Line::Gap(gap));
    }
}

fn markdown(results: &Results<'_>, baseline: &Baseline) -> String {
    let counts = &results.counts;
    let mut lines = vec![
        format!("# Gap check of `{}`", results.package),
        String::new(),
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
    ];

    gaps_section(&mut lines, results.mutants);
    laws_section(&mut lines, results.mutants);
    killed_section(&mut lines, results.mutants);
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
        lines.push(format!("  - Owners: {}", code_list(&gap.mutant.owners)));
        if let Some(message) = &gap.message {
            lines.push(format!("  - {message}"));
        }
        lines.push(String::new());
    }
}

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

fn code_list(items: &[String]) -> String {
    items
        .iter()
        .map(|item| format!("`{item}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::super::protocol::Collector;
    use super::*;

    fn judged(class: Class, function: &str, line: u32) -> Judged {
        let change = format!("replace * with + in {function}");

        Judged {
            mutant: Mutant {
                id: format!("m000000{line:02}"),
                name: format!("src/parcel.rs:{line}:5: {change}"),
                file: "src/parcel.rs".to_string(),
                line,
                function: Some(function.to_string()),
                change,
                owners: vec!["parcel-fee".to_string()],
            },
            class,
            rejections: Vec::new(),
            message: None,
        }
    }

    #[test]
    fn a_result_says_its_totals_then_each_class_of_gap_then_each_gap_under_its_place() {
        let judged = [
            judged(Class::Killed, "fee", 3),
            judged(Class::NotObserved, "fee", 5),
            judged(Class::Timeout, "fee", 6),
            judged(Class::NotObserved, "cents", 9),
        ];
        let results = Results {
            protocol: PROTOCOL,
            package: "parcel",
            seed: 7,
            provisional: true,
            counts: counts(&judged, &[]),
            properties: &[],
            mutants: &judged,
            unowned: &[],
        };
        let output = Collector::default();

        say_result(&results, &output);

        assert_eq!(
            output.lines(),
            [
                "orckales: summary 4 mutants in owned code: 1 killed, 3 gaps, 0 unviable; 0 unowned (provisional)".to_string(),
                Line::Legend(Class::Timeout).to_string(),
                Line::Legend(Class::NotObserved).to_string(),
                "orckales: function src/parcel.rs#fee".to_string(),
                "orckales: gap not-observed L5 m00000005 replace * with + in fee".to_string(),
                "orckales: gap timeout L6 m00000006 replace * with + in fee".to_string(),
                "orckales: function src/parcel.rs#cents".to_string(),
                "orckales: gap not-observed L9 m00000009 replace * with + in cents".to_string(),
            ]
        );
    }
}
