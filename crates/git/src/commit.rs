//! The commit of one file from the page (29c, "Commit"; D525): what stops it before git runs, the commit of only that path, and why git refused.

use std::path::Path;
use std::time::Duration;

use super::history::{LITERAL, variables};
use super::programs::Programs;
use super::{Git, GitError, failed, succeeded};

/// The time limit of a commit: the hooks of the person run in it.
const COMMIT_LIMIT: Duration = Duration::from_secs(600);

/// A state of the repository in which git makes no commit of one path.
const STATES: [(&str, &str); 6] = [
    ("MERGE_HEAD", "merge"),
    ("rebase-merge", "rebase"),
    ("rebase-apply", "rebase"),
    ("CHERRY_PICK_HEAD", "cherry-pick"),
    ("REVERT_HEAD", "revert"),
    ("sequencer", "cherry-pick"),
];

/// A commit that git made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Committed {
    /// The full hash.
    pub commit: String,
    /// True when `HEAD` is on no branch.
    pub detached: bool,
    /// The standard error of git and of the hooks.
    pub said: String,
}

/// Why git made no commit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommitError {
    /// git has no name or no e-mail for the commit.
    Identity,
    /// A hook stopped the commit: its lines.
    Hook(Vec<String>),
    Git(GitError),
}

impl From<GitError> for CommitError {
    fn from(error: GitError) -> Self {
        CommitError::Git(error)
    }
}

impl Git {
    /// The operation of git that waits in this worktree: `merge`,
    /// `rebase`, `cherry-pick` or `revert`.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails.
    pub fn waiting(&self, top: &Path) -> Result<Option<&'static str>, GitError> {
        for (file, word) in STATES {
            if std::fs::symlink_metadata(self.git_path(top, file)?).is_ok() {
                return Ok(Some(word));
            }
        }
        Ok(None)
    }

    /// True when the file of the working folder is the file of `HEAD`.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails.
    pub fn same_as_head(&self, top: &Path, path: &str) -> Result<bool, GitError> {
        const COMMAND: &str = "git diff";
        if self.blob_hash(top, "HEAD", path)?.is_none() {
            return Ok(false);
        }
        let mut args = vec!["diff", "--quiet", "--no-ext-diff", "--ignore-submodules"];
        args.extend(["HEAD", "--", path]);
        let more = variables(&LITERAL);
        let finished = self.diff_working(top, &args, &more)?;
        match finished.code {
            Some(0) => Ok(true),
            Some(1) => Ok(!self.drop_same(top, "HEAD", &[path.to_owned()])?.is_empty()),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

    /// `git commit --only -m <message> -- <path>`: a commit of only that
    /// path; each other staged path stays staged and out of the commit.
    /// The hooks run as for each commit. A file that git does not know
    /// yet is made known first (`git add --intent-to-add`), and forgotten
    /// again when git makes no commit.
    ///
    /// # Errors
    ///
    /// `CommitError`.
    pub fn commit_only(
        &self,
        top: &Path,
        path: &str,
        message: &str,
    ) -> Result<Committed, CommitError> {
        const COMMAND: &str = "git commit";
        for who in ["GIT_AUTHOR_IDENT", "GIT_COMMITTER_IDENT"] {
            if !self.call(top, &["var", who], "git var")?.success() {
                return Err(CommitError::Identity);
            }
        }
        let known = self
            .index_paths(top, None, path)?
            .contains(&path.to_owned());
        if !known {
            let args = ["--literal-pathspecs", "add", "--intent-to-add", "--", path];
            let added = self.call_as(Programs::Kept, top, &args, "git add", &[], None)?;
            succeeded(added, "git add")?;
        }
        let args = [
            "--literal-pathspecs",
            "commit",
            "--only",
            "-m",
            message,
            "--",
            path,
        ];
        let finished = self.clone().with_limit(COMMIT_LIMIT).call_as(
            Programs::Kept,
            top,
            &args,
            COMMAND,
            &[],
            None,
        );
        let made = matches!(&finished, Ok(finished) if finished.success());
        if !made && !known {
            let args = [
                "--literal-pathspecs",
                "rm",
                "--cached",
                "-q",
                "-f",
                "--",
                path,
            ];
            let _ = self.call_as(Programs::Kept, top, &args, "git rm", &[], None);
        }
        let finished = finished?;
        if !made {
            let error = failed(COMMAND, &finished.stderr);
            // git itself stops with 128; 1 is the refusal of a hook.
            return Err(match (finished.code, error) {
                (
                    Some(1),
                    GitError::Failed {
                        message, details, ..
                    },
                ) => {
                    let mut lines = vec![message];
                    lines.extend(details);
                    CommitError::Hook(lines)
                }
                (_, error) => CommitError::Git(error),
            });
        }
        let head = ["symbolic-ref", "-q", "HEAD"];
        Ok(Committed {
            commit: self.revision(top, "HEAD")?.unwrap_or_default(),
            detached: !self.call(top, &head, "git symbolic-ref")?.success(),
            said: String::from_utf8_lossy(&finished.stderr).into_owned(),
        })
    }

    /// The time now as git writes it in a commit: seconds since 1970 and
    /// the offset of the clock (`+0900`), from `git var
    /// GIT_COMMITTER_IDENT` with a fixed name, so that it needs no
    /// identity of the person.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails or prints no time.
    pub fn clock(&self, top: &Path) -> Result<(i64, String), GitError> {
        const COMMAND: &str = "git var";
        let args = [
            "-c",
            "user.name=x",
            "-c",
            "user.email=x",
            "var",
            "GIT_COMMITTER_IDENT",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let mut words = text.trim().rsplit(' ');
        let offset = words.next().unwrap_or_default().to_owned();
        let time = words.next().and_then(|time| time.parse().ok());
        time.map(|time| (time, offset))
            .ok_or_else(|| GitError::Failed {
                command: COMMAND.to_owned(),
                message: "its output has no time".to_owned(),
                details: Vec::new(),
            })
    }
}
