//! The outside commands of a reader and the errors of a reader (03a):
//! the `CommandRunner`, its output and its errors, and `ReaderError`.
//! The runner itself is in the exec crate (03e).

use crate::map::Place;
use crate::parse::ParseChannel;
use crate::stable_name::{Folder, StableName};
use crate::values::{Program, ReaderId};

/// Runs `go` for a reader, in a folder of the tree (03a, 03e).
/// The runner knows the root of the tree, so `folder` is relative to it.
/// The readers run at the same time, so a runner can be shared between
/// threads.
pub trait CommandRunner: Send + Sync {
    /// Runs the command with the arguments in the folder.
    ///
    /// # Errors
    ///
    /// See `RunError`.
    fn run(&self, program: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError>;

    /// A new channel to a parse child for one run of the reader (03e,
    /// "The parse child"); `None` when this runner has no child: the
    /// reader then serves its own requests in its process.
    fn parse_channel(&self, _reader: ReaderId) -> Option<Box<dyn ParseChannel>> {
        None
    }
}

/// The output of one run. `stderr` holds no path of the root of the tree:
/// the runner removes it (03a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunOutput {
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    pub success: bool,
}

/// Why the runner did not give an output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RunError {
    /// The command is not on the `PATH`.
    MissingCommand { command: Program },
    /// The run did not stop in its time limit, or the command could not
    /// start or be waited for (03e). `command` is the name of the call
    /// (`go list -m` or `go list`).
    CommandFailed {
        command: String,
        folder: Folder,
        message: String,
    },
    /// A defect of the tool: a forbidden or missing argument.
    Internal { message: String },
}

/// An error that stops the tool (03a). The messages are in 10d.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReaderError {
    /// A file of the tree that the reader reads itself cannot be read;
    /// `message` is the message of the system.
    ReadFailed { path: String, message: String },
    /// `go` fails for a reason that is not in a manifest.
    CommandFailed {
        command: String,
        folder: Folder,
        message: String,
    },
    /// Two parts get the same stable name (02d), with their places.
    SameStableName {
        name: StableName,
        places: Vec<Place>,
    },
    /// A defect of the tool.
    Internal { message: String },
}
