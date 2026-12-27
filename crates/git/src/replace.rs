//! The replacement of `HEAD` with a tree (11e; D120, D160): the same
//! parents, the same message byte for byte, the same author and
//! committer, and a signature again with the same key when the commit had
//! one. The new commit differs from the old one only in its tree and its
//! signature. It uses plumbing, so that no other hook runs.

mod object;
mod signature;
#[cfg(test)]
mod signing_tests;
#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use object::{Identity, Object};
use signature::{Signer, Unknown, signer};

use super::programs::Programs;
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
    /// The new commit would differ from `old` in more than its tree and
    /// its signature (11e): `reason` is the text of the warning
    /// `commit-not-replaced`, for example `it is signed with a key that is
    /// not the default key`.
    Refused { old: String, reason: String },
    /// `HEAD` is no longer the commit that the hook read.
    Moved { old: String },
    /// A git call failed; `old` is the commit, when the tool read it.
    Git {
        old: Option<String>,
        error: GitError,
    },
}

/// The reasons of `Refused`.
const OTHER_KEY: &str = "it is signed with a key that is not the default key";
const OTHER_KIND: &str = "it has a signature that is not OpenPGP or SSH";
const UNREADABLE: &str = "its signature cannot be read";
const NOT_COPIED: &str = "its author or committer cannot be copied exactly";

impl Git {
    /// Replaces `HEAD` with a commit of the tree, and gives the old and
    /// the new commit; `None` when the tree of `HEAD` is already the tree.
    /// `reflog` is the start of the message of the entry of the reflog;
    /// the tool adds the old commit and the commit to reset to for an
    /// undo (11e).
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
        let refused = |reason: &str| ReplaceError::Refused {
            old: old.clone(),
            reason: reason.to_owned(),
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
        let commit = Object::parse(&raw);
        if let Some(name) = commit.other_header() {
            return Err(ReplaceError::Header { old, name });
        }
        let author = commit
            .identity(b"author")
            .ok_or_else(|| refused(NOT_COPIED))?;
        let committer = commit
            .identity(b"committer")
            .ok_or_else(|| refused(NOT_COPIED))?;
        let signed = match commit.signature() {
            Some(bytes) => Some(signer(&bytes).map_err(|unknown| refused(reason(unknown)))?),
            None => None,
        };
        let parents = self.head_parents(top).map_err(with_old)?;
        let new = self
            .commit_tree(
                top,
                tree,
                &parents,
                commit.message,
                signed.as_ref(),
                [&author, &committer],
            )
            .map_err(with_old)?;
        let made = self.commit_bytes(top, &new).map_err(with_old)?;
        let made = Object::parse(&made);
        if made.without_tree_and_signature() != commit.without_tree_and_signature() {
            return Err(refused(NOT_COPIED));
        }
        let again = made.signature().map(|bytes| signer(&bytes));
        match (&signed, again) {
            (None, None) => {}
            (Some(old_key), Some(Ok(new_key))) if old_key.same_key(&new_key) => {}
            (None, Some(_)) | (Some(_), None) => return Err(refused(NOT_COPIED)),
            (Some(_), Some(_)) => return Err(refused(OTHER_KEY)),
        }
        let message = reflog_message(reflog, &old, parents.first());
        const UPDATE: &str = "git update-ref";
        let args = ["update-ref", "-m", &message, "HEAD", &new, &old];
        let finished = self
            .call_as(Programs::Kept, top, &args, UPDATE, &[], None)
            .map_err(with_old)?;
        if !finished.success() {
            if self.revision(top, "HEAD").map_err(with_old)?.as_deref() != Some(old.as_str()) {
                return Err(ReplaceError::Moved { old });
            }
            return Err(with_old(failed(UPDATE, &finished.stderr)));
        }
        Ok(Some(Replaced { old, new }))
    }

    /// `git commit-tree`: the tree, the parents, the message from a file,
    /// the author and the committer of the old commit, and `-S<key>`,
    /// `-S` or `--no-gpg-sign` (`commit.gpgSign` must not sign a commit
    /// that had no signature). Gives the new commit.
    fn commit_tree(
        &self,
        top: &Path,
        tree: &str,
        parents: &[String],
        message: &[u8],
        signed: Option<&Signer>,
        [author, committer]: [&Identity; 2],
    ) -> Result<String, GitError> {
        let folder = self.temp_folder(top)?;
        let file = folder.path().join("message");
        fs::write(&file, message).map_err(|error| write_error(&file, &error))?;
        let file = file.display().to_string();
        let sign = match signed {
            Some(key) => key.key_argument().unwrap_or_else(|| "-S".to_owned()),
            None => "--no-gpg-sign".to_owned(),
        };
        let mut args = vec!["commit-tree", tree];
        for parent in parents {
            args.extend(["-p", parent.as_str()]);
        }
        args.extend(["-F", file.as_str(), sign.as_str()]);
        let more: [(&str, &OsStr); 6] = [
            ("GIT_AUTHOR_NAME", &author.name),
            ("GIT_AUTHOR_EMAIL", &author.email),
            ("GIT_AUTHOR_DATE", &author.date),
            ("GIT_COMMITTER_NAME", &committer.name),
            ("GIT_COMMITTER_EMAIL", &committer.email),
            ("GIT_COMMITTER_DATE", &committer.date),
        ];
        const COMMAND: &str = "git commit-tree";
        let finished = self.call_as(Programs::Kept, top, &args, COMMAND, &more, None)?;
        let finished = succeeded(finished, COMMAND)?;
        Ok(String::from_utf8_lossy(&finished.stdout).trim().to_owned())
    }

    /// The bytes of a commit object (`git cat-file commit <commit>`).
    fn commit_bytes(&self, top: &Path, commit: &str) -> Result<Vec<u8>, GitError> {
        const COMMAND: &str = "git cat-file";
        let args = ["cat-file", "commit", commit];
        Ok(succeeded(self.call(top, &args, COMMAND)?, COMMAND)?.stdout)
    }
}

/// The reason of a signature whose key is not known.
fn reason(unknown: Unknown) -> &'static str {
    match unknown {
        Unknown::OtherKind => OTHER_KIND,
        Unknown::Unreadable => UNREADABLE,
    }
}

/// The message of the entry of the reflog (11e): `HEAD@{1}` is then the
/// replaced commit, so the message names it and the commit before it,
/// which undoes the merge, the cherry-pick or the revert.
fn reflog_message(start: &str, old: &str, parent: Option<&String>) -> String {
    let short = |hash: &str| hash.get(..12).unwrap_or(hash).to_owned();
    match parent {
        Some(parent) => format!(
            "{start} {}; to undo the commit, reset to {}",
            short(old),
            short(parent)
        ),
        None => format!("{start} {}", short(old)),
    }
}

fn missing_head() -> GitError {
    GitError::Failed {
        command: "git rev-parse".to_owned(),
        message: "HEAD is not a commit".to_owned(),
        details: Vec::new(),
    }
}
