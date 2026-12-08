use std::fmt::Display;
use std::io::Write;

use serde::Serialize;

use crate::gaps::process::Interrupt;

#[derive(Serialize)]
pub struct Document {
    pub name: &'static str,
    pub kind: &'static str,
    pub description: String,
    pub command: String,
    pub content: &'static str,
}

pub fn print(text: impl Display) {
    if writeln!(std::io::stdout(), "{text}").is_err() {
        std::process::exit(Interrupt::Pipe.exit_code().into());
    }
}

pub fn print_json(document: &Document) {
    print(serde_json::to_string(document).expect("a document is data"));
}

#[cfg(test)]
mod tests {
    use crate::{docs, skill};

    const SKILL: &str = "cargo orckales skill ";
    const DOCS: &str = "cargo orckales docs ";

    fn named(content: &str, command: &str) -> Vec<String> {
        content
            .match_indices(command)
            .map(|(start, _)| {
                content[start + command.len()..]
                    .chars()
                    .take_while(|character| character.is_ascii_lowercase() || *character == '-')
                    .collect::<String>()
            })
            .filter(|name| !name.is_empty() && !name.starts_with('-'))
            .collect()
    }

    #[test]
    fn every_command_a_document_names_prints_a_document() {
        for document in skill::skills().into_iter().chain(docs::references()) {
            for name in named(document.content, SKILL) {
                assert!(
                    skill::find(&name).is_some(),
                    "{} names `{SKILL}{name}`",
                    document.name
                );
            }
            for name in named(document.content, DOCS) {
                assert!(
                    docs::find(&name).is_some(),
                    "{} names `{DOCS}{name}`",
                    document.name
                );
            }
        }
    }
}
