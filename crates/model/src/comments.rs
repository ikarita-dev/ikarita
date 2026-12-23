//! The comments of a code file (29a, "The hash of the code"; D595): a reader finds them with its parse, and the core leaves them out of the hash of the code, so that a comment that comes, changes or goes is no change of the code.

use std::ops::Range;

use serde::{Deserialize, Serialize};

/// The most bytes of a file whose comments a reader finds: a larger file
/// keeps the hash of its bytes.
pub const COMMENTS_LIMIT: usize = 4 << 20;

/// What a reader found in one file, as ranges of bytes of the text with LF
/// line ends (`unix_text`), in the order of the file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Comments {
    /// The comments that change nothing in the program. A comment that is
    /// an instruction for a tool of the language is not one of them.
    pub comments: Vec<Range<usize>>,
    /// The tokens on more than one line (a string, a template): each byte
    /// of them counts, also an empty line.
    pub solid: Vec<Range<usize>>,
}

/// A request for the comments of files, to a parse child (03e).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommentsRequest {
    pub comments_of: Vec<String>,
}

/// The bytes with LF line ends; a file with a NUL byte as it is.
#[must_use]
pub fn unix_bytes(bytes: &[u8]) -> Vec<u8> {
    if !bytes.contains(&b'\r') || bytes.contains(&0) {
        return bytes.to_vec();
    }
    let mut out = Vec::with_capacity(bytes.len());
    for (at, &byte) in bytes.iter().enumerate() {
        match byte {
            b'\r' if bytes.get(at + 1) == Some(&b'\n') => {}
            b'\r' => out.push(b'\n'),
            _ => out.push(byte),
        }
    }
    out
}

/// The text in which a reader finds the comments: `None` for a file that
/// is not UTF-8, that has a NUL byte or a byte order mark, or that is too
/// large.
#[must_use]
pub fn unix_text(bytes: &[u8]) -> Option<String> {
    if bytes.len() > COMMENTS_LIMIT || bytes.contains(&0) || bytes.starts_with(b"\xEF\xBB\xBF") {
        return None;
    }
    String::from_utf8(unix_bytes(bytes)).ok()
}
