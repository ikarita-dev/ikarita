//! The `CommandRunner` of `go` (03e): the permitted
//! arguments, the search on the PATH, the folder of the tree, the
//! environment, the time limit of 60 seconds, and the removal of the root
//! from the standard error.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use ikarita_model::{CommandRunner, Folder, ParseChannel, Program, ReaderId, RunError, RunOutput};

use crate::arguments;
use crate::call::{Call, CallError, find_program};
use crate::child::kept::Shelves;
use crate::child::{ChildProgram, ParseChildren};
use crate::search::search_path;
use crate::strip::RootText;

/// The time limit of each run of `go` (03e, 10a).
pub const LIMIT: Duration = Duration::from_secs(60);

/// The variables of each run, over the values of the person (03e).
const GO: &[(&str, &str)] = &[
    ("LC_ALL", "C"),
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

/// Runs `go` for the readers, in the folders of one tree.
#[derive(Clone, Debug)]
pub struct LanguageRunner {
    root: PathBuf,
    /// The root after its symbolic links are resolved.
    resolved: PathBuf,
    /// The `PATH` of the search and of the child, with no folder of the tree
    /// when it is a repository.
    path: OsString,
    root_text: RootText,
    limit: Duration,
    /// The program of the parse children; none: each reader parses in
    /// its own process (03e, "The parse child").
    children: Option<ChildProgram>,
    /// The replies that the tool keeps, if it keeps them.
    shelves: Option<Arc<dyn Shelves>>,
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
        let path = path.map(|path| search_path(&path, &root));
        Ok(LanguageRunner {
            root_text: RootText::new(&root, Some(&resolved)),
            root,
            resolved,
            path: path.unwrap_or_default(),
            limit: LIMIT,
            children: None,
            shelves: None,
        })
    }

    /// The runner with the parse children of this program (03e).
    #[must_use]
    pub fn with_parse_children(mut self, children: ChildProgram) -> Self {
        self.children = Some(children);
        self
    }

    /// The runner whose children find the replies of an earlier run (03e).
    #[must_use]
    pub fn with_shelves(mut self, shelves: Arc<dyn Shelves>) -> Self {
        self.shelves = Some(shelves);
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
        let children = ParseChildren::new(children, reader, self.root.clone());
        Some(Box::new(children.with_shelves(self.shelves.clone())))
    }

    fn run(&self, program: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError> {
        let command = arguments::check(program, args)?;
        let directory = self.directory(command, folder)?;
        let Some(found) = find_program(program.as_str(), Some(self.path.as_os_str())) else {
            return Err(RunError::MissingCommand { command: program });
        };
        let call = GO.iter().fold(
            Call::new(found, directory, self.limit)
                .args(args.iter().map(OsString::from))
                .env("PATH", &self.path),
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
