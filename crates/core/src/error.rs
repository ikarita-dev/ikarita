//! The errors that stop the core (03a, 07a). Each stops the tool, and it
//! writes no map, also no part of a map (D59). The messages are made by
//! the binary (10d).

use std::fmt;

use ikarita_model::{ReaderError, ReaderId};

/// Why the core made no map data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreError {
    /// No reader recognises a file (07a, D59).
    NothingToMap,
    /// A reader gave an error: the error of the first reader in reader
    /// order that gave one (07a).
    Reader {
        reader: ReaderId,
        error: ReaderError,
    },
    /// A defect of the tool or of a reader: a failed check of the facts
    /// (03a, "The core checks the facts"). The message names the reader.
    Internal { message: String },
    /// A file of the tree cannot be read to compute its hash.
    ReadFailed { path: String, message: String },
}

impl fmt::Display for CoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::NothingToMap => formatter.write_str("no reader recognises a file"),
            CoreError::Reader { reader, error } => {
                write!(formatter, "the reader {reader} gave an error: {error:?}")
            }
            CoreError::Internal { message } => write!(formatter, "internal error: {message}"),
            CoreError::ReadFailed { path, message } => {
                write!(formatter, "{path} cannot be read ({message})")
            }
        }
    }
}

impl std::error::Error for CoreError {}

/// The internal error of a failed check of the facts of a reader.
pub(crate) fn defect(reader: ReaderId, message: impl fmt::Display) -> CoreError {
    CoreError::Internal {
        message: format!("the reader {reader} gave {message}"),
    }
}
