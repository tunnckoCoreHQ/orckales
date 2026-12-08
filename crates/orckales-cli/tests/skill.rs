//! `cargo orckales skill`, through the real binary.

use std::path::Path;
use std::process::{Command, Output};

const SKILLS: [&str; 6] = [
    "orckales",
    "orckales-explore",
    "orckales-design",
    "orckales-setup",
    "orckales-review",
    "orckales-evaluate-review",
];

fn skill(arguments: &[&str], directory: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-orckales"))
        .args(["orckales", "skill"])
        .args(arguments)
        .current_dir(directory)
        .output()
        .expect("the binary runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("the output is text")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("the output is text")
}

#[test]
fn no_argument_prints_the_main_skill_which_names_the_others() {
    let directory = tempfile::tempdir().unwrap();

    let output = skill(&[], directory.path());
    let text = stdout(&output);

    assert!(output.status.success());
    assert!(text.starts_with("# Orckales\n"), "{text}");
    for name in ["explore", "design", "setup", "review", "evaluate-review"] {
        assert!(
            text.contains(&format!("`cargo orckales skill {name}`")),
            "no command for {name}"
        );
    }
    for command in [
        "cargo orckales gaps",
        "cargo orckales lint",
        "cargo orckales skill --write",
    ] {
        assert!(text.contains(command), "no `{command}`");
    }
}

#[test]
fn a_name_prints_that_skill_or_reference_document() {
    let directory = tempfile::tempdir().unwrap();

    for name in [
        "explore",
        "orckales-explore",
        "design",
        "setup",
        "review",
        "evaluate-review",
    ] {
        let output = skill(&[name], directory.path());

        assert!(output.status.success(), "{name}");
        assert!(
            stdout(&output).starts_with("# "),
            "{name} prints its frontmatter"
        );
    }

    let gaps = stdout(&skill(&["gaps"], directory.path()));
    assert!(gaps.starts_with("# The gap check\n"), "{gaps}");
}

#[test]
fn an_unknown_name_is_refused_with_the_names_that_exist() {
    let directory = tempfile::tempdir().unwrap();

    let output = skill(&["nothing"], directory.path());

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(&output).contains("no skill or reference document is named \"nothing\""));
    assert!(stderr(&output).contains("explore, design, setup, review, evaluate-review, glossary"));
}

#[test]
fn json_prints_one_line_for_each_document() {
    let directory = tempfile::tempdir().unwrap();

    let output = skill(&["--json"], directory.path());
    let text = stdout(&output);
    let documents: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();

    assert!(output.status.success());
    assert_eq!(documents.len(), 19);
    for document in &documents {
        for field in ["name", "kind", "description", "command", "content"] {
            assert!(
                document[field]
                    .as_str()
                    .is_some_and(|text| !text.is_empty()),
                "{field} of {document}"
            );
        }
    }

    let names = |kind: &str| -> Vec<&str> {
        documents
            .iter()
            .filter(|document| document["kind"] == kind)
            .map(|document| document["name"].as_str().unwrap())
            .collect()
    };
    assert_eq!(names("skill"), SKILLS);
    assert_eq!(names("reference").len(), 13);
    assert_eq!(documents[1]["command"], "cargo orckales skill explore");
}

#[test]
fn write_makes_a_file_for_each_skill_and_skips_the_ones_that_exist() {
    let directory = tempfile::tempdir().unwrap();
    let file = |home: &str, name: &str| directory.path().join(home).join(name).join("SKILL.md");

    let first = skill(&["--write"], directory.path());
    assert!(first.status.success());
    for name in SKILLS {
        assert!(
            stdout(&first).contains(&format!("wrote .agents/skills/{name}/SKILL.md")),
            "{name}"
        );

        let text = std::fs::read_to_string(file(".agents/skills", name)).unwrap();
        assert!(
            text.starts_with(&format!("---\nname: {name}\ndescription: ")),
            "{text}"
        );
        assert!(text.contains("cargo orckales skill"), "{text}");
    }
    assert!(!directory.path().join(".claude").exists());

    // A file that exists stays as it is, and the output names it.
    let kept = file(".agents/skills", "orckales-design");
    std::fs::write(&kept, "mine").unwrap();
    let second = skill(&["--write", "--claude"], directory.path());
    assert!(second.status.success());
    for name in SKILLS {
        let lines = stdout(&second);
        assert!(
            lines.contains(&format!("skipped .agents/skills/{name}/SKILL.md (exists)")),
            "{lines}"
        );
        assert!(
            lines.contains(&format!("wrote .claude/skills/{name}/SKILL.md")),
            "{lines}"
        );
        assert!(file(".claude/skills", name).is_file());
    }
    assert_eq!(std::fs::read_to_string(&kept).unwrap(), "mine");

    let third = skill(&["--write", "--claude"], directory.path());
    assert_eq!(
        stdout(&third)
            .lines()
            .filter(|line| line.starts_with("skipped "))
            .count(),
        12
    );
    assert!(!stdout(&third).contains("wrote "));
}

#[test]
fn claude_alone_is_a_usage_error() {
    let directory = tempfile::tempdir().unwrap();

    let output = skill(&["--claude"], directory.path());

    assert_eq!(output.status.code(), Some(2));
    assert!(!directory.path().join(".claude").exists());
}
