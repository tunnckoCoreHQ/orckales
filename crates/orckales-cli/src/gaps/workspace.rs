//! The package under the gap check and where its files are.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use super::Args;
use super::protocol::Stop;

pub struct Workspace {
    pub root: PathBuf,
    pub target: PathBuf,
    pub package: String,
    /// The package's directory, relative to the workspace root. It is empty
    /// for a package at the root.
    pub package_dir: PathBuf,
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    workspace_root: PathBuf,
    target_directory: PathBuf,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    manifest_path: PathBuf,
}

impl Package {
    fn directory(&self) -> &Path {
        self.manifest_path.parent().unwrap_or(Path::new(""))
    }
}

impl Workspace {
    pub fn locate(args: &Args) -> Result<Self, Stop> {
        let metadata = metadata(args)?;
        let package = pick(&metadata, args)?;
        let package_dir = package
            .directory()
            .strip_prefix(&metadata.workspace_root)
            .map(Path::to_path_buf)
            .map_err(|_| {
                Stop::refused(
                    format!("package {} is outside its workspace", package.name),
                    "move the package under the workspace root",
                )
            })?;

        Ok(Self {
            package: package.name.clone(),
            package_dir,
            root: metadata.workspace_root,
            target: metadata.target_directory,
        })
    }

    /// `cargo`, run from the workspace root.
    pub fn cargo(&self) -> Command {
        let mut command = Command::new(cargo());
        command.current_dir(&self.root);

        command
    }

    /// The path of a workspace file, relative to the package.
    pub fn in_package<'a>(&self, file: &'a str) -> Option<&'a str> {
        let file = Path::new(file).strip_prefix(&self.package_dir).ok()?;

        file.to_str()
    }
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

fn metadata(args: &Args) -> Result<Metadata, Stop> {
    let mut command = Command::new(cargo());
    command.args(["metadata", "--format-version", "1", "--no-deps"]);
    if let Some(manifest) = &args.manifest_path {
        command.arg("--manifest-path").arg(manifest);
    }

    let output = command
        .output()
        .map_err(|error| Stop::refused(format!("cannot run cargo: {error}"), "install cargo"))?;
    if !output.status.success() {
        let reason = String::from_utf8_lossy(&output.stderr);
        return Err(Stop::refused(
            format!(
                "cargo metadata failed: {}",
                reason.lines().next().unwrap_or("no message")
            ),
            "run the gap check in a cargo package, or give --manifest-path",
        ));
    }

    serde_json::from_slice(&output.stdout).map_err(|error| {
        Stop::refused(
            format!("cannot read cargo metadata: {error}"),
            "update cargo",
        )
    })
}

/// The package named with `-p`, or else the one that holds the manifest or
/// the current directory, or else the only one.
fn pick<'a>(metadata: &'a Metadata, args: &Args) -> Result<&'a Package, Stop> {
    let names = || {
        metadata
            .packages
            .iter()
            .map(|package| package.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };

    if let Some(name) = &args.package {
        return metadata
            .packages
            .iter()
            .find(|package| package.name == *name)
            .ok_or_else(|| {
                Stop::refused(
                    format!("the workspace has no package named {name}"),
                    format!("name one of: {}", names()),
                )
            });
    }

    // The full path first: the parent of a bare `Cargo.toml` is empty.
    let start = match &args.manifest_path {
        Some(manifest) => manifest
            .canonicalize()
            .ok()
            .and_then(|manifest| manifest.parent().map(Path::to_path_buf)),
        None => std::env::current_dir()
            .ok()
            .and_then(|directory| directory.canonicalize().ok()),
    };
    let holding = metadata
        .packages
        .iter()
        .filter(|package| {
            start
                .as_ref()
                .is_some_and(|start| start.starts_with(package.directory()))
        })
        .max_by_key(|package| package.directory().components().count());

    match (holding, metadata.packages.as_slice()) {
        (Some(package), _) => Ok(package),
        (None, [package]) => Ok(package),
        _ => Err(Stop::refused(
            "the workspace has more than one package, and this directory is in none of them",
            format!("name the package with -p: {}", names()),
        )),
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Parser)]
    struct Given {
        #[command(flatten)]
        args: Args,
    }

    #[test]
    fn a_manifest_path_with_no_directory_picks_the_package_of_this_directory() {
        // The tests of a package run in its directory, and the workspace of
        // this one has more than one package.
        let given = Given::parse_from(["gaps", "--manifest-path", "Cargo.toml"]);

        let workspace = Workspace::locate(&given.args).unwrap_or_else(|_| panic!("refused"));

        assert_eq!(workspace.package, "orckales-cli");
    }
}
