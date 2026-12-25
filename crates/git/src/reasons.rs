//! The commits between two points, with the words that the author
//! wrote and the files of each one.

use std::path::Path;

use crate::{Git, GitError, succeeded};

/// One commit that is no merge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason {
    pub commit: String,
    /// The author time, in seconds since 1970.
    pub time: i64,
    /// The name of the author; it can be empty.
    pub author: String,
    pub subject: String,
    /// The text after the subject, as the author wrote it; it can be empty.
    pub body: String,
    pub files: Vec<String>,
}

/// What stands before each commit. A message has no NUL, and each text of
/// `FORMAT` starts with a space, so no message can hold it.
const START: &str = "\0\u{1}";

/// The hash, the author time, the author, the subject and the body.
const FORMAT: &str = "--format=%x00%x01%H%x00%at%x00 %an%x00 %s%x00 %b%x00";

/// One commit of the output: the fields, then its files, each after a NUL.
fn reason(record: &str) -> Option<Reason> {
    let mut fields = record.split('\0');
    let commit = fields.next()?.to_owned();
    if commit.len() < 40 || !commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let time = fields.next()?.parse().ok()?;
    let author = fields.next()?.strip_prefix(' ')?.to_owned();
    let subject = fields.next()?.strip_prefix(' ')?.to_owned();
    let body = fields.next()?.trim().to_owned();
    let files = fields
        .map(|path| path.trim_start_matches('\n'))
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect();
    Some(Reason {
        commit,
        time,
        author,
        subject,
        body,
        files,
    })
}

impl Git {
    /// The commits after `base` up to `head`, newest first, with no merge:
    /// the commits of a merge are in the list themselves.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn reasons(&self, top: &Path, base: &str, head: &str) -> Result<Vec<Reason>, GitError> {
        const COMMAND: &str = "git log";
        let range = format!("{base}..{head}");
        let args = [
            "log",
            "--no-show-signature",
            "--no-color",
            "--no-merges",
            "--name-only",
            "-M",
            "-z",
            FORMAT,
            range.as_str(),
            "--",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        Ok(text.split(START).filter_map(reason).collect())
    }
}
