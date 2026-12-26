//! The files that the first-parent line of `HEAD` changed since an older
//! commit (13b, "The ages of an older `HEAD`").

use std::collections::HashSet;
use std::path::Path;

use super::commit_line;
use crate::{Git, GitError, succeeded};

/// The most commits of the line: over it, the ages are asked again.
const MOST: &str = "1000";

impl Git {
    /// Each path that a commit after `old` on the first-parent line of
    /// `head` changes against its first parent; the old and the new path of
    /// a rename. `None` when `old` is not on this line, or is too far.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails, for example for a commit that is gone.
    pub fn first_parent_changes(
        &self,
        top: &Path,
        old: &str,
        head: &str,
    ) -> Result<Option<HashSet<String>>, GitError> {
        const COMMAND: &str = "git log";
        let range = format!("{old}..{head}");
        let args = [
            "log",
            "--no-show-signature",
            "--no-color",
            "--first-parent",
            "-m",
            "-n",
            MOST,
            "--no-renames",
            "--no-relative",
            "--no-ext-diff",
            "--name-only",
            "-z",
            "--format=%x01%H %P",
            range.as_str(),
            "--",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let mut paths = HashSet::new();
        // The first parent of the last commit: the line goes on there.
        let mut next = None;
        for field in text.split('\0') {
            let field = field.trim_start_matches('\n');
            match field
                .strip_prefix('\u{1}')
                .filter(|line| commit_line(line).is_some())
            {
                Some(line) => next = line.split(' ').nth(1).map(str::to_owned),
                None if field.is_empty() => {}
                None => {
                    paths.insert(field.to_owned());
                }
            }
        }
        Ok((next.as_deref() == Some(old)).then_some(paths))
    }
}
