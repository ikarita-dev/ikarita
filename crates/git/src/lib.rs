//! Each call of git, as a typed function (16a). The tool reads git only
//! with the `git` command (10a).
//!
//! Each call runs as `git -C <folder> …`, with the time limit of 60
//! seconds (10a), with the environment that the caller gives, as git gave
//! it (11a, "The start of each event"): in a hook, `GIT_DIR`,
//! `GIT_INDEX_FILE`, `GIT_WORK_TREE` and the other variables of git stay,
//! so that the tool reads the repository and the index of that hook. The
//! only change is `LC_ALL=C`, which keeps the messages of git in English,
//! so that the tool can read them.

#![forbid(unsafe_code)]

mod blob;
mod changes;
mod commit;
mod environment;
mod error;
mod export;
mod filtered;
mod gitlinks;
mod history;
mod hooks;
mod ignore;
mod index;
mod programs;
mod reading;
mod reasons;
mod renames;
mod replace;
mod temp;
mod unwritten;
mod version;
mod working;

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use ikarita_exec::{Call, CallError, Finished, find_program, is_left_out, search_path};

pub use blob::IndexBlob;
pub use changes::Side;
pub use commit::{CommitError, Committed};
pub use error::GitError;
pub use export::{Export, Source};
pub use history::{Hunks, Lines, PassedCommit, RawChange, StatusEntry, in_calls};
pub use ignore::IgnoreRule;
pub use reasons::Reason;
pub use renames::Renames;
pub use replace::{ReplaceError, Replaced};
pub use temp::{TempFolder, remove_temporary_folders};
pub use unwritten::ReadFile;
pub use version::{GitVersion, OLDEST};
pub use working::WorkingBlobs;

#[cfg(test)]
use environment::PATH_VARIABLES;
use environment::absolute_value;
use error::{failed, succeeded};
use programs::{Named, Programs, VARIABLES};

/// The time limit of each git call (10a).
pub const LIMIT: Duration = Duration::from_secs(60);

/// The `git` program and the environment of its calls.
#[derive(Clone, Debug)]
pub struct Git {
    program: PathBuf,
    env: Vec<(OsString, OsString)>,
    limit: Duration,
    /// The name of the tool, the start of the name of each temporary
    /// folder of the tool (13a).
    name: String,
    /// A working folder and its index, when a call needed it (`reading`).
    index: Arc<OnceLock<(PathBuf, PathBuf)>>,
    /// The filters and the hooks of the configuration (`programs`).
    named: Arc<OnceLock<Named>>,
    /// The files under a filter that are as in the index (`filtered`).
    kept: Arc<Mutex<BTreeSet<String>>>,
}

impl Git {
    /// Finds `git` on the `PATH` of the environment, but in no folder of the
    /// repository of `current` (D1082). The environment is the
    /// one of the process (or of a test), and `current` its current folder;
    /// the calls get the environment as it is, with `LC_ALL=C`, and with
    /// each relative path of a variable of git made absolute from
    /// `current`.
    ///
    /// # Errors
    ///
    /// `Missing` when the `PATH` has no `git`; `LeftOut` when it is only in the
    /// repository.
    pub fn find(env: &[(OsString, OsString)], current: &Path) -> Result<Git, GitError> {
        let path = env
            .iter()
            .rev()
            .find(|(key, _)| key == "PATH")
            .map(|(_, value)| value);
        let search = path.map(|path| search_path(path, current));
        let program = find_program("git", search.as_deref()).ok_or_else(|| {
            match path.is_some_and(|path| is_left_out("git", path, current)) {
                true => GitError::LeftOut,
                false => GitError::Missing,
            }
        })?;
        let mut clean: Vec<(OsString, OsString)> = env
            .iter()
            .filter(|(key, _)| key != "LC_ALL")
            .map(|(key, value)| (key.clone(), absolute_value(key, value, current)))
            .collect();
        clean.push(("LC_ALL".into(), "C".into()));
        Ok(Git {
            program,
            env: clean,
            limit: LIMIT,
            name: String::from("tool"),
            index: Arc::default(),
            named: Arc::default(),
            kept: Arc::default(),
        })
    }

    /// The same git, with the name of the tool for its temporary folders.
    #[must_use]
    pub fn with_name(mut self, name: &str) -> Git {
        name.clone_into(&mut self.name);
        self
    }

    /// The value of a variable of the environment of the calls.
    fn var(&self, name: &str) -> Option<&OsStr> {
        self.env
            .iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_os_str())
    }

    /// The same git, with another time limit (for the tests).
    #[must_use]
    pub fn with_limit(mut self, limit: Duration) -> Git {
        self.limit = limit;
        self
    }

    /// `git --version`: the version, or `None` when the text has no three
    /// numbers after `git version ` (10a).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn version(&self, folder: &Path) -> Result<Option<GitVersion>, GitError> {
        let finished = self.call(folder, &["--version"], "git --version")?;
        let finished = succeeded(finished, "git --version")?;
        Ok(GitVersion::parse(&String::from_utf8_lossy(
            &finished.stdout,
        )))
    }

    /// The root of the working folder that holds the folder
    /// (`git rev-parse --show-toplevel`), or `None` when the folder is not
    /// inside the working folder of a git repository: outside a
    /// repository, in a bare repository, or inside the `.git` folder.
    ///
    /// # Errors
    ///
    /// `Failed` when git fails for another reason.
    pub fn toplevel(&self, folder: &Path) -> Result<Option<PathBuf>, GitError> {
        const COMMAND: &str = "git rev-parse";
        let finished = self.call(
            folder,
            &["rev-parse", "--is-inside-work-tree", "--show-toplevel"],
            COMMAND,
        )?;
        // The first line is `true` or `false`. The rest, without its last
        // line end, is the root: a folder name can hold a line end.
        let (inside, top) = match finished.stdout.iter().position(|byte| *byte == b'\n') {
            Some(end) => (&finished.stdout[..end], Some(&finished.stdout[end + 1..])),
            None => (finished.stdout.as_slice(), None),
        };
        let top = top.map(|top| top.strip_suffix(b"\n").unwrap_or(top));
        if inside == b"false" {
            return Ok(None);
        }
        if !finished.success() {
            if finished.stderr.starts_with(b"fatal: not a git repository") {
                return Ok(None);
            }
            return Err(failed(COMMAND, &finished.stderr));
        }
        match top {
            Some(top) if inside == b"true" && !top.is_empty() => {
                Ok(Some(PathBuf::from(OsString::from_vec(top.to_vec()))))
            }
            _ => Err(GitError::Failed {
                command: COMMAND.to_owned(),
                message: "its output has no root folder".to_owned(),
                details: Vec::new(),
            }),
        }
    }

    /// The way from a folder to the root of its working folder: `../` for
    /// each step, nothing at the root (`git rev-parse --show-cdup`).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn up_to_root(&self, folder: &Path) -> Result<String, GitError> {
        const COMMAND: &str = "git rev-parse";
        let finished = succeeded(
            self.call(folder, &["rev-parse", "--show-cdup"], COMMAND)?,
            COMMAND,
        )?;
        let text = String::from_utf8_lossy(&finished.stdout);
        Ok(text.trim_end().to_owned())
    }

    /// The paths of the working folder (03a): the tracked files and the
    /// files that git does not track and does not ignore
    /// (`git ls-files -z --cached --others --exclude-standard`), from the
    /// root, sorted in byte order, with no duplicate, and only the paths
    /// that `is_inside` accepts. Each path is as git gives it: the caller
    /// checks what is on the disk (a deleted file, a symbolic link, a
    /// submodule).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn working_paths(&self, root: &Path) -> Result<Vec<Vec<u8>>, GitError> {
        const COMMAND: &str = "git ls-files";
        let finished = self.call(
            root,
            &[
                "ls-files",
                "-z",
                "--cached",
                "--others",
                "--exclude-standard",
            ],
            COMMAND,
        )?;
        let finished = succeeded(finished, COMMAND)?;
        let mut paths: Vec<Vec<u8>> = finished
            .stdout
            .split(|byte| *byte == 0)
            .filter(|path| export::is_inside(path))
            .map(<[u8]>::to_vec)
            .collect();
        paths.sort();
        paths.dedup();
        Ok(paths)
    }

    /// One call: `git -C <folder> <args>`, in the folder, with the clean
    /// environment and the time limit.
    fn call(&self, folder: &Path, args: &[&str], command: &str) -> Result<Finished, GitError> {
        self.call_with(folder, args, command, &[], None)
    }

    /// One call with more variables, which win over the environment (for
    /// example `GIT_INDEX_FILE` of a temporary index of the tool, 11a), and
    /// with the bytes of a file as its standard input.
    fn call_with(
        &self,
        folder: &Path,
        args: &[&str],
        command: &str,
        more: &[(&str, &OsStr)],
        input: Option<&Path>,
    ) -> Result<Finished, GitError> {
        self.call_as(Programs::Off, folder, args, command, more, input)
    }

    /// One call, with the programs of the repository that it can start
    /// turned off (`programs`).
    fn call_as(
        &self,
        programs: Programs,
        folder: &Path,
        args: &[&str],
        command: &str,
        more: &[(&str, &OsStr)],
        input: Option<&Path>,
    ) -> Result<Finished, GitError> {
        let options = self.turned_off(folder, programs)?;
        let off = VARIABLES.iter().filter(|_| programs != Programs::Kept);
        let off = off.map(|(name, value)| (*name, OsStr::new(*value)));
        let more: Vec<(&str, &OsStr)> = off.chain(more.iter().copied()).collect();
        let mut all: Vec<&OsStr> = vec![OsStr::new("-C"), folder.as_os_str()];
        all.extend(options.iter().map(OsString::as_os_str));
        all.extend(args.iter().map(OsStr::new));
        let mut call = self
            .env
            .iter()
            .filter(|(key, _)| !more.iter().any(|(name, _)| key == name))
            .fold(
                Call::new(&self.program, folder, self.limit).env_clear(),
                |call, (key, value)| call.env(key, value),
            )
            .args(all);
        for (key, value) in more {
            call = call.env(key, value);
        }
        if let Some(input) = input {
            call = call.stdin_file(input);
        }
        call.run().map_err(|error| GitError::Failed {
            command: command.to_owned(),
            message: match error {
                CallError::TimedOut => {
                    format!("it did not stop in {} seconds", self.limit.as_secs())
                }
                CallError::Start(error) | CallError::Running(error) => error.to_string(),
            },
            details: Vec::new(),
        })
    }
}

#[cfg(test)]
mod adding_tests;
#[cfg(test)]
mod environment_tests;
#[cfg(test)]
mod filtered_tests;
#[cfg(test)]
mod freshness_tests;
#[cfg(test)]
mod gitlinks_tests;
#[cfg(test)]
mod history_tests;
#[cfg(test)]
mod ignore_tests;
#[cfg(test)]
mod paths_tests;
#[cfg(test)]
mod programs_tests;
#[cfg(test)]
mod reading_tests;
#[cfg(test)]
mod repair_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod unwritten_tests;
