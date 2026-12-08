//! `cargo orckales docs`, through the real binary.

use std::process::{Command, Output};

const REFERENCES: [&str; 15] = [
    "glossary",
    "checklist",
    "guide",
    "api",
    "gaps",
    "law-block",
    "law-worksheet",
    "model-styles",
    "problems",
    "law-discovery",
    "challenge-review",
    "tension-scan",
    "law-restructuring",
    "design-grammar",
    "mutant-gap-search",
];

fn docs(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-orckales"))
        .args(["orckales", "docs"])
        .args(arguments)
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
fn no_argument_lists_each_reference_document_with_what_it_is() {
    let output = docs(&[]);
    let text = stdout(&output);
    let names: Vec<&str> = text
        .lines()
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();

    assert!(output.status.success());
    assert_eq!(names, REFERENCES);
    assert_eq!(
        text.lines().next(),
        Some("glossary           The terms of oracle testing, one meaning each")
    );
}

#[test]
fn a_name_prints_that_reference_document() {
    for name in REFERENCES {
        let output = docs(&[name]);

        assert!(output.status.success(), "{name}");
        assert!(stdout(&output).starts_with("# "), "{name}");
    }

    let gaps = stdout(&docs(&["gaps"]));
    assert!(gaps.starts_with("# The gap check\n"), "{gaps}");
}

#[test]
fn a_name_that_no_reference_document_has_is_refused_with_the_names_that_exist() {
    // `explore` is a skill, which `cargo orckales skill` prints.
    for name in ["nothing", "explore"] {
        let output = docs(&[name]);

        assert_eq!(output.status.code(), Some(2), "{name}");
        assert!(stdout(&output).is_empty(), "{name}");
        assert!(stderr(&output).contains(&format!("no reference document is named \"{name}\"")));
        assert!(
            stderr(&output).contains(&format!("name one of: {}\n", REFERENCES.join(", "))),
            "{name}"
        );
    }
}

#[test]
fn json_prints_one_line_for_each_reference_document() {
    let output = docs(&["--json"]);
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
        assert_eq!(document["kind"], "reference");
    }

    let names: Vec<&str> = documents
        .iter()
        .map(|document| document["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, REFERENCES);
    assert_eq!(documents[4]["command"], "cargo orckales docs gaps");
}

#[test]
fn json_with_a_name_prints_the_line_of_that_reference_document() {
    let every = stdout(&docs(&["--json"]));
    let gaps = every.lines().nth(4).unwrap();

    for arguments in [["gaps", "--json"], ["--json", "gaps"]] {
        let output = docs(&arguments);

        assert!(output.status.success(), "{arguments:?}");
        assert_eq!(stdout(&output), format!("{gaps}\n"), "{arguments:?}");
    }

    let unknown = docs(&["nothing", "--json"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(stdout(&unknown).is_empty());
}
