use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt::Display;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use super::Args;
use super::process::{self, Signals};
use super::protocol::Stop;

pub struct Workspace {
    pub root: PathBuf,
    pub target: PathBuf,
    pub package: String,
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
    pub fn locate(args: &Args, signals: &Signals) -> Result<Self, Stop> {
        let metadata = metadata(args, signals)?;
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

    pub fn cargo(&self) -> Command {
        let mut command = Command::new(cargo());
        command.current_dir(&self.root);

        command
    }

    /// The features that cargo enables for the package with `flags`, the
    /// feature flags of the run.
    pub fn features(&self, flags: &[String], signals: &Signals) -> Result<BTreeSet<String>, Stop> {
        let mut command = self.cargo();
        command
            .args(["tree", "-p", &self.package, "--depth", "0"])
            .args(["--prefix", "none", "--format", "{f}"])
            .args(flags);

        let output = process::output(command, signals)?
            .map_err(|error| Stop::failed("cannot run cargo tree", error.to_string()))?;
        if !output.status.success() {
            return Err(Stop::failed(
                format!(
                    "cargo tree cannot list the features of package {}",
                    self.package
                ),
                String::from_utf8_lossy(&output.stderr),
            ));
        }
        let listed = String::from_utf8_lossy(&output.stdout);

        Ok(listed
            .lines()
            .next()
            .unwrap_or_default()
            .split(',')
            .filter(|feature| !feature.is_empty())
            .map(str::to_string)
            .collect())
    }

    pub fn package_root(&self) -> PathBuf {
        self.root.join(&self.package_dir)
    }

    pub fn in_package<'a>(&self, file: &'a str) -> Option<&'a str> {
        let file = Path::new(file).strip_prefix(&self.package_dir).ok()?;

        file.to_str()
    }

    pub fn file(&self, written: &str) -> Option<String> {
        let package = self.package_root();
        let file = from_package(&package, Path::new(written))?;

        package.join(&file).is_file().then_some(file)
    }

    pub fn require_file(&self, written: &str, named_by: impl Display) -> Result<String, Stop> {
        self.file(written).ok_or_else(|| {
            Stop::refused(
                format!(
                    "{named_by} {written}, which is not a file of package {}",
                    self.package
                ),
                "write the path relative to the package, such as src/lib.rs",
            )
        })
    }
}

fn from_package(package: &Path, written: &Path) -> Option<String> {
    let inside = written.strip_prefix(package).unwrap_or(written);

    let mut parts: Vec<&str> = Vec::new();
    for component in inside.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Normal(part) => parts.push(part.to_str()?),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }

    Some(parts.join("/"))
}

fn cargo() -> OsString {
    std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into())
}

fn metadata(args: &Args, signals: &Signals) -> Result<Metadata, Stop> {
    let mut command = Command::new(cargo());
    command.args(["metadata", "--format-version", "1", "--no-deps"]);
    if let Some(manifest) = &args.manifest_path {
        command.arg("--manifest-path").arg(manifest);
    }

    let output = process::output(command, signals)?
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

    let start = match &args.manifest_path {
        Some(manifest) => manifest
            .canonicalize()
            .ok()
            .and_then(|full_path| full_path.parent().map(Path::to_path_buf)),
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
pub(super) mod tests {
    use clap::Parser;

    use super::*;

    #[derive(Parser)]
    struct Given {
        #[command(flatten)]
        args: Args,
    }

    pub fn this_package() -> Workspace {
        let given = Given::parse_from(["gaps", "--manifest-path", "Cargo.toml"]);
        let signals = Signals::listen().expect("the signals register");

        Workspace::locate(&given.args, &signals).unwrap_or_else(|_| panic!("refused"))
    }

    #[test]
    fn a_manifest_path_with_no_directory_picks_the_package_of_this_directory() {
        assert_eq!(this_package().package, "orckales-cli");
    }

    #[test]
    fn a_file_of_the_package_has_one_name_however_it_is_written() {
        let workspace = this_package();
        let absolute = workspace.package_root().join("src/main.rs");

        for written in [
            "src/main.rs",
            "./src/main.rs",
            "src/./main.rs",
            "src//main.rs",
            "src/gaps/../main.rs",
            absolute.to_str().expect("the path is text"),
        ] {
            assert_eq!(
                workspace.file(written).as_deref(),
                Some("src/main.rs"),
                "{written}"
            );
        }
    }

    #[test]
    fn a_path_that_is_no_file_of_the_package_has_no_name() {
        let workspace = this_package();

        for written in [
            "",
            "src",
            "src/nothing.rs",
            "../orckales-core/src/lib.rs",
            "/src/main.rs",
        ] {
            assert_eq!(workspace.file(written), None, "{written}");
        }
    }
}
