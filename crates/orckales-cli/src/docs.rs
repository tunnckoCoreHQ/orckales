//! `cargo orckales docs`: the reference documents of this release. They are
//! part of the binary, so they match what it does.

use std::process::ExitCode;

use crate::document::{Document, print, print_json};
use crate::gaps::protocol::{EXIT_REFUSED, exit};

/// Each reference document: its name, what it is, and its text.
const REFERENCES: [(&str, &str, &str); 15] = [
    (
        "glossary",
        "The terms of oracle testing, one meaning each",
        include_str!("../references/glossary.md"),
    ),
    (
        "checklist",
        "The complete list of requirements for an oracle, by id",
        include_str!("../references/checklist.md"),
    ),
    (
        "guide",
        "What an oracle is, how to start, and the techniques that make one strong",
        include_str!("../references/guide.md"),
    ),
    (
        "api",
        "The library: every type, method, and macro",
        include_str!("../references/api.md"),
    ),
    (
        "gaps",
        "The gap check: its flags, output lines, classes, files, and exit codes",
        include_str!("../references/gaps.md"),
    ),
    (
        "law-block",
        "How to write the law block that opens an oracle file",
        include_str!("../references/law-block.md"),
    ),
    (
        "law-worksheet",
        "The worksheet that takes a few examples to one potential law",
        include_str!("../references/law-worksheet.md"),
    ),
    (
        "model-styles",
        "The six styles of model, each with an example",
        include_str!("../references/model-styles.md"),
    ),
    (
        "problems",
        "Problems you may hit, and what to do about each",
        include_str!("../references/problems.md"),
    ),
    (
        "law-discovery",
        "Card: what behavior should this code promise",
        include_str!("../references/law-discovery.md"),
    ),
    (
        "challenge-review",
        "Card: could the implementation, the model, or the law be wrong",
        include_str!("../references/challenge-review.md"),
    ),
    (
        "tension-scan",
        "Card: do sound obligations conflict under the same conditions",
        include_str!("../references/tension-scan.md"),
    ),
    (
        "law-restructuring",
        "Card: should these laws be merged, split, replaced, or removed",
        include_str!("../references/law-restructuring.md"),
    ),
    (
        "design-grammar",
        "Card: is this model the smallest one that keeps the law",
        include_str!("../references/design-grammar.md"),
    ),
    (
        "mutant-gap-search",
        "Card: would a plausible wrong implementation still pass the oracle",
        include_str!("../references/mutant-gap-search.md"),
    ),
];

#[derive(clap::Args)]
pub struct Args {
    /// The reference document to print. Default: the list of them, each
    /// with what it is
    name: Option<String>,

    /// Print the reference document as one line of JSON. With no name,
    /// print every reference document, one line each
    #[arg(long)]
    json: bool,
}

pub fn run(args: Args) -> ExitCode {
    let Some(name) = args.name.as_deref() else {
        let references = references();
        if args.json {
            references.iter().for_each(print_json);
        } else {
            list(&references);
        }

        return ExitCode::SUCCESS;
    };

    let Some(reference) = find(name) else {
        let names: Vec<&str> = REFERENCES.iter().map(|(name, ..)| *name).collect();
        eprintln!("orckales: no reference document is named \"{name}\"");
        eprintln!("orckales: fix: name one of: {}", names.join(", "));
        return exit(EXIT_REFUSED);
    };
    if args.json {
        print_json(&reference);
    } else {
        print(reference.content.trim_end());
    }

    ExitCode::SUCCESS
}

pub fn references() -> Vec<Document> {
    REFERENCES
        .iter()
        .map(|(name, description, content)| Document {
            name,
            kind: "reference",
            description: description.to_string(),
            command: format!("cargo orckales docs {name}"),
            content,
        })
        .collect()
}

pub fn find(name: &str) -> Option<Document> {
    references()
        .into_iter()
        .find(|reference| reference.name == name)
}

/// One line for each reference document: its name and what it is.
fn list(references: &[Document]) {
    let width = references
        .iter()
        .map(|reference| reference.name.len())
        .max()
        .unwrap_or_default();

    for reference in references {
        print(format_args!(
            "{:width$}  {}",
            reference.name, reference.description
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_reference_starts_with_its_heading() {
        for (name, description, content) in REFERENCES {
            assert!(content.starts_with("# "), "{name}");
            assert!(!description.is_empty(), "{name}");
        }
    }

    #[test]
    fn names_are_unique() {
        for (name, ..) in REFERENCES {
            let same = REFERENCES
                .iter()
                .filter(|(other, ..)| *other == name)
                .count();

            assert_eq!(same, 1, "{name}");
        }
    }
}
