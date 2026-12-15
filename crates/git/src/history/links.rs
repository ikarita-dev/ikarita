//! The calls for the links to the code (12e, "A place in the code") and
//! for the date of `HEAD` (14a, `commit.date`): the committer time of a
//! commit, the address of the remote `origin`, and whether a branch of
//! `origin` contains a commit. None of them uses the network.
//!
//! The output never depends on the setting of the person: `log` gets
//! `--no-show-signature` and `--no-color`, and `%ct` is never decorated;
//! `for-each-ref` gets its own `--format`. A commit is a full object name
//! that the caller checked, and it comes after `--end-of-options` (or as
//! the value of `--contains=`), so it is never read as an option.
//!
//! The address of `origin` is given only to the caller, which keeps two
//! checked names of it at most (12e, step 2); an error of these calls
//! holds the message of git, never the address.

use std::path::Path;

use crate::{Git, GitError, failed, succeeded};

/// True for a full commit of 40 or 64 lowercase hexadecimal digits.
fn full_commit(commit: &str) -> bool {
    matches!(commit.len(), 40 | 64)
        && commit
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn not_a_commit(command: &str) -> GitError {
    GitError::Failed {
        command: command.to_owned(),
        message: "the commit is not a full object name".to_owned(),
        details: Vec::new(),
    }
}

impl Git {
    /// The committer time of a commit, in seconds since 1970 (14a,
    /// `commit.date`): `git log --no-show-signature --no-color -1
    /// --format=%ct --end-of-options <commit> --`.
    ///
    /// # Errors
    ///
    /// `Failed` when the commit is not a full object name, when the call
    /// fails, or when it prints no number.
    pub fn committer_time(&self, top: &Path, commit: &str) -> Result<i64, GitError> {
        const COMMAND: &str = "git log";
        if !full_commit(commit) {
            return Err(not_a_commit(COMMAND));
        }
        let args = [
            "log",
            "--no-show-signature",
            "--no-color",
            "-1",
            "--format=%ct",
            "--end-of-options",
            commit,
            "--",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        String::from_utf8_lossy(&finished.stdout)
            .lines()
            .rev()
            .find_map(|line| line.trim().parse().ok())
            .ok_or_else(|| GitError::Failed {
                command: COMMAND.to_owned(),
                message: "its output has no time".to_owned(),
                details: Vec::new(),
            })
    }

    /// The address of the remote `origin` (12e, step 1):
    /// `git remote get-url origin`, the first line of its output. `None`
    /// when the repository has no remote `origin`.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails for another reason.
    pub fn origin_address(&self, top: &Path) -> Result<Option<String>, GitError> {
        const COMMAND: &str = "git remote";
        let finished = self.call(top, &["remote", "get-url", "origin"], COMMAND)?;
        if !finished.success() {
            // Git 2.31 and later exit with 2, older git with 128; both
            // print this message.
            if String::from_utf8_lossy(&finished.stderr).contains("No such remote") {
                return Ok(None);
            }
            return Err(failed(COMMAND, &finished.stderr));
        }
        Ok(String::from_utf8_lossy(&finished.stdout)
            .lines()
            .next()
            .map(|line| line.trim_end_matches('\r').to_owned())
            .filter(|line| !line.is_empty()))
    }

    /// True when a branch of the remote `origin` contains the commit (12e,
    /// step 3): `git for-each-ref --count=1 --format=%(refname)
    /// --contains=<commit> refs/remotes/origin/` prints at least one line.
    ///
    /// # Errors
    ///
    /// `Failed` when the commit is not a full object name, or when the
    /// call fails.
    pub fn origin_contains(&self, top: &Path, commit: &str) -> Result<bool, GitError> {
        const COMMAND: &str = "git for-each-ref";
        if !full_commit(commit) {
            return Err(not_a_commit(COMMAND));
        }
        let contains = format!("--contains={commit}");
        let args = [
            "for-each-ref",
            "--count=1",
            "--format=%(refname)",
            contains.as_str(),
            "refs/remotes/origin/",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        Ok(finished
            .stdout
            .iter()
            .any(|byte| !byte.is_ascii_whitespace()))
    }
}
