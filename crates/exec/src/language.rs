//! The `CommandRunner` of `cargo` and `go` (03e): the permitted
//! arguments, the search on the PATH, the folder of the tree, the
//! environment, the time limit of 60 seconds, and the removal of the root
//! from the standard error.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ikarita_model::{CommandRunner, Folder, Program, RunError, RunOutput};

use crate::arguments;
use crate::call::{Call, CallError, absolute_folders, find_program};
use crate::strip::RootText;

/// The time limit of each run of `cargo` or `go` (03e, 10a).
pub const LIMIT: Duration = Duration::from_secs(60);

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
        })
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
        let variables = match program {
            Program::Cargo => CARGO,
            Program::Go => GO,
        };
        let call = BOTH.iter().chain(variables).fold(
            Call::new(found, directory, self.limit)
                .args(args)
                .env("PATH", &self.child_path),
            |call, (key, value)| call.env(key, value),
        );
        match call.run() {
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
