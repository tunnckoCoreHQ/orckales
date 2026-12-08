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
        "cargo orckales docs <name>",
    ] {
        assert!(text.contains(command), "no `{command}`");
    }
}

#[test]
fn a_name_prints_that_skill() {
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
}

#[test]
fn a_name_that_no_skill_has_is_refused_with_the_names_that_exist() {
    let directory = tempfile::tempdir().unwrap();

    // `gaps` is a reference document, which `cargo orckales docs` prints.
    for name in ["nothing", "gaps"] {
        let output = skill(&[name], directory.path());

        assert_eq!(output.status.code(), Some(2), "{name}");
        assert!(stdout(&output).is_empty(), "{name}");
        assert!(stderr(&output).contains(&format!("no skill is named \"{name}\"")));
        assert!(
            stderr(&output).contains(
                "name one of: orckales, explore, design, setup, review, evaluate-review\n"
            )
        );
    }
}

#[test]
fn json_prints_one_line_for_each_skill() {
    let directory = tempfile::tempdir().unwrap();

    let output = skill(&["--json"], directory.path());
    let text = stdout(&output);
    let documents: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).expect("each line is JSON"))
        .collect();

    assert!(output.status.success());
    for document in &documents {
        for field in ["name", "kind", "description", "command", "content"] {
            assert!(
                document[field]
                    .as_str()
                    .is_some_and(|text| !text.is_empty()),
                "{field} of {document}"
            );
        }
        assert_eq!(document["kind"], "skill");
    }

    let names: Vec<&str> = documents
        .iter()
        .map(|document| document["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, SKILLS);
    assert_eq!(documents[1]["command"], "cargo orckales skill explore");
}

#[test]
fn json_with_a_name_prints_the_line_of_that_skill() {
    let directory = tempfile::tempdir().unwrap();
    let every = stdout(&skill(&["--json"], directory.path()));
    let explore = every.lines().nth(1).unwrap();

    for arguments in [
        ["explore", "--json"],
        ["--json", "explore"],
        ["orckales-explore", "--json"],
    ] {
        let output = skill(&arguments, directory.path());

        assert!(output.status.success(), "{arguments:?}");
        assert_eq!(stdout(&output), format!("{explore}\n"), "{arguments:?}");
    }

    let unknown = skill(&["nothing", "--json"], directory.path());
    assert_eq!(unknown.status.code(), Some(2));
    assert!(stdout(&unknown).is_empty());
}

/// The pipe has no reader before the first line, which is what the command
/// meets in `cargo orckales skill --json | head -1` after the first line.
#[cfg(unix)]
#[test]
fn a_reader_that_is_gone_ends_the_command_without_a_panic() {
    let directory = tempfile::tempdir().unwrap();
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);

    let output = Command::new(env!("CARGO_BIN_EXE_cargo-orckales"))
        .args(["orckales", "skill", "--json"])
        .current_dir(directory.path())
        .stdout(writer)
        .output()
        .expect("the binary runs");

    // 128 + SIGPIPE, as the gap check ends, and not the 101 of a panic.
    assert_eq!(output.status.code(), Some(141));
    assert_eq!(stderr(&output), "");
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
fn write_takes_no_name_and_no_json() {
    let directory = tempfile::tempdir().unwrap();

    for arguments in [["--write", "explore"], ["--write", "--json"]] {
        let output = skill(&arguments, directory.path());

        assert_eq!(output.status.code(), Some(2), "{arguments:?}");
        assert!(!directory.path().join(".agents").exists(), "{arguments:?}");
    }
}

#[test]
fn claude_alone_is_a_usage_error() {
    let directory = tempfile::tempdir().unwrap();

    let output = skill(&["--claude"], directory.path());

    assert_eq!(output.status.code(), Some(2));
    assert!(!directory.path().join(".claude").exists());
}
