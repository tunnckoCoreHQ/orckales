//! `cargo orckales skill`: the agent skills of this release. They are part
//! of the binary, so they match what it does.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::document::{Document, print, print_json};
use crate::gaps::protocol::{EXIT_ERROR, EXIT_REFUSED, exit};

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

#[derive(clap::Args)]
pub struct Args {
    /// The skill to print. Default: the main skill, which names the others
    name: Option<String>,

    /// Write a pointer to each skill under .agents/skills, and skip the
    /// ones that exist
    #[arg(long, conflicts_with_all = ["name", "json"])]
    write: bool,

    /// With --write, write under .claude/skills too
    #[arg(long, requires = "write")]
    claude: bool,

    /// Print the skill as one line of JSON. With no name, print every
    /// skill, one line each
    #[arg(long)]
    json: bool,
}

pub fn run(args: Args) -> ExitCode {
    if args.write {
        let current = PathBuf::from(".");
        return write(&current, args.claude);
    }
    if args.json && args.name.is_none() {
        skills().iter().for_each(print_json);
        return ExitCode::SUCCESS;
    }

    let name = args.name.as_deref().unwrap_or(ROUTER);
    let Some(skill) = find(name) else {
        let names: Vec<String> = skills().iter().map(short_name).collect();
        eprintln!("orckales: no skill is named \"{name}\"");
        eprintln!("orckales: fix: name one of: {}", names.join(", "));
        return exit(EXIT_REFUSED);
    };
    if args.json {
        print_json(&skill);
    } else {
        print(body(skill.content).trim_end());
    }

    ExitCode::SUCCESS
}

pub fn skills() -> Vec<Document> {
    SKILLS
        .iter()
        .map(|(name, content)| Document {
            name,
            kind: "skill",
            description: description(content),
            command: format!(
                "cargo orckales skill {}",
                name.strip_prefix(SKILL_PREFIX).unwrap_or(name)
            ),
            content,
        })
        .collect()
}

/// The name that the `skill` command takes: `explore` for `orckales-explore`.
fn short_name(document: &Document) -> String {
    document
        .name
        .strip_prefix(SKILL_PREFIX)
        .unwrap_or(document.name)
        .to_string()
}

pub fn find(name: &str) -> Option<Document> {
    skills()
        .into_iter()
        .find(|skill| skill.name == name || short_name(skill) == name)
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

    let skills = skills();
    for home in homes {
        for skill in &skills {
            let directory = root.join(home).join(skill.name);
            let file = directory.join("SKILL.md");
            let shown = Path::new(home).join(skill.name).join("SKILL.md");
            if file.exists() {
                print(format_args!("skipped {} (exists)", shown.display()));
                continue;
            }

            let written = std::fs::create_dir_all(&directory)
                .and_then(|()| std::fs::write(&file, pointer(skill)));
            if let Err(error) = written {
                eprintln!("orckales: cannot write {}: {error}", shown.display());
                return exit(EXIT_ERROR);
            }
            print(format_args!("wrote {}", shown.display()));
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
    fn names_are_unique_and_short_names_resolve() {
        let skills = skills();
        for skill in &skills {
            let same = skills
                .iter()
                .filter(|other| short_name(other) == short_name(skill))
                .count();

            assert_eq!(same, 1, "{}", skill.name);
        }

        assert_eq!(
            find("explore").map(|document| document.name),
            Some("orckales-explore")
        );
        assert_eq!(
            find("orckales-explore").map(|document| document.name),
            Some("orckales-explore")
        );
        assert!(find("glossary").is_none());
        assert!(find("nothing").is_none());
    }
}
