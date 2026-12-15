//! The `CommandRunner` of `cargo` and `go` (03e): the permitted
//! arguments, the search on the PATH, the folder of the tree, the
//! environment, the time limit of 60 seconds, and the removal of the root
//! from the standard error.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ikarita_model::{CommandRunner, Folder, ParseChannel, Program, ReaderId, RunError, RunOutput};

use crate::arguments;
use crate::call::{Call, CallError, absolute_folders, find_program};
use crate::channel::{self, channel_of};
use crate::child::{ChildProgram, ParseChild};
use crate::strip::RootText;

/// The time limit of each run of `cargo` or `go` (03e, 10a).
pub const LIMIT: Duration = Duration::from_secs(60);

/// The folder of each run of `cargo` (03e): outside each repository and
/// owned by the system, so that `rustup` reads no toolchain file of the
/// repository (`rust-toolchain.toml` with a `path` can run a program),
/// and `cargo` no `.cargo/config.toml` of it. Both search from the folder
/// of the run, not from the manifest. The runner reads the channel of the
/// toolchain file itself (see `channel`).
const CARGO_FOLDER: &str = "/";

/// The variables of each run, over the values of the person (03e).
const BOTH: &[(&str, &str)] = &[("LC_ALL", "C")];
const CARGO: &[(&str, &str)] = &[
    ("CARGO_NET_OFFLINE", "true"),
    ("RUSTUP_AUTO_INSTALL", "0"),
    ("RUSTC_WRAPPER", ""),
    ("RUSTC_WORKSPACE_WRAPPER", ""),
    ("CARGO_TERM_COLOR", "never"),
];
const GO: &[(&str, &str)] = &[
    ("GOTOOLCHAIN", "local"),
    ("GOPROXY", "off"),
    ("GOFLAGS", "-mod=readonly"),
    ("GOWORK", "off"),
    ("GOENV", "off"),
    ("GOOS", "linux"),
    ("GOARCH", "amd64"),
    ("CGO_ENABLED", "1"),
    ("GO111MODULE", "on"),
    ("GOAMD64", "v1"),
    ("GOEXPERIMENT", ""),
];

/// Runs `cargo` and `go` for the readers, in the folders of one tree.
#[derive(Clone, Debug)]
pub struct LanguageRunner {
    root: PathBuf,
    /// The root after its symbolic links are resolved.
    resolved: PathBuf,
    path: Option<OsString>,
    /// The `PATH` of the child: only the absolute folders of `path`.
    child_path: OsString,
    root_text: RootText,
    limit: Duration,
    /// The files of the tree: only a toolchain file in it counts (03e).
    files: Arc<BTreeSet<String>>,
    /// The program of the parse children; none: each reader parses in
    /// its own process (03e, "The parse child").
    children: Option<ChildProgram>,
}

impl LanguageRunner {
    /// The runner for the tree at the absolute root, with the PATH of the
    /// person.
    ///
    /// # Errors
    ///
    /// `Internal` when the root is not an absolute path of a folder that
    /// exists: a defect of the tool.
    pub fn new(root: &Path) -> Result<Self, RunError> {
        Self::with_path(root, std::env::var_os("PATH"))
    }

    /// The runner for the tree at the absolute root, with this PATH for the
    /// search and for the child. A test gives a PATH with fake programs.
    ///
    /// # Errors
    ///
    /// As `new`.
    pub fn with_path(root: &Path, path: Option<OsString>) -> Result<Self, RunError> {
        if !root.is_absolute() {
            return Err(internal(
                "the root of the tree is not an absolute path".to_owned(),
            ));
        }
        let root = std::path::absolute(root)
            .map_err(|error| internal(format!("the root of the tree is not valid: {error}")))?;
        let resolved = root.canonicalize().map_err(|error| {
            internal(format!("the root of the tree cannot be resolved: {error}"))
        })?;
        let folders = path.as_deref().map(absolute_folders).unwrap_or_default();
        // The folders come from a PATH, so they can be joined again.
        let child_path = std::env::join_paths(folders).unwrap_or_default();
        Ok(LanguageRunner {
            root_text: RootText::new(&root, Some(&resolved)),
            root,
            resolved,
            path,
            child_path,
            limit: LIMIT,
            files: Arc::default(),
            children: None,
        })
    }

    /// The runner with the files of the tree (03a). With no file, the
    /// runner reads no toolchain file.
    #[must_use]
    pub fn with_files(mut self, files: &[String]) -> Self {
        self.files = Arc::new(files.iter().cloned().collect());
        self
    }

    /// The runner with the parse children of this program (03e).
    #[must_use]
    pub fn with_parse_children(mut self, children: ChildProgram) -> Self {
        self.children = Some(children);
        self
    }

    /// The folder of a run, when it is in the tree.
    fn directory(&self, command: &str, folder: &Folder) -> Result<PathBuf, RunError> {
        let directory = if *folder == Folder::root() {
            self.root.clone()
        } else {
            self.root.join(folder.as_str())
        };
        let resolved = directory
            .canonicalize()
            .map_err(|error| self.could_not_run(command, folder, &error))?;
        if !resolved.starts_with(&self.resolved) {
            return Err(internal(format!("the folder {folder} is not in the tree")));
        }
        Ok(directory)
    }

    /// Checks that the manifest path is a file of the tree.
    fn check_manifest(&self, directory: &Path, manifest: &str) -> Result<(), RunError> {
        let in_tree = directory
            .join(manifest)
            .canonicalize()
            .is_ok_and(|resolved| resolved.starts_with(&self.resolved) && resolved.is_file());
        if in_tree {
            Ok(())
        } else {
            let message =
                format!("forbidden argument --manifest-path {manifest} for cargo metadata");
            Err(internal(self.root_text.remove_from_text(&message)))
        }
    }

    fn failed(&self, command: &str, folder: &Folder, message: &str) -> RunError {
        RunError::CommandFailed {
            command: command.to_owned(),
            folder: folder.clone(),
            message: self.root_text.remove_from_text(message),
        }
    }

    fn could_not_run(&self, command: &str, folder: &Folder, error: &std::io::Error) -> RunError {
        self.failed(
            command,
            folder,
            &format!("\"{command}\" could not run: {error}"),
        )
    }
}

impl CommandRunner for LanguageRunner {
    fn parse_channel(&self, reader: ReaderId) -> Option<Box<dyn ParseChannel>> {
        let children = self.children.clone()?;
        Some(Box::new(ParseChild::new(
            children,
            reader,
            self.root.clone(),
        )))
    }

    fn run(&self, program: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError> {
        let checked = arguments::check(program, args)?;
        let command = checked.command;
        let directory = self.directory(command, folder)?;
        if let Some(manifest) = checked.manifest_path {
            self.check_manifest(&directory, manifest)?;
        }
        let Some(found) = find_program(program.as_str(), self.path.as_deref()) else {
            return Err(RunError::MissingCommand { command: program });
        };
        let mut channel = None;
        let (variables, args, directory) = match program {
            Program::Cargo => {
                let manifest = directory.join(checked.manifest_path.unwrap_or("Cargo.toml"));
                // cargo takes only UTF-8 arguments, and the path must be
                // absolute: it runs in `/`.
                if manifest.to_str().is_none() {
                    return Err(self.failed(command, folder, ROOT_NOT_UTF8));
                }
                let tree = channel::Tree {
                    root: &self.root,
                    resolved: &self.resolved,
                    files: &self.files,
                };
                channel = channel_of(manifest.parent().unwrap_or(&directory), &tree);
                (
                    CARGO,
                    cargo_args(args, &directory, checked.manifest_path),
                    PathBuf::from(CARGO_FOLDER),
                )
            }
            Program::Go => (GO, args.iter().map(OsString::from).collect(), directory),
        };
        let mut call = BOTH.iter().chain(variables).fold(
            Call::new(found, directory, self.limit)
                .args(args)
                .env("PATH", &self.child_path),
            |call, (key, value)| call.env(key, value),
        );
        if let Some(channel) = &channel {
            call = call.env("RUSTUP_TOOLCHAIN", channel);
        }
        match call.run() {
            Ok(finished)
                if !finished.success() && channel.is_some() && not_installed(&finished.stderr) =>
            {
                let channel = channel.unwrap_or_default();
                Err(self.failed(command, folder, &not_installed_message(&channel)))
            }
            Ok(finished) => Ok(RunOutput {
                success: finished.success(),
                stdout: finished.stdout,
                stderr: self.root_text.remove(&finished.stderr),
            }),
            Err(CallError::TimedOut) => {
                Err(self.failed(command, folder, &time_out_message(command, self.limit)))
            }
            Err(CallError::Start(error) | CallError::Running(error)) => {
                Err(self.could_not_run(command, folder, &error))
            }
        }
    }
}

/// The arguments of `cargo`, with the absolute path of the manifest: the
/// `--manifest-path` of the call made absolute from the folder of the
/// run, or `<folder>/Cargo.toml` when the call has none.
fn cargo_args(args: &[&str], directory: &Path, manifest: Option<&str>) -> Vec<OsString> {
    let absolute = directory.join(manifest.unwrap_or("Cargo.toml"));
    let mut made: Vec<OsString> = Vec::with_capacity(args.len() + 2);
    let mut value_next = false;
    for &arg in args {
        if value_next {
            made.push(absolute.clone().into_os_string());
            value_next = false;
        } else if arg == "--manifest-path" {
            made.push(OsString::from(arg));
            value_next = true;
        } else if arg.starts_with("--manifest-path=") {
            let mut joined = OsString::from("--manifest-path=");
            joined.push(&absolute);
            made.push(joined);
        } else {
            made.push(OsString::from(arg));
        }
    }
    if manifest.is_none() {
        made.push(OsString::from("--manifest-path"));
        made.push(absolute.into_os_string());
    }
    made
}

/// True when `rustup` says that the toolchain of the run is not
/// installed: `error: toolchain '<name>' is not installed`.
fn not_installed(stderr: &[u8]) -> bool {
    let text = String::from_utf8_lossy(stderr);
    text.lines()
        .any(|line| line.starts_with("error: toolchain '") && line.ends_with("' is not installed"))
}

/// The message of a manifest whose absolute path is not UTF-8 (03e): the
/// files of the tree are UTF-8, so the root is not. The tool gives it its
/// own code (10d, `root-not-utf8`).
pub const ROOT_NOT_UTF8: &str =
    "the path of the repository is not valid UTF-8, and cargo takes only UTF-8 paths";

/// The message of a toolchain that is not installed (03e). The tool gives
/// it its own code and repair (10d, `toolchain-missing`).
fn not_installed_message(channel: &str) -> String {
    format!("{NOT_INSTALLED_START}{channel}{NOT_INSTALLED_END}")
}

const NOT_INSTALLED_START: &str = "needs the Rust toolchain ";
const NOT_INSTALLED_END: &str = ", which is not installed";

/// The channel when the message of a `CommandFailed` of the runner is the
/// message of a toolchain that is not installed, whole.
#[must_use]
pub fn missing_toolchain(message: &str) -> Option<&str> {
    let channel = message
        .strip_prefix(NOT_INSTALLED_START)?
        .strip_suffix(NOT_INSTALLED_END)?;
    channel::is_channel(channel).then_some(channel)
}

fn internal(message: String) -> RunError {
    RunError::Internal { message }
}

/// The message of a time-out (03e): `"<command>" did not stop in 60
/// seconds`.
fn time_out_message(command: &str, limit: Duration) -> String {
    format!("\"{command}\" did not stop in {} seconds", limit.as_secs())
}

#[cfg(test)]
mod tests;
