//! The `CommandRunner` of `cargo` and `go` (03e): the permitted
//! arguments, the search on the PATH, the folder of the tree, the
//! environment, the time limit of 60 seconds, and the removal of the root
//! from the standard error.

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use ikarita_model::{CommandRunner, Folder, Program, RunError, RunOutput};

use crate::arguments;
use crate::call::{Call, CallError, find_program};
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
];

/// Runs `cargo` and `go` for the readers, in the folders of one tree.
#[derive(Clone, Debug)]
pub struct LanguageRunner {
    root: PathBuf,
    path: Option<OsString>,
    root_text: RootText,
    limit: Duration,
}

impl LanguageRunner {
    /// The runner for the tree at the absolute root, with the PATH of the
    /// person.
    #[must_use]
    pub fn new(root: PathBuf) -> Self {
        Self::with_path(root, std::env::var_os("PATH"))
    }

    /// The runner for the tree at the absolute root, with this PATH. A
    /// test gives a PATH with fake programs.
    #[must_use]
    pub fn with_path(root: PathBuf, path: Option<OsString>) -> Self {
        let resolved = root.canonicalize().ok();
        let root_text = RootText::new(&root, resolved.as_deref());
        LanguageRunner {
            root,
            path,
            root_text,
            limit: LIMIT,
        }
    }
}

impl CommandRunner for LanguageRunner {
    fn run(&self, program: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError> {
        let command = arguments::check(program, args)?;
        let Some(found) = find_program(program.as_str(), self.path.as_deref()) else {
            return Err(RunError::MissingCommand { command: program });
        };
        let directory = if *folder == Folder::root() {
            self.root.clone()
        } else {
            self.root.join(folder.as_str())
        };
        let variables = match program {
            Program::Cargo => CARGO,
            Program::Go => GO,
        };
        let call = BOTH.iter().chain(variables).fold(
            Call::new(found, directory, self.limit).args(args),
            |call, (key, value)| call.env(key, value),
        );
        let failed = |message: String| RunError::CommandFailed {
            command: command.clone(),
            folder: folder.clone(),
            message: self.root_text.remove_from_text(&message),
        };
        match call.run() {
            Ok(finished) => Ok(RunOutput {
                stdout: finished.stdout,
                stderr: self.root_text.remove(&finished.stderr),
                success: finished.success,
            }),
            Err(CallError::TimedOut) => Err(failed(time_out_message(&command, self.limit))),
            Err(CallError::Start(error) | CallError::Running(error)) => {
                Err(failed(format!("\"{command}\" could not run: {error}")))
            }
        }
    }
}

/// The message of a time-out (03e): `"<command>" did not stop in 60
/// seconds`.
fn time_out_message(command: &str, limit: Duration) -> String {
    format!("\"{command}\" did not stop in {} seconds", limit.as_secs())
}

#[cfg(test)]
mod tests;
