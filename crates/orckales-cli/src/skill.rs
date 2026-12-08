//! `cargo orckales skill`: the agent skills and the reference documents of
//! this release. They are part of the binary, so they match what it does.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Serialize;

const ROUTER: &str = "orckales";
const SKILL_PREFIX: &str = "orckales-";
const INSTALL: &str = concat!(
    "cargo install --locked --git ",
    env!("CARGO_PKG_REPOSITORY"),
    " --tag v",
    env!("CARGO_PKG_VERSION"),
    " orckales-cli"
);

/// Each skill: its name and its text, which starts with its frontmatter.
const SKILLS: [(&str, &str); 6] = [
    ("orckales", include_str!("../skills/orckales.md")),
    (
        "orckales-explore",
        include_str!("../skills/orckales-explore.md"),
    ),
    (
        "orckales-design",
        include_str!("../skills/orckales-design.md"),
    ),
    (
        "orckales-setup",
        include_str!("../skills/orckales-setup.md"),
    ),
    (
        "orckales-review",
        include_str!("../skills/orckales-review.md"),
    ),
    (
        "orckales-evaluate-review",
        include_str!("../skills/orckales-evaluate-review.md"),
    ),
];

/// Each reference document: its name, what it is, and its text.
const REFERENCES: [(&str, &str, &str); 13] = [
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
    /// The skill or the reference document to print. Default: the main
    /// skill, which names the others
    name: Option<String>,

    /// Write a pointer to each skill under .agents/skills, and skip the
    /// ones that exist
    #[arg(long, conflicts_with_all = ["name", "json"])]
    write: bool,

    /// With --write, write under .claude/skills too
    #[arg(long, requires = "write")]
    claude: bool,

    /// Print every skill and reference document as one line of JSON each
    #[arg(long, conflicts_with = "name")]
    json: bool,
}

#[derive(Serialize)]
struct Document {
    name: &'static str,
    kind: &'static str,
    description: String,
    /// The command that prints the document.
    command: String,
    content: &'static str,
}

pub fn run(args: Args) -> ExitCode {
    if args.write {
        let current = PathBuf::from(".");
        return write(&current, args.claude);
    }
    if args.json {
        for document in documents() {
            println!(
                "{}",
                serde_json::to_string(&document).expect("a document is data")
            );
        }
        return ExitCode::SUCCESS;
    }

    let name = args.name.as_deref().unwrap_or(ROUTER);
    match find(name) {
        Some(document) => {
            println!("{}", body(document.content).trim_end());
            ExitCode::SUCCESS
        }
        None => {
            let names: Vec<String> = documents().iter().map(short_name).collect();
            eprintln!("orckales: no skill or reference document is named \"{name}\"");
            eprintln!("orckales: fix: name one of: {}", names.join(", "));
            ExitCode::from(2)
        }
    }
}

fn documents() -> Vec<Document> {
    let skills = SKILLS.iter().map(|(name, content)| Document {
        name,
        kind: "skill",
        description: description(content),
        command: format!(
            "cargo orckales skill {}",
            name.strip_prefix(SKILL_PREFIX).unwrap_or(name)
        ),
        content,
    });
    let references = REFERENCES
        .iter()
        .map(|(name, description, content)| Document {
            name,
            kind: "reference",
            description: description.to_string(),
            command: format!("cargo orckales skill {name}"),
            content,
        });

    skills.chain(references).collect()
}

/// The name that the `skill` command takes: `explore` for `orckales-explore`.
fn short_name(document: &Document) -> String {
    document
        .name
        .strip_prefix(SKILL_PREFIX)
        .unwrap_or(document.name)
        .to_string()
}

fn find(name: &str) -> Option<Document> {
    documents()
        .into_iter()
        .find(|document| document.name == name || short_name(document) == name)
}

/// The frontmatter of a skill, without its fences.
fn frontmatter(content: &str) -> Option<&str> {
    let rest = content.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;

    Some(&rest[..end])
}

/// The text of a document without its frontmatter.
fn body(content: &str) -> &str {
    match frontmatter(content) {
        Some(frontmatter) => {
            content["---\n".len() + frontmatter.len() + "\n---\n".len()..].trim_start()
        }
        None => content,
    }
}

fn description(content: &str) -> String {
    frontmatter(content)
        .and_then(|frontmatter| {
            frontmatter
                .lines()
                .find_map(|line| line.strip_prefix("description:"))
        })
        .map(|description| description.trim().trim_matches('"').to_string())
        .unwrap_or_default()
}

/// A skill file that sends the agent to the installed release for the text,
/// so a copy in a repository never goes stale.
fn pointer(document: &Document) -> String {
    format!(
        "---\nname: {name}\ndescription: {description}\n---\n\n# {name}\n\nRun `{command}` and follow what it prints. The text comes from the installed `cargo-orckales`, so it matches the release in use.\n\nIf the command is missing, install it: `{INSTALL}`.\n",
        name = document.name,
        description = document.description,
        command = document.command,
    )
}

/// Writes a pointer for each skill under `root`. A file that exists stays as
/// it is.
fn write(root: &Path, claude: bool) -> ExitCode {
    let mut homes = vec![".agents/skills"];
    if claude {
        homes.push(".claude/skills");
    }

    let skills: Vec<Document> = documents()
        .into_iter()
        .filter(|document| document.kind == "skill")
        .collect();
    for home in homes {
        for skill in &skills {
            let directory = root.join(home).join(skill.name);
            let file = directory.join("SKILL.md");
            let shown = Path::new(home).join(skill.name).join("SKILL.md");
            if file.exists() {
                println!("skipped {} (exists)", shown.display());
                continue;
            }

            let written = std::fs::create_dir_all(&directory)
                .and_then(|()| std::fs::write(&file, pointer(skill)));
            if let Err(error) = written {
                eprintln!("orckales: cannot write {}: {error}", shown.display());
                return ExitCode::from(3);
            }
            println!("wrote {}", shown.display());
        }
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_skill_has_its_name_and_a_one_line_description() {
        for (name, content) in SKILLS {
            let frontmatter =
                frontmatter(content).unwrap_or_else(|| panic!("{name} has no frontmatter"));

            assert!(
                frontmatter
                    .lines()
                    .any(|line| line == format!("name: {name}")),
                "{name}"
            );
            assert!(description(content).len() > 20, "{name} has no description");
            assert!(
                body(content).starts_with("# "),
                "{name} does not start with a heading"
            );
        }
    }

    #[test]
    fn every_reference_starts_with_its_heading() {
        for (name, description, content) in REFERENCES {
            assert!(content.starts_with("# "), "{name}");
            assert!(!description.is_empty(), "{name}");
        }
    }

    #[test]
    fn every_command_a_document_names_prints_a_document() {
        const COMMAND: &str = "cargo orckales skill ";

        for document in documents() {
            for (start, _) in document.content.match_indices(COMMAND) {
                let name: String = document.content[start + COMMAND.len()..]
                    .chars()
                    .take_while(|character| character.is_ascii_lowercase() || *character == '-')
                    .collect();
                // `--write`, `--json`, and `<name>` are not names.
                if name.is_empty() || name.starts_with('-') {
                    continue;
                }

                assert!(
                    find(&name).is_some(),
                    "{} names `{COMMAND}{name}`",
                    document.name
                );
            }
        }
    }

    #[test]
    fn names_are_unique_and_short_names_resolve() {
        let documents = documents();
        for document in &documents {
            let same = documents
                .iter()
                .filter(|other| short_name(other) == short_name(document))
                .count();

            assert_eq!(same, 1, "{}", document.name);
        }

        assert_eq!(
            find("explore").map(|document| document.name),
            Some("orckales-explore")
        );
        assert_eq!(
            find("orckales-explore").map(|document| document.name),
            Some("orckales-explore")
        );
        assert_eq!(
            find("glossary").map(|document| document.kind),
            Some("reference")
        );
        assert!(find("nothing").is_none());
    }
}
