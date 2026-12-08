use std::collections::BTreeSet;

use orckales_core::evidence::Fnv1a;
use serde::Serialize;

use super::Run;
use super::baseline::Baseline;
use super::cargo_mutants::{self, Listed};
use super::ownership::{self, Ownership, Place};
use super::protocol::{Line, Note, Output, Stop};
use super::source::Source;

const ID_OF_A_MUTANT: char = 'm';
const ID_OF_HIDDEN_CODE: char = 'x';

#[derive(Clone, Debug, Serialize)]
pub struct Subject {
    pub id: String,
    pub name: String,
    pub file: String,
    pub line: u32,
    pub function: Option<String>,
    pub change: String,
    pub owners: Vec<String>,
}

impl Subject {
    pub fn place(&self) -> String {
        match &self.function {
            Some(function) => format!("{}#{function}", self.file),
            None => self.file.clone(),
        }
    }

    pub fn judging_owners<'m>(
        &'m self,
        judges: &'m impl Fn(&str) -> bool,
    ) -> impl Iterator<Item = &'m str> {
        self.owners
            .iter()
            .map(String::as_str)
            .filter(|owner| judges(owner))
    }
}

#[derive(Default)]
pub struct Subjects {
    pub judged: Vec<Subject>,
    pub blocked: Vec<Subject>,
    pub unowned: Vec<Subject>,
    pub excluded: Vec<Subject>,
    pub probe_only: usize,
}

impl Subjects {
    pub fn say_those_not_judged(&self, output: &dyn Output) {
        for mutant in &self.unowned {
            output.say(Line::Note(Note::Unowned(mutant)));
        }
        for mutant in &self.blocked {
            output.say(Line::Blocked(mutant));
        }
        for hidden in &self.excluded {
            output.say(Line::Excluded(hidden));
        }
        if self.probe_only > 0 {
            output.say(Line::Note(Note::ProbeOnly {
                mutants: self.probe_only,
            }));
        }
    }
}

struct Checked<'a> {
    files: &'a BTreeSet<String>,
    source: &'a Source,
    ownership: &'a Ownership<'a>,
}

pub fn collect(run: &Run<'_>, baseline: &Baseline) -> Result<Subjects, Stop> {
    let workspace = &run.workspace;
    let entries = ownership::entries(&baseline.properties, workspace)?;

    let listed = cargo_mutants::list(run)?;
    let entry_files: BTreeSet<&str> = entries.iter().map(|entry| entry.file.as_str()).collect();
    let source = Source::read(&workspace.package_root(), &entry_files);
    for (file, reason) in &source.unread {
        run.output.say(Line::Note(Note::Unread { file, reason }));
    }
    let ownership = Ownership::new(&entries, &source);

    let files = checked_files(run, &ownership)?;
    let checked = Checked {
        files: &files,
        source: &source,
        ownership: &ownership,
    };
    let in_the_package = listed.iter().filter_map(|listed| {
        let file = workspace.in_package(&listed.file_in_workspace)?;

        Some((listed, file))
    });
    let subjects = checked.sort(in_the_package, |owner| baseline.judges(owner));

    checked.note_paths_without_a_mutant(&subjects, run.output);

    Ok(subjects)
}

fn checked_files(run: &Run<'_>, ownership: &Ownership<'_>) -> Result<BTreeSet<String>, Stop> {
    if run.args.sources.is_empty() {
        return Ok(ownership.files().into_iter().map(str::to_string).collect());
    }

    let written: BTreeSet<&str> = run.args.sources.iter().map(String::as_str).collect();

    written
        .into_iter()
        .map(|written| run.workspace.require_file(written, "--source names"))
        .collect()
}

impl Checked<'_> {
    fn sort<'l>(
        &self,
        listed: impl Iterator<Item = (&'l Listed, &'l str)>,
        judges: impl Fn(&str) -> bool,
    ) -> Subjects {
        let mut subjects = Subjects::default();
        for (listed, file) in listed {
            if !self.files.contains(file) {
                continue;
            }
            if self.source.in_probe(file, listed.from, listed.to) {
                subjects.probe_only += 1;
                continue;
            }

            let mutant = self.mutant(listed, file);
            if mutant.owners.is_empty() {
                subjects.unowned.push(mutant);
            } else if mutant.judging_owners(&judges).next().is_some() {
                subjects.judged.push(mutant);
            } else {
                subjects.blocked.push(mutant);
            }
        }
        subjects.excluded = self.hidden_code();

        subjects
    }

    fn mutant(&self, listed: &Listed, file: &str) -> Subject {
        let owners = self.ownership.owners(&Place {
            file,
            line: listed.from.line,
            function: listed.function.as_deref(),
        });

        Subject {
            id: id(ID_OF_A_MUTANT, &listed.name),
            name: listed.name.clone(),
            file: file.to_string(),
            line: listed.from.line,
            function: listed.function.clone(),
            change: listed.change().to_string(),
            owners: owners.into_iter().map(str::to_string).collect(),
        }
    }

    fn hidden_code(&self) -> Vec<Subject> {
        self.source
            .skips
            .iter()
            .filter(|skip| self.files.contains(&skip.file))
            .filter_map(|skip| {
                let hidden = self.ownership.hidden_by(skip)?;
                let name = format!("{}:{}: mutants::skip", skip.file, skip.line);

                Some(Subject {
                    id: id(ID_OF_HIDDEN_CODE, &name),
                    name,
                    file: skip.file.clone(),
                    line: skip.line,
                    function: hidden.function.map(str::to_string),
                    change: "`mutants::skip` hides this code from the check".to_string(),
                    owners: hidden.owners.into_iter().map(str::to_string).collect(),
                })
            })
            .collect()
    }

    fn note_paths_without_a_mutant(&self, subjects: &Subjects, output: &dyn Output) {
        let places: Vec<Place<'_>> = subjects
            .judged
            .iter()
            .chain(&subjects.blocked)
            .map(|mutant| Place {
                file: &mutant.file,
                line: mutant.line,
                function: mutant.function.as_deref(),
            })
            .collect();

        for entry in self.ownership.paths_that_name_none_of(&places, self.files) {
            output.say(Line::Note(Note::PathWithoutMutant {
                property: entry.property,
                file: &entry.file,
                path: entry.path.unwrap_or_default(),
            }));
        }
    }
}

fn id(kind: char, name: &str) -> String {
    let mut hash = Fnv1a::default();
    hash.write(name.as_bytes());

    format!("{kind}{:08x}", hash.finish() >> 32)
}

#[cfg(test)]
mod tests {
    use super::super::ownership::Entry;
    use super::super::protocol::Collector;
    use super::super::source::Position;
    use super::*;

    const PARCEL: &str = "\
use orckales_core::work;

pub fn fee(grams: u64) -> u64 {
    work::add(grams + 1);
    grams * 2
}

pub fn cents(euros: u64) -> u64 {
    euros * 100
}

#[mutants::skip]
pub fn label(id: u64) -> String {
    id.to_string()
}
";

    fn listed(function: &str, line: u32, columns: (u32, u32), change: &str) -> Listed {
        Listed {
            name: format!("src/parcel.rs:{line}:{}: {change}", columns.0),
            file_in_workspace: "parcel/src/parcel.rs".to_string(),
            function: Some(function.to_string()),
            from: Position {
                line,
                column: columns.0,
            },
            to: Position {
                line,
                column: columns.1,
            },
        }
    }

    fn sorted(files: &[&str], judging: &[&str]) -> Subjects {
        let source = Source::of([("src/parcel.rs".to_string(), PARCEL.to_string())]);
        let entries = [
            Entry {
                property: "parcel-fee",
                file: "src/parcel.rs".to_string(),
                path: Some("fee"),
            },
            Entry {
                property: "parcel-label",
                file: "src/parcel.rs".to_string(),
                path: Some("label"),
            },
        ];
        let ownership = Ownership::new(&entries, &source);
        let files: BTreeSet<String> = files.iter().map(|file| file.to_string()).collect();
        let checked = Checked {
            files: &files,
            source: &source,
            ownership: &ownership,
        };
        let listed = [
            listed("fee", 5, (5, 14), "replace * with + in fee"),
            listed("fee", 4, (21, 22), "replace + with - in fee"),
            listed("cents", 9, (5, 16), "replace * with + in cents"),
        ];

        checked.sort(
            listed.iter().map(|listed| (listed, "src/parcel.rs")),
            |owner| judging.contains(&owner),
        )
    }

    fn changes(mutants: &[Subject]) -> Vec<&str> {
        mutants
            .iter()
            .map(|mutant| mutant.change.as_str())
            .collect()
    }

    #[test]
    fn a_mutant_id_comes_from_its_name() {
        let name = "src/slug.rs:23:9: replace is_slug -> bool with true";

        assert_eq!(id(ID_OF_A_MUTANT, name), id(ID_OF_A_MUTANT, name));
        assert_ne!(
            id(ID_OF_A_MUTANT, name),
            id(
                ID_OF_A_MUTANT,
                "src/slug.rs:23:9: replace is_slug -> bool with false"
            )
        );
        assert_ne!(id(ID_OF_A_MUTANT, name), id(ID_OF_HIDDEN_CODE, name));
        assert_eq!(id(ID_OF_A_MUTANT, name).len(), 9);
    }

    #[test]
    fn an_id_keeps_its_value_between_releases() {
        assert_eq!(
            id(
                ID_OF_A_MUTANT,
                "src/cart.rs:7:5: replace total -> u64 with 0"
            ),
            "m05c09454"
        );
        assert_eq!(
            id(ID_OF_HIDDEN_CODE, "src/cart.rs:16: mutants::skip"),
            "xc813aa45"
        );
    }

    #[test]
    fn each_mutant_of_a_checked_file_goes_to_one_list() {
        let subjects = sorted(&["src/parcel.rs"], &["parcel-fee"]);

        assert_eq!(changes(&subjects.judged), ["replace * with + in fee"]);
        assert_eq!(subjects.judged[0].owners, ["parcel-fee"]);
        assert_eq!(subjects.judged[0].place(), "src/parcel.rs#fee");
        assert_eq!(changes(&subjects.unowned), ["replace * with + in cents"]);
        assert_eq!(subjects.probe_only, 1);
        assert!(subjects.blocked.is_empty());

        let [hidden] = subjects.excluded.as_slice() else {
            panic!("one attribute hides owned code");
        };
        assert_eq!(hidden.owners, ["parcel-label"]);
        assert_eq!(hidden.place(), "src/parcel.rs#label");
        assert_eq!(hidden.line, 12);
        assert!(hidden.id.starts_with(ID_OF_HIDDEN_CODE));
    }

    #[test]
    fn a_mutant_whose_owners_judge_nothing_is_blocked() {
        let subjects = sorted(&["src/parcel.rs"], &[]);

        assert!(subjects.judged.is_empty());
        assert_eq!(changes(&subjects.blocked), ["replace * with + in fee"]);
    }

    #[test]
    fn each_subject_that_no_run_judges_has_its_line() {
        let subjects = sorted(&["src/parcel.rs"], &[]);
        let output = Collector::default();

        subjects.say_those_not_judged(&output);

        assert_eq!(
            output.lines(),
            [
                "orckales: note unowned src/parcel.rs#cents L9 replace * with + in cents".to_string(),
                format!(
                    "orckales: blocked src/parcel.rs#fee L5 {} replace * with + in fee",
                    subjects.blocked[0].id
                ),
                format!(
                    "orckales: excluded src/parcel.rs#label L12 {} mutants::skip",
                    subjects.excluded[0].id
                ),
                "orckales: note 1 mutants of probe-only code are left out: the arguments of `probe`, `work::add`, and `work::tick` report to the oracle and change no behavior".to_string(),
            ]
        );
    }

    #[test]
    fn a_file_that_is_not_checked_gives_no_mutant() {
        let subjects = sorted(&["src/other.rs"], &["parcel-fee"]);

        assert!(subjects.judged.is_empty());
        assert!(subjects.unowned.is_empty());
        assert!(subjects.excluded.is_empty());
        assert_eq!(subjects.probe_only, 0);
    }
}
