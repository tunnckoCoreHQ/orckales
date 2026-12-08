use std::path::{Path, PathBuf};

use super::Args;
use super::protocol::Stop;
use super::workspace::Workspace;

const DEFAULT_PARENT: &str = "orckales";

const RESULTS: &str = "results.json";
const SUMMARY: &str = "summary.md";
const ERROR_LOG: &str = "error.log";
const BASELINE_LOG: &str = "baseline.log";
const BASELINE_RECORDS: &str = "baseline.jsonl";
const COPY_CHECK_LOG: &str = "copy-check.log";
const COPY_CHECK: &str = "copy-check";
const MUTANTS: &str = "mutants";
const CARGO_MUTANTS_LOG: &str = "cargo-mutants.log";
const BUILD: &str = "build";

const FILES_OF_ONE_RUN: [&str; 6] = [
    RESULTS,
    SUMMARY,
    ERROR_LOG,
    BASELINE_LOG,
    BASELINE_RECORDS,
    COPY_CHECK_LOG,
];
const DIRECTORIES_OF_ONE_RUN: [&str; 2] = [MUTANTS, COPY_CHECK];

#[derive(Clone)]
pub struct OutDirectory {
    path: PathBuf,
}

pub struct OwnerRunFiles {
    pub directory: PathBuf,
    pub log: PathBuf,
}

impl OutDirectory {
    pub fn prepare(args: &Args, workspace: &Workspace) -> Result<Self, Stop> {
        let out = match &args.out {
            Some(out) => std::path::absolute(out).map_err(|error| {
                Stop::refused(format!("--out is not a path: {error}"), "give a directory")
            })?,
            None => workspace
                .target
                .join(DEFAULT_PARENT)
                .join(&workspace.package),
        };
        let cannot = |path: &Path, error: std::io::Error| {
            Stop::refused(
                format!("cannot prepare {}: {error}", path.display()),
                "give a directory that this user can write with --out",
            )
        };

        std::fs::create_dir_all(&out).map_err(|error| cannot(&out, error))?;
        for file in FILES_OF_ONE_RUN {
            let path = out.join(file);
            if path.is_file() {
                std::fs::remove_file(&path).map_err(|error| cannot(&path, error))?;
            }
        }
        for directory in DIRECTORIES_OF_ONE_RUN {
            let path = out.join(directory);
            if path.is_dir() {
                std::fs::remove_dir_all(&path).map_err(|error| cannot(&path, error))?;
            }
        }

        Ok(Self { path: out })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn results(&self) -> PathBuf {
        self.path.join(RESULTS)
    }

    pub fn summary(&self) -> PathBuf {
        self.path.join(SUMMARY)
    }

    pub fn error_log(&self) -> PathBuf {
        self.path.join(ERROR_LOG)
    }

    pub fn baseline_log(&self) -> PathBuf {
        self.path.join(BASELINE_LOG)
    }

    pub fn baseline_records(&self) -> PathBuf {
        self.path.join(BASELINE_RECORDS)
    }

    pub fn copy_check_log(&self) -> PathBuf {
        self.path.join(COPY_CHECK_LOG)
    }

    pub fn copy_check_directory(&self) -> PathBuf {
        self.path.join(COPY_CHECK)
    }

    pub fn shared_build_directory(&self) -> PathBuf {
        self.path.join(BUILD)
    }

    pub fn owner_run(&self, number: usize) -> OwnerRunFiles {
        let directory = self.path.join(MUTANTS).join(number.to_string());

        OwnerRunFiles {
            log: directory.join(CARGO_MUTANTS_LOG),
            directory,
        }
    }
}
