//! The replacement of `HEAD` with a tree (11a, "Replacing HEAD with a
//! tree"; D120): the same parents, the same message byte for byte, the
//! same author, and a signature again when the commit had one. It uses
//! plumbing, so that no other hook runs.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::ffi::OsStringExt;
use std::path::Path;

use super::temp::write_error;
use super::{Git, GitError, failed, succeeded};

/// A commit that the tool replaced: the full hashes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replaced {
    pub old: String,
    pub new: String,
}

/// Why the tool did not replace `HEAD`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplaceError {
    /// The commit has a header that `git commit-tree` does not write again
    /// (`encoding`, `mergetag`, …): any header other than `tree`,
    /// `parent`, `author`, `committer` and `gpgsig…`. `old` is the commit,
    /// `name` the first such header.
    Header { old: String, name: String },
    /// `HEAD` is no longer the commit that the hook read.
    Moved { old: String },
    /// A git call failed; `old` is the commit, when the tool read it.
    Git {
        old: Option<String>,
        error: GitError,
    },
}

impl Git {
    /// Replaces `HEAD` with a commit of the tree, and gives the old and
    /// the new commit; `None` when the tree of `HEAD` is already the tree.
    /// `reflog` is the message of the entry of the reflog.
    ///
    /// # Errors
    ///
    /// See `ReplaceError`.
    pub fn replace_head(
        &self,
        top: &Path,
        tree: &str,
        reflog: &str,
    ) -> Result<Option<Replaced>, ReplaceError> {
        let git = |error| ReplaceError::Git { old: None, error };
        let old = self
            .revision(top, "HEAD")
            .map_err(git)?
            .ok_or_else(|| git(missing_head()))?;
        let with_old = |error| ReplaceError::Git {
            old: Some(old.clone()),
            error,
        };
        if self
            .revision(top, "HEAD^{tree}")
            .map_err(with_old)?
            .as_deref()
            == Some(tree)
        {
            return Ok(None);
        }
        let raw = self.commit_bytes(top, &old).map_err(with_old)?;
        let (headers, message) = match raw.windows(2).position(|pair| pair == b"\n\n") {
            Some(at) => (&raw[..at], &raw[at + 2..]),
            None => (&raw[..], &b""[..]),
        };
        let header = |name: &[u8]| {
            headers
                .split(|byte| *byte == b'\n')
                .any(|line| line.starts_with(name))
        };
        if let Some(name) = other_header(headers) {
            return Err(ReplaceError::Header { old, name });
        }
        let parents = self.head_parents(top).map_err(with_old)?;
        let author = self.author(top).map_err(with_old)?;
        let folder = self.temp_folder(top).map_err(with_old)?;
        let file = folder.path().join("message");
        fs::write(&file, message).map_err(|error| with_old(write_error(&file, &error)))?;
        let file = file.display().to_string();
        let mut args = vec!["commit-tree", tree];
        for parent in &parents {
            args.extend(["-p", parent.as_str()]);
        }
        args.extend(["-F", file.as_str()]);
        if header(b"gpgsig") {
            args.push("-S");
        }
        let more: Vec<(&str, &OsStr)> = ["GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL", "GIT_AUTHOR_DATE"]
            .into_iter()
            .zip(author.iter().map(OsString::as_os_str))
            .collect();
        const COMMAND: &str = "git commit-tree";
        let finished = self
            .call_with(top, &args, COMMAND, &more, None)
            .and_then(|finished| succeeded(finished, COMMAND))
            .map_err(with_old)?;
        let new = String::from_utf8_lossy(&finished.stdout).trim().to_owned();
        const UPDATE: &str = "git update-ref";
        let args = [
            "update-ref",
            "-m",
            reflog,
            "HEAD",
            new.as_str(),
            old.as_str(),
        ];
        let finished = self.call(top, &args, UPDATE).map_err(with_old)?;
        if !finished.success() {
            if self.revision(top, "HEAD").map_err(with_old)?.as_deref() != Some(old.as_str()) {
                return Err(ReplaceError::Moved { old });
            }
            return Err(with_old(failed(UPDATE, &finished.stderr)));
        }
        Ok(Some(Replaced { old, new }))
    }

    /// The bytes of a commit object (`git cat-file commit <commit>`).
    fn commit_bytes(&self, top: &Path, commit: &str) -> Result<Vec<u8>, GitError> {
        const COMMAND: &str = "git cat-file";
        let args = ["cat-file", "commit", commit];
        Ok(succeeded(self.call(top, &args, COMMAND)?, COMMAND)?.stdout)
    }

    /// The name, the e-mail and the date of the author of `HEAD`:
    /// `git log -1 --format=%an%x00%ae%x00%ad --date=raw HEAD`.
    /// The bytes stay as they are, so a name that is not UTF-8 is kept.
    fn author(&self, top: &Path) -> Result<Vec<OsString>, GitError> {
        const COMMAND: &str = "git log";
        let args = [
            "log",
            "-1",
            "--format=%an%x00%ae%x00%ad",
            "--date=raw",
            "HEAD",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let mut bytes = finished.stdout;
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        }
        let fields: Vec<OsString> = bytes
            .split(|byte| *byte == 0)
            .map(|field| OsString::from_vec(field.to_vec()))
            .collect();
        if fields.len() == 3 {
            Ok(fields)
        } else {
            Err(GitError::Failed {
                command: COMMAND.to_owned(),
                message: "its output has no author".to_owned(),
                details: Vec::new(),
            })
        }
    }
}

/// The name of the first header that the replacement would lose: each
/// header other than `tree`, `parent`, `author`, `committer` and those
/// that start with `gpgsig`. A line that starts with a space goes on with
/// the header above it.
fn other_header(headers: &[u8]) -> Option<String> {
    headers
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty() && !line.starts_with(b" "))
        .map(|line| {
            let end = line
                .iter()
                .position(|byte| *byte == b' ')
                .unwrap_or(line.len());
            &line[..end]
        })
        .find(|name| {
            !matches!(*name, b"tree" | b"parent" | b"author" | b"committer")
                && !name.starts_with(b"gpgsig")
        })
        .map(|name| String::from_utf8_lossy(name).into_owned())
}

fn missing_head() -> GitError {
    GitError::Failed {
        command: "git rev-parse".to_owned(),
        message: "HEAD is not a commit".to_owned(),
        details: Vec::new(),
    }
}
