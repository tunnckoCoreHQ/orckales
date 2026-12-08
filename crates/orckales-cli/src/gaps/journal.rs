//! The one source file that an authored mutant changes in place, and its way
//! back. The journal in the output directory holds the original content
//! before the file changes, so a run that ended in any way can restore it:
//! this run when it leaves, or the next run when this one was killed.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::protocol::{Stop, say};

pub const FILE: &str = "journal.json";
/// The journal while it is written. A rename makes it the journal, so a
/// journal that exists is complete.
pub const DRAFT: &str = "journal.json.draft";

#[derive(Serialize, Deserialize)]
struct Journal {
    file: PathBuf,
    /// What the file held before the mutant.
    content: String,
}

/// A source file that holds an authored mutant. It gets its content back
/// when this value goes away, on every way out of the run: its normal end,
/// an error, an interrupt, and a panic.
pub struct Applied {
    file: PathBuf,
    journal: PathBuf,
    original: String,
    restored: bool,
}

impl Applied {
    /// Writes `patched` to `file`, after the journal in `out` holds
    /// `original`.
    pub fn apply(out: &Path, file: &Path, original: String, patched: &str) -> Result<Self, Stop> {
        let journal = out.join(FILE);
        let entry = Journal {
            file: file.to_path_buf(),
            content: original,
        };
        keep(&out.join(DRAFT), &journal, &entry).map_err(|error| {
            Stop::failed(
                format!("cannot write {}", journal.display()),
                error.to_string(),
            )
        })?;
        let applied = Self {
            file: entry.file,
            journal,
            original: entry.content,
            restored: false,
        };

        std::fs::write(file, patched).map_err(|error| {
            Stop::failed(
                format!("cannot write {}", file.display()),
                error.to_string(),
            )
        })?;

        Ok(applied)
    }

    /// Gives the file its content back and removes the journal.
    pub fn restore(mut self) -> Result<(), Stop> {
        // One attempt: when it fails, the journal stays for the next run.
        self.restored = true;

        self.put_back().map_err(|error| {
            Stop::failed(
                format!(
                    "cannot restore {}; the journal {} holds its content, and the next run restores it",
                    self.file.display(),
                    self.journal.display()
                ),
                error.to_string(),
            )
        })
    }

    /// A plain write, so that the file has a new modification time: cargo
    /// then builds it again, and does not take the build of the mutant for
    /// the build of this content.
    fn put_back(&self) -> std::io::Result<()> {
        std::fs::write(&self.file, &self.original)?;

        std::fs::remove_file(&self.journal)
    }
}

impl Drop for Applied {
    fn drop(&mut self) {
        if self.restored {
            return;
        }

        if let Err(error) = self.put_back() {
            say(
                "error",
                format!(
                    "cannot restore {}: {error}; the journal {} holds its content, and the next run restores it",
                    self.file.display(),
                    self.journal.display()
                ),
            );
        }
    }
}

/// Restores the file of a journal that an earlier run left in `out`, and
/// returns the file. Such a run was killed while an authored mutant was in
/// the file.
pub fn recover(out: &Path) -> Result<Option<PathBuf>, Stop> {
    let journal = out.join(FILE);
    if !journal.exists() {
        return Ok(None);
    }
    let cannot = |error: String| {
        Stop::failed(
            format!(
                "cannot restore a file from the journal {}; write the `content` of the journal to its `file`, then remove the journal",
                journal.display()
            ),
            error,
        )
    };

    let text = std::fs::read_to_string(&journal).map_err(|error| cannot(error.to_string()))?;
    let entry: Journal = serde_json::from_str(&text).map_err(|error| cannot(error.to_string()))?;

    std::fs::write(&entry.file, &entry.content).map_err(|error| cannot(error.to_string()))?;
    std::fs::remove_file(&journal).map_err(|error| cannot(error.to_string()))?;

    Ok(Some(entry.file))
}

/// Writes `entry` to disk as `draft`, then names it `journal`.
fn keep(draft: &Path, journal: &Path, entry: &Journal) -> std::io::Result<()> {
    let json = serde_json::to_string(entry).expect("a journal is data");

    let mut file = File::create(draft)?;
    file.write_all(json.as_bytes())?;
    file.sync_all()?;

    std::fs::rename(draft, journal)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGINAL: &str = "fn fee() -> u64 { 500 }\n";
    const PATCHED: &str = "fn fee() -> u64 { 0 }\n";

    /// An output directory and a source file with its original content.
    fn given() -> (tempfile::TempDir, PathBuf) {
        let out = tempfile::tempdir().unwrap();
        let file = out.path().join("fee.rs");
        std::fs::write(&file, ORIGINAL).unwrap();

        (out, file)
    }

    fn apply(out: &Path, file: &Path) -> Applied {
        Applied::apply(out, file, ORIGINAL.to_string(), PATCHED)
            .unwrap_or_else(|_| panic!("refused"))
    }

    fn content(file: &Path) -> String {
        std::fs::read_to_string(file).unwrap()
    }

    #[test]
    fn the_journal_holds_the_original_while_the_mutant_is_in_the_file() {
        let (out, file) = given();

        let applied = apply(out.path(), &file);
        assert_eq!(content(&file), PATCHED);
        let journal: Journal = serde_json::from_str(&content(&out.path().join(FILE))).unwrap();
        assert_eq!(journal.file, file);
        assert_eq!(journal.content, ORIGINAL);

        assert!(applied.restore().is_ok());
        assert_eq!(content(&file), ORIGINAL);
        assert!(!out.path().join(FILE).exists());
        assert!(!out.path().join(DRAFT).exists());
    }

    #[test]
    fn a_run_that_leaves_early_restores_the_file() {
        let (out, file) = given();

        let early: Result<(), Stop> = {
            let _applied = apply(out.path(), &file);

            Err(Stop::failed("a tool failed", ""))
        };

        assert!(early.is_err());
        assert_eq!(content(&file), ORIGINAL);
        assert!(!out.path().join(FILE).exists());
    }

    #[test]
    fn a_panic_restores_the_file() {
        let (out, file) = given();

        let panicked = std::panic::catch_unwind(|| {
            let _applied = apply(out.path(), &file);

            panic!("the check broke");
        });

        assert!(panicked.is_err());
        assert_eq!(content(&file), ORIGINAL);
        assert!(!out.path().join(FILE).exists());
    }

    #[test]
    fn the_next_run_restores_the_file_of_a_run_that_was_killed() {
        let (out, file) = given();

        // A killed process runs no destructor.
        std::mem::forget(apply(out.path(), &file));
        assert_eq!(content(&file), PATCHED);

        assert!(recover(out.path()).is_ok_and(|restored| restored == Some(file.clone())));
        assert_eq!(content(&file), ORIGINAL);
        assert!(!out.path().join(FILE).exists());
        // With no journal there is nothing to restore.
        std::fs::write(&file, PATCHED).unwrap();
        assert!(recover(out.path()).is_ok_and(|restored| restored.is_none()));
        assert_eq!(content(&file), PATCHED);
    }
}
