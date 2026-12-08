//! What `cargo orckales skill` and `cargo orckales docs` share: the shape of
//! a document of this release, and how its text reaches the output.

use std::fmt::Display;
use std::io::Write;

use serde::Serialize;

use crate::gaps::process::Interrupt;

/// A skill or a reference document. `--json` prints it as one line.
#[derive(Serialize)]
pub struct Document {
    pub name: &'static str,
    pub kind: &'static str,
    pub description: String,
    /// The command that prints the document.
    pub command: String,
    pub content: &'static str,
}

/// Prints `text` and a newline. `println!` panics when the reader of the
/// output is gone, as in `cargo orckales skill --json | head -1`. The command
/// ends here instead, with the exit code of a gap check whose reader is gone.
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

    /// The names that `content` gives to `command`. `--write`, `--json`, and
    /// `<name>` are not names.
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
