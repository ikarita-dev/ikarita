//! The calls for the hooks and their setup (11a, 11b): the paths in the
//! git folder, the git setting, and the revisions.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use super::{Git, GitError, failed, succeeded};

impl Git {
    /// `git rev-parse --path-format=absolute --git-path <name>`: the path
    /// of the name in the git folder of the worktree (`hooks` follows
    /// `core.hooksPath`; with none, it is in the common git folder).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn git_path(&self, top: &Path, name: &str) -> Result<PathBuf, GitError> {
        const COMMAND: &str = "git rev-parse";
        let args = ["rev-parse", "--path-format=absolute", "--git-path", name];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let mut bytes = finished.stdout;
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        }
        Ok(PathBuf::from(OsString::from_vec(bytes)))
    }

    /// The environment of the calls.
    #[must_use]
    pub fn env(&self) -> &[(OsString, OsString)] {
        &self.env
    }

    /// The common git folder of the clone (`git rev-parse
    /// --git-common-dir`), made absolute against `top`, with no symbolic
    /// link resolved (11b).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn common_dir(&self, top: &Path) -> Result<PathBuf, GitError> {
        const COMMAND: &str = "git rev-parse";
        let args = ["rev-parse", "--git-common-dir"];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let mut bytes = finished.stdout;
        if bytes.last() == Some(&b'\n') {
            bytes.pop();
        }
        Ok(top.join(PathBuf::from(OsString::from_vec(bytes))))
    }

    /// The value of a key of the git setting, in any scope
    /// (`git config --get <key>`), or with `local` only in the setting of
    /// the clone (`--local`). `None` when the key is not set.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails for another reason.
    pub fn config_get(
        &self,
        top: &Path,
        key: &str,
        local: bool,
    ) -> Result<Option<String>, GitError> {
        const COMMAND: &str = "git config";
        let args: &[&str] = if local {
            &["config", "--local", "--get", key]
        } else {
            &["config", "--get", key]
        };
        let finished = self.call(top, args, COMMAND)?;
        match finished.code {
            Some(0) => {
                let text = String::from_utf8_lossy(&finished.stdout);
                Ok(Some(text.strip_suffix('\n').unwrap_or(&text).to_owned()))
            }
            Some(1) => Ok(None),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

    /// The value of a key that names a path, in any scope: git replaces `~`
    /// (`git config --type=path --get <key>`). `None` when it is not set.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails for another reason.
    pub fn config_path(&self, top: &Path, key: &str) -> Result<Option<PathBuf>, GitError> {
        const COMMAND: &str = "git config";
        let args = ["config", "--type=path", "--get", key];
        let finished = self.call(top, &args, COMMAND)?;
        match finished.code {
            Some(0) => {
                let mut bytes = finished.stdout;
                bytes.pop_if(|last| *last == b'\n');
                Ok(Some(PathBuf::from(OsString::from_vec(bytes))))
            }
            Some(1) => Ok(None),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

    /// `git config --local <key> <value>`.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn config_set_local(&self, top: &Path, key: &str, value: &str) -> Result<(), GitError> {
        const COMMAND: &str = "git config";
        let args = ["config", "--local", key, value];
        succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        Ok(())
    }

    /// `git config --local --unset <key>`; a key that is not set is no
    /// error (git exits 5).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails for another reason.
    pub fn config_unset_local(&self, top: &Path, key: &str) -> Result<(), GitError> {
        const COMMAND: &str = "git config";
        let finished = self.call(top, &["config", "--local", "--unset", key], COMMAND)?;
        match finished.code {
            Some(0 | 5) => Ok(()),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

    /// The normal text merge of three files in the folder, into `current`
    /// (`git merge-file -L current -L base -L other <current> <base>
    /// <other>`, 11d). True when it merged with no conflict.
    ///
    /// # Errors
    ///
    /// `Failed` when git could not merge them (for example a binary file)
    /// or the call failed.
    pub fn merge_file(
        &self,
        folder: &Path,
        current: &str,
        base: &str,
        other: &str,
    ) -> Result<bool, GitError> {
        const COMMAND: &str = "git merge-file";
        let args = [
            "merge-file",
            "-L",
            "current",
            "-L",
            "base",
            "-L",
            "other",
            "--",
            current,
            base,
            other,
        ];
        let finished = self.call(folder, &args, COMMAND)?;
        match finished.code {
            Some(0) => Ok(true),
            // The number of conflicts, at most 127; 255 is an error.
            Some(1..=127) => Ok(false),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

    /// The full hash of a revision (`git rev-parse -q --verify
    /// --end-of-options <revision>`), or `None` when it does not exist.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails for another reason.
    pub fn revision(&self, top: &Path, revision: &str) -> Result<Option<String>, GitError> {
        const COMMAND: &str = "git rev-parse";
        let args = ["rev-parse", "-q", "--verify", "--end-of-options", revision];
        let finished = self.call(top, &args, COMMAND)?;
        match finished.code {
            Some(0) => Ok(Some(
                String::from_utf8_lossy(&finished.stdout).trim().to_owned(),
            )),
            Some(1) => Ok(None),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

    /// The parents of `HEAD`, in their order (`git rev-parse HEAD^@`).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn head_parents(&self, top: &Path) -> Result<Vec<String>, GitError> {
        const COMMAND: &str = "git rev-parse";
        let finished = succeeded(self.call(top, &["rev-parse", "HEAD^@"], COMMAND)?, COMMAND)?;
        Ok(String::from_utf8_lossy(&finished.stdout)
            .lines()
            .map(str::to_owned)
            .filter(|line| !line.is_empty())
            .collect())
    }

    /// The subject of the last entry of the reflog of `HEAD`
    /// (`git reflog -1 --no-show-signature --format=%gs HEAD`), for
    /// example `cherry-pick: <subject>`; empty when there is none. With
    /// `--no-show-signature`, `log.showSignature` writes no text before
    /// the subject (11e).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn reflog_subject(&self, top: &Path) -> Result<String, GitError> {
        const COMMAND: &str = "git reflog";
        let args = [
            "reflog",
            "-1",
            "--no-show-signature",
            "--format=%gs",
            "HEAD",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        Ok(text.strip_suffix('\n').unwrap_or(&text).to_owned())
    }
}
