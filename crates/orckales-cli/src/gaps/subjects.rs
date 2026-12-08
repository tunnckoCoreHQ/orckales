//! The mutants of the selected files, and the properties that answer for
//! each of them.

use std::collections::{BTreeMap, BTreeSet};

use orckales_core::evidence::PropertyRecord;
use serde::{Deserialize, Serialize};

use super::Run;
use super::baseline::Baseline;
use super::protocol::{Stop, say};
use super::source::{Position, Source};
use super::workspace::Workspace;

const HASH_START: u64 = 0xcbf2_9ce4_8422_2325;
const HASH_PRIME: u64 = 0x0100_0000_01b3;

/// One mutant of cargo-mutants.
#[derive(Clone, Debug, Serialize)]
pub struct Mutant {
    /// A short name that is the same in every run of the same source.
    pub id: String,
    /// The name cargo-mutants gives it, which starts with its place.
    pub name: String,
    /// The file, relative to the package.
    pub file: String,
    pub line: u32,
    pub function: Option<String>,
    /// What the mutant changes.
    pub change: String,
    /// The ids of the properties that answer for its code.
    pub owners: Vec<String>,
}

impl Mutant {
    /// The file and the function, as an `owns` entry names them.
    pub fn place(&self) -> String {
        match &self.function {
            Some(function) => format!("{}#{function}", self.file),
            None => self.file.clone(),
        }
    }
}

#[derive(Default)]
pub struct Subjects {
    /// Mutants that at least one passing unit of an owner judges.
    pub judged: Vec<Mutant>,
    /// Owned mutants whose owners all fail with no mutant active.
    pub blocked: Vec<Mutant>,
    /// Mutants of the selected files that no property answers for.
    pub unowned: Vec<Mutant>,
    /// Owned code that a `mutants::skip` attribute hides from cargo-mutants,
    /// one entry for each attribute.
    pub excluded: Vec<Mutant>,
    /// How many mutants are in calls that only report to the oracle.
    pub probe_only: usize,
}

#[derive(Deserialize)]
struct Listed {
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
    start: ListedPosition,
    end: ListedPosition,
}

#[derive(Deserialize)]
struct ListedPosition {
    line: u32,
    column: u32,
}

/// One `owns` entry: a file, and optionally a path in it.
struct Owned<'a> {
    property: &'a str,
    file: &'a str,
    path: Option<&'a str>,
}

/// Which property answers for which code: by its `owns` entries, and by the
/// functions that the code of those entries reaches.
struct Ownership<'a> {
    entries: &'a [Owned<'a>],
    source: &'a Source,
    /// The functions that each property reaches, as places in
    /// `source.functions`.
    reached: BTreeMap<&'a str, BTreeSet<usize>>,
}

impl<'a> Ownership<'a> {
    fn new(entries: &'a [Owned<'a>], source: &'a Source) -> Self {
        let mut seeds: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
        for entry in entries {
            let named = source
                .functions
                .iter()
                .enumerate()
                .filter(|(_, function)| function.file == entry.file)
                .filter(|(_, function)| entry.path.is_none_or(|path| within(path, &function.path)))
                .map(|(index, _)| index);
            seeds.entry(entry.property).or_default().extend(named);
        }

        Self {
            entries,
            source,
            reached: seeds
                .into_iter()
                .map(|(property, seeds)| (property, source.reached(&seeds)))
                .collect(),
        }
    }

    /// The properties that answer for `line` of `file`, which is in the
    /// function `function`.
    fn owners(&self, file: &str, line: u32, function: Option<&str>) -> BTreeSet<&'a str> {
        let named = self
            .entries
            .iter()
            .filter(|entry| entry.file == file)
            .filter(|entry| match (entry.path, function) {
                (None, _) => true,
                (Some(path), Some(function)) => within(path, function),
                (Some(_), None) => false,
            })
            .map(|entry| entry.property);
        let reached = self
            .reached
            .iter()
            .filter(|(_, functions)| {
                functions.iter().any(|index| {
                    let function = &self.source.functions[*index];

                    function.file == file && function.lines.holds(line)
                })
            })
            .map(|(property, _)| *property);

        named.chain(reached).collect()
    }

    /// The files that hold owned code.
    fn files(&self) -> BTreeSet<&'a str> {
        let reached = self
            .reached
            .values()
            .flatten()
            .map(|index| self.source.functions[*index].file.as_str());

        self.entries
            .iter()
            .map(|entry| entry.file)
            .chain(reached)
            .collect()
    }
}

pub fn collect(run: &Run<'_>, baseline: &Baseline) -> Result<Subjects, Stop> {
    let workspace = &run.workspace;
    let owned = owned(&baseline.properties);
    require_files(workspace, &owned)?;

    let listed = list(run)?;
    let entry_files: BTreeSet<&str> = owned.iter().map(|entry| entry.file).collect();
    let source = Source::read(&workspace.root.join(&workspace.package_dir), &entry_files);
    for (file, reason) in &source.unread {
        say(
            "note",
            format!("cannot read {file} as Rust source, so no call from it is followed: {reason}"),
        );
    }
    let ownership = Ownership::new(&owned, &source);

    let selected: BTreeSet<&str> = match run.args.sources.as_slice() {
        [] => ownership.files(),
        sources => sources.iter().map(String::as_str).collect(),
    };
    require_sources(workspace, &selected)?;

    let mut subjects = Subjects::default();
    for listed in &listed {
        let Some(file) = workspace.in_package(&listed.file) else {
            continue;
        };
        if !selected.contains(file) {
            continue;
        }
        let span = &listed.span;
        let from = Position {
            line: span.start.line,
            column: span.start.column,
        };
        let to = Position {
            line: span.end.line,
            column: span.end.column,
        };
        if source.in_probe(file, from, to) {
            subjects.probe_only += 1;
            continue;
        }

        let mutant = mutant(listed, file, &ownership);
        if mutant.owners.is_empty() {
            subjects.unowned.push(mutant);
        } else if mutant
            .owners
            .iter()
            .any(|owner| baseline.judging(owner).next().is_some())
        {
            subjects.judged.push(mutant);
        } else {
            subjects.blocked.push(mutant);
        }
    }
    subjects.excluded = excluded(&source, &ownership, &selected);

    note_idle_entries(&owned, &selected, &subjects);

    Ok(subjects)
}

fn owned(properties: &[PropertyRecord]) -> Vec<Owned<'_>> {
    properties
        .iter()
        .flat_map(|property| {
            property.owns.iter().map(|entry| {
                let (file, path) = match entry.split_once('#') {
                    Some((file, path)) => (file, Some(path)),
                    None => (entry.as_str(), None),
                };

                Owned {
                    property: &property.id,
                    file,
                    path,
                }
            })
        })
        .collect()
}

/// An `owns` entry that names no file would make its property answer for
/// nothing without a word.
fn require_files(workspace: &Workspace, owned: &[Owned<'_>]) -> Result<(), Stop> {
    let package = workspace.root.join(&workspace.package_dir);

    match owned
        .iter()
        .find(|entry| !package.join(entry.file).is_file())
    {
        None => Ok(()),
        Some(entry) => Err(Stop::refused(
            format!(
                "property \"{}\" owns {}, which is not a file of package {}",
                entry.property, entry.file, workspace.package
            ),
            "write the path relative to the package, such as src/lib.rs",
        )),
    }
}

/// A `--source` that names no file would end a run with no mutant and no
/// gap, as if the file had none.
fn require_sources(workspace: &Workspace, selected: &BTreeSet<&str>) -> Result<(), Stop> {
    let package = workspace.root.join(&workspace.package_dir);

    match selected.iter().find(|file| !package.join(file).is_file()) {
        None => Ok(()),
        Some(file) => Err(Stop::refused(
            format!(
                "--source names {file}, which is not a file of package {}",
                workspace.package
            ),
            "write the path relative to the package, such as src/lib.rs",
        )),
    }
}

fn list(run: &Run<'_>) -> Result<Vec<Listed>, Stop> {
    let output = run
        .cargo_mutants()
        .args(["--list", "--json"])
        .output()
        .map_err(|error| Stop::failed("cannot start cargo-mutants", error.to_string()))?;
    // An interrupt from the terminal also ends the listing, and then the
    // interrupt is the reason, not the listing.
    run.signals.check()?;
    if !output.status.success() {
        return Err(Stop::failed(
            "cargo-mutants cannot list the mutants",
            String::from_utf8_lossy(&output.stderr),
        ));
    }

    serde_json::from_slice(&output.stdout).map_err(|error| {
        Stop::failed(
            "cannot read the mutant list of cargo-mutants",
            error.to_string(),
        )
    })
}

fn mutant(listed: &Listed, file: &str, ownership: &Ownership<'_>) -> Mutant {
    let function = listed
        .function
        .as_ref()
        .map(|function| plain_path(&function.function_name));
    let owners = ownership.owners(file, listed.span.start.line, function.as_deref());

    Mutant {
        id: id('m', &listed.name),
        name: listed.name.clone(),
        file: file.to_string(),
        line: listed.span.start.line,
        function,
        change: change(&listed.name),
        owners: owners.into_iter().map(str::to_string).collect(),
    }
}

/// The owned code that a `mutants::skip` attribute hides. cargo-mutants
/// makes no mutant there, so the check would judge nothing and say nothing.
fn excluded(source: &Source, ownership: &Ownership<'_>, selected: &BTreeSet<&str>) -> Vec<Mutant> {
    source
        .skips
        .iter()
        .filter(|skip| selected.contains(skip.file.as_str()))
        .filter_map(|skip| {
            let hidden: Vec<_> = source
                .functions
                .iter()
                .filter(|function| {
                    function.file == skip.file && function.lines.overlaps(skip.hides)
                })
                .collect();
            let owners: BTreeSet<&str> = hidden
                .iter()
                .flat_map(|function| {
                    ownership.owners(&function.file, function.lines.first, Some(&function.path))
                })
                .collect();
            if owners.is_empty() {
                return None;
            }

            let name = format!("{}:{}: mutants::skip", skip.file, skip.line);
            let function = match hidden.as_slice() {
                [function] => Some(function.path.clone()),
                _ => None,
            };

            Some(Mutant {
                id: id('x', &name),
                name,
                file: skip.file.clone(),
                line: skip.line,
                function,
                change: "`mutants::skip` hides this code from the check".to_string(),
                owners: owners.into_iter().map(str::to_string).collect(),
            })
        })
        .collect()
}

/// What the mutant changes: its name without the place in front.
fn change(name: &str) -> String {
    match name.split_once(": ") {
        Some((_, change)) => change.to_string(),
        None => name.to_string(),
    }
}

fn id(kind: char, name: &str) -> String {
    let hash = name.bytes().fold(HASH_START, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(HASH_PRIME)
    });

    format!("{kind}{:08x}", hash >> 32)
}

/// The path of a function as an `owns` entry writes it: `Memo<K, V>::get`
/// is `Memo::get`, and `<impl Display for Slug<T>>::fmt` is `Slug::fmt`.
pub fn plain_path(function_name: &str) -> String {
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

/// The index of the `>` that closes an already open `<`.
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

/// Whether the segments of `path` appear together, in order, in `function`:
/// `Memo` and `get` are both within `Memo::get`.
pub fn within(path: &str, function: &str) -> bool {
    let path: Vec<&str> = path.split("::").collect();
    let function: Vec<&str> = function.split("::").collect();

    function
        .windows(path.len())
        .any(|window| window == path.as_slice())
}

/// An entry with a path that matches no mutant is probably a typo.
fn note_idle_entries(owned: &[Owned<'_>], selected: &BTreeSet<&str>, subjects: &Subjects) {
    let mutants = || subjects.judged.iter().chain(&subjects.blocked);

    for entry in owned.iter().filter(|entry| selected.contains(entry.file)) {
        let Some(path) = entry.path else {
            continue;
        };
        let used = mutants().any(|mutant| {
            mutant.file == entry.file
                && mutant
                    .function
                    .as_deref()
                    .is_some_and(|function| within(path, function))
        });
        if !used {
            say(
                "note",
                format!(
                    "property \"{}\" owns {}#{path}, and no mutant is in a function of that path",
                    entry.property, entry.file
                ),
            );
        }
    }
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
    fn an_owns_path_matches_whole_segments_in_order() {
        assert!(within("Memo", "Memo::get"));
        assert!(within("get", "Memo::get"));
        assert!(within("Memo::get", "Memo::get"));
        assert!(within("cache::Memo", "cache::Memo::get"));

        assert!(!within("Mem", "Memo::get"));
        assert!(!within("get::Memo", "Memo::get"));
        assert!(!within("Memo::forget", "Memo::get"));
    }

    #[test]
    fn a_mutant_id_and_change_come_from_its_name() {
        let name = "src/slug.rs:23:9: replace is_slug -> bool with true";

        assert_eq!(change(name), "replace is_slug -> bool with true");
        assert_eq!(id('m', name), id('m', name));
        assert_ne!(
            id('m', name),
            id('m', "src/slug.rs:23:9: replace is_slug -> bool with false")
        );
        assert_eq!(id('m', name).len(), 9);
    }
}
