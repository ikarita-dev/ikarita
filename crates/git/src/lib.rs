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

mod ignore;
mod version;

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use ikarita_exec::{Call, CallError, Finished, find_program};

pub use version::{GitVersion, OLDEST};

/// The time limit of each git call (10a).
pub const LIMIT: Duration = Duration::from_secs(60);

/// The variables of git that hold a path. Git reads a relative path from
/// the current folder of the process that set it; each call runs in
/// another folder (`-C`), so the tool makes them absolute first.
const PATH_VARIABLES: [&str; 5] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_COMMON_DIR",
];

/// The variable of git that holds a list of paths, with `:` between them.
const PATH_LIST_VARIABLE: &str = "GIT_ALTERNATE_OBJECT_DIRECTORIES";

/// Why a git call gave no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GitError {
    /// No `git` on the `PATH`.
    Missing,
    /// The call failed, or did not stop in its time limit. `command` is
    /// `git <sub-command>`; `message` is the first line of its standard
    /// error (or the reason), and `details` the other lines.
    Failed {
        command: String,
        message: String,
        details: Vec<String>,
    },
}

impl fmt::Display for GitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GitError::Missing => formatter.write_str("the command \"git\" was not found"),
            GitError::Failed {
                command, message, ..
            } => write!(formatter, "\"{command}\" failed: {message}"),
        }
    }
}

impl std::error::Error for GitError {}

/// The `git` program and the environment of its calls.
#[derive(Clone, Debug)]
pub struct Git {
    program: PathBuf,
    env: Vec<(OsString, OsString)>,
    limit: Duration,
}

impl Git {
    /// Finds `git` on the `PATH` of the environment. The environment is the
    /// one of the process (or of a test), and `current` its current folder;
    /// the calls get the environment as it is, with `LC_ALL=C`, and with
    /// each relative path of a variable of git made absolute from
    /// `current`.
    ///
    /// # Errors
    ///
    /// `Missing` when the `PATH` has no `git`.
    pub fn find(env: &[(OsString, OsString)], current: &Path) -> Result<Git, GitError> {
        let path = env
            .iter()
            .rev()
            .find(|(key, _)| key == "PATH")
            .map(|(_, value)| value.as_os_str());
        let program = find_program("git", path).ok_or(GitError::Missing)?;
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
        })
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

    /// The paths of the working folder (03a): the tracked files and the
    /// files that git does not track and does not ignore
    /// (`git ls-files -z --cached --others --exclude-standard`), from the
    /// root, sorted in byte order, with no duplicate. Each path is as git
    /// gives it: the caller checks what is on the disk (a deleted file, a
    /// symbolic link, a submodule).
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
            .filter(|path| !path.is_empty())
            .map(<[u8]>::to_vec)
            .collect();
        paths.sort();
        paths.dedup();
        Ok(paths)
    }

    /// One call: `git -C <folder> <args>`, in the folder, with the clean
    /// environment and the time limit.
    fn call(&self, folder: &Path, args: &[&str], command: &str) -> Result<Finished, GitError> {
        let mut all: Vec<&OsStr> = vec![OsStr::new("-C"), folder.as_os_str()];
        all.extend(args.iter().map(OsStr::new));
        let call = self
            .env
            .iter()
            .fold(
                Call::new(&self.program, folder, self.limit).env_clear(),
                |call, (key, value)| call.env(key, value),
            )
            .args(all);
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

/// The value of a variable, with a relative path of a variable of git made
/// absolute from the current folder.
fn absolute_value(key: &OsStr, value: &OsStr, current: &Path) -> OsString {
    let absolute = |path: &[u8]| -> Vec<u8> {
        if path.is_empty() || path.starts_with(b"/") {
            path.to_vec()
        } else {
            current
                .join(OsStr::from_bytes(path))
                .into_os_string()
                .into_vec()
        }
    };
    let bytes = value.as_bytes();
    if PATH_VARIABLES.iter().any(|name| key == *name) {
        OsString::from_vec(absolute(bytes))
    } else if key == PATH_LIST_VARIABLE {
        let parts: Vec<Vec<u8>> = bytes.split(|byte| *byte == b':').map(absolute).collect();
        OsString::from_vec(parts.join(&b':'))
    } else {
        value.to_owned()
    }
}

/// The run when it exited with 0, else its error.
fn succeeded(finished: Finished, command: &str) -> Result<Finished, GitError> {
    if finished.success() {
        Ok(finished)
    } else {
        Err(failed(command, &finished.stderr))
    }
}

/// The error of a call that exited with a code that is not 0: the first
/// line of its standard error, and the other lines as details.
fn failed(command: &str, stderr: &[u8]) -> GitError {
    let text = String::from_utf8_lossy(stderr);
    let mut lines = text.lines().filter(|line| !line.trim().is_empty());
    let message = lines
        .next()
        .map_or_else(|| "it gave no message".to_owned(), str::to_owned);
    GitError::Failed {
        command: command.to_owned(),
        message,
        details: lines.map(str::to_owned).collect(),
    }
}

#[cfg(test)]
mod paths_tests;
#[cfg(test)]
mod tests;
