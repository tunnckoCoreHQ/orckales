use std::process::ExitCode;

use crate::document::{Document, body, description, print, print_json};
use crate::gaps::protocol::{EXIT_REFUSED, exit};

const REFERENCES: [(&str, &str); 15] = [
    ("glossary", include_str!("../docs/reference/glossary.md")),
    ("checklist", include_str!("../docs/reference/checklist.md")),
    ("guide", include_str!("../docs/reference/guide.md")),
    ("api", include_str!("../docs/reference/api.md")),
    ("gaps", include_str!("../docs/reference/gaps.md")),
    ("law-block", include_str!("../docs/reference/law-block.md")),
    (
        "law-worksheet",
        include_str!("../docs/reference/law-worksheet.md"),
    ),
    (
        "model-styles",
        include_str!("../docs/reference/model-styles.md"),
    ),
    ("problems", include_str!("../docs/reference/problems.md")),
    (
        "law-discovery",
        include_str!("../docs/reference/law-discovery.md"),
    ),
    (
        "challenge-review",
        include_str!("../docs/reference/challenge-review.md"),
    ),
    (
        "tension-scan",
        include_str!("../docs/reference/tension-scan.md"),
    ),
    (
        "law-restructuring",
        include_str!("../docs/reference/law-restructuring.md"),
    ),
    (
        "design-grammar",
        include_str!("../docs/reference/design-grammar.md"),
    ),
    (
        "mutant-gap-search",
        include_str!("../docs/reference/mutant-gap-search.md"),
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
        .map(|(name, content)| Document {
            name,
            kind: "reference",
            description: description(content),
            command: format!("cargo orckales docs {name}"),
            content: body(content),
        })
        .collect()
}

pub fn find(name: &str) -> Option<Document> {
    references()
        .into_iter()
        .find(|reference| reference.name == name)
}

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
        for reference in references() {
            assert!(reference.content.starts_with("# "), "{}", reference.name);
            assert!(!reference.description.is_empty(), "{}", reference.name);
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
