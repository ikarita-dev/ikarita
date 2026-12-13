//! The environment of each git call of the tasks.
//!
//! A git hook sets variables such as `GIT_DIR`, `GIT_INDEX_FILE` and
//! `GIT_WORK_TREE`. A task that runs inside a hook must not give them to
//! its own git calls, or git would work on another repository. So each git
//! call starts with the environment without each variable whose name
//! starts with `GIT_`, and then sets only the variables that its caller
//! gives.

use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::Command;

#[cfg(test)]
mod tests;

pub struct GitEnv {
    inherited: Vec<(OsString, OsString)>,
    set: Vec<(OsString, OsString)>,
}

impl GitEnv {
    /// The environment of this process, with nothing set.
    pub fn from_process() -> GitEnv {
        GitEnv::new(std::env::vars_os().collect(), Vec::new())
    }

    /// An environment that a caller gives: `inherited` stands for the
    /// environment of the process, and `set` is set after the variables
    /// `GIT_*` of `inherited` are removed.
    pub fn new(inherited: Vec<(OsString, OsString)>, set: Vec<(OsString, OsString)>) -> GitEnv {
        GitEnv { inherited, set }
    }

    /// A `git -C <root>` command with this environment.
    pub fn command(&self, root: &Path) -> Command {
        let mut command = Command::new("git");
        command.env_clear();
        for (key, value) in &self.inherited {
            if !key.as_bytes().starts_with(b"GIT_") {
                command.env(key, value);
            }
        }
        for (key, value) in &self.set {
            command.env(key, value);
        }
        command.arg("-C").arg(root);
        command
    }
}
