//! The calls of the git history for the change view (13a, 13b): the
//! changes that are not committed, the looks that are ancestors of
//! `HEAD` (`ancestry`), a shallow clone, the author time of a commit, the
//! hunks of a file against `HEAD`, the last change of the lines of a
//! description, the counts of the commits after it, and the reads of the
//! links to the code (`links`).
//!
//! Each call runs in `top`, the root of the worktree (13a). Each path
//! that the tool gives is a literal path from that root, never an option
//! and never pathspec magic: each call that takes a path sets the
//! pathspec variables of git (`LITERAL` below), so
//! that a variable of the person (`GIT_GLOB_PATHSPECS`,
//! `GIT_ICASE_PATHSPECS`) never makes a path match another file, and each
//! path comes after `--` or inside `-L <first>,<last>:<path>`.
//!
//! The output that the tool reads never depends on the setting of the
//! person: each call names the options that its output needs
//! (`--no-show-signature` and `--no-color` for `log`; `--no-renames` or
//! `-M`, `--inter-hunk-context=0` and `--no-relative` for `diff`;
//! `--renames` for `status`), so that `log.showSignature`, `color.ui`,
//! `diff.renames`, `diff.interHunkContext`, `diff.relative` and
//! `status.renames` change nothing. `%H` and `%at` are never decorated
//! or abbreviated, and the `-z` output of `status` is never quoted.

use std::ffi::OsStr;
use std::path::Path;

use super::changes::NO_LARGE_FILE;
use super::programs::Programs;
use super::reading::NO_LOCKS;
use super::{Git, GitError, succeeded};

mod ancestry;
mod first_parent;
mod links;
#[cfg(test)]
mod links_tests;
mod pass;

pub use pass::{Hunks, PassedCommit, RawChange, in_calls};

/// The lines `first` to `last` (from 1, both included) of a file, from
/// the root of the worktree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lines<'a> {
    pub path: &'a str,
    pub first: u32,
    pub last: u32,
}

/// One entry of `git status --porcelain=v1 -z`: the two letters `XY`
/// (the index, the working folder), the path from the root as bytes, and
/// the old path of a rename or a copy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusEntry {
    pub index: u8,
    pub worktree: u8,
    pub path: Vec<u8>,
    pub old: Option<Vec<u8>>,
}

/// The pathspec variables of each call with a literal path: each path is
/// literal, and no global magic of the environment applies.
pub(crate) const LITERAL: [(&str, &str); 4] = [
    ("GIT_LITERAL_PATHSPECS", "1"),
    ("GIT_GLOB_PATHSPECS", "0"),
    ("GIT_NOGLOB_PATHSPECS", "0"),
    ("GIT_ICASE_PATHSPECS", "0"),
];

/// The pathspec variables of `status` and of the gitlinks: no global
/// magic, so that the magic of the call (`:/`, `top`, `exclude`,
/// `literal`, `icase`) is the only one.
pub(crate) const NO_GLOBAL_MAGIC: [(&str, &str); 4] = [
    ("GIT_LITERAL_PATHSPECS", "0"),
    ("GIT_GLOB_PATHSPECS", "0"),
    ("GIT_NOGLOB_PATHSPECS", "0"),
    ("GIT_ICASE_PATHSPECS", "0"),
];

pub(crate) fn variables(
    pairs: &[(&'static str, &'static str)],
) -> Vec<(&'static str, &'static OsStr)> {
    pairs
        .iter()
        .map(|(key, value)| (*key, OsStr::new(*value)))
        .collect()
}

/// True when a line of output starts with a full commit:
/// `^[0-9a-f]{40,64}( |$)` (13b).
fn commit_line(line: &str) -> Option<&str> {
    let end = line.find(' ').unwrap_or(line.len());
    let commit = &line[..end];
    let hex = commit
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    ((40..=64).contains(&commit.len()) && hex).then_some(commit)
}

/// The `-L` argument of a range.
fn range_argument(lines: &Lines) -> String {
    format!("-L{},{}:{}", lines.first, lines.last, lines.path)
}

impl Git {
    /// The changes that are not committed (13a, "Now"):
    /// `git status --porcelain=v1 -z --untracked-files=all --renames
    /// --ignore-submodules=all -- :/ :(top,exclude,literal)<excluded>`,
    /// with no global pathspec magic. `excluded` is the map folder from
    /// the root (`docs/<name>`).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn status_entries(&self, top: &Path, excluded: &str) -> Result<Vec<StatusEntry>, GitError> {
        let exclude = format!(":(top,exclude,literal){excluded}");
        self.status(top, "--renames", &[":/", exclude.as_str()])
    }

    /// Each change of the worktree and of the index, a rename as a removed
    /// and a new path.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn changed_entries(&self, top: &Path) -> Result<Vec<StatusEntry>, GitError> {
        self.status(top, "--no-renames", &[":/"])
    }

    fn status(
        &self,
        top: &Path,
        renames: &str,
        paths: &[&str],
    ) -> Result<Vec<StatusEntry>, GitError> {
        const COMMAND: &str = "git status";
        let mut args = vec![
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            renames,
            "--ignore-submodules=all",
            "--",
        ];
        args.extend(paths);
        let mut more = variables(&NO_GLOBAL_MAGIC);
        more.extend(variables(&[NO_LOCKS]));
        let finished = self.call_as(Programs::NoFilter, top, &args, COMMAND, &more, None)?;
        let finished = succeeded(finished, COMMAND)?;
        let mut fields = finished.stdout.split(|byte| *byte == 0);
        let mut entries = Vec::new();
        while let Some(field) = fields.next() {
            // `XY <path>`; a rename or a copy is followed by its old path.
            if field.len() < 4 {
                continue;
            }
            let (index, worktree) = (field[0], field[1]);
            let old = if matches!(index, b'R' | b'C') {
                fields.next().map(<[u8]>::to_vec)
            } else {
                None
            };
            entries.push(StatusEntry {
                index,
                worktree,
                path: field[3..].to_vec(),
                old,
            });
        }
        self.without_same(top, entries)
    }

    /// `git rev-parse --is-shallow-repository`: `true` in a shallow clone.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn is_shallow(&self, top: &Path) -> Result<bool, GitError> {
        const COMMAND: &str = "git rev-parse";
        let args = ["rev-parse", "--is-shallow-repository"];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        Ok(String::from_utf8_lossy(&finished.stdout).trim() == "true")
    }

    /// The author time of a commit, in seconds since 1970:
    /// `git log --no-show-signature --no-color -1 --format=%at <commit> --`.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails or prints no number.
    pub fn author_time(&self, top: &Path, commit: &str) -> Result<i64, GitError> {
        const COMMAND: &str = "git log";
        let args = [
            "log",
            "--no-show-signature",
            "--no-color",
            "-1",
            "--format=%at",
            commit,
            "--",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        text.lines()
            .rev()
            .find_map(|line| line.trim().parse().ok())
            .ok_or_else(|| GitError::Failed {
                command: COMMAND.to_owned(),
                message: "its output has no time".to_owned(),
                details: Vec::new(),
            })
    }

    /// The hunks of files against `HEAD` (13b, "Changes that are not
    /// committed"): `git diff -M|--no-renames -U0 --inter-hunk-context=0
    /// --no-relative --no-color --no-ext-diff --no-textconv HEAD --
    /// <path> …`, with literal paths. Gives the output as bytes, with
    /// `Binary files …` for a file over the limit of `NO_LARGE_FILE`.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn diff_head(
        &self,
        top: &Path,
        paths: &[&str],
        renames: bool,
    ) -> Result<Vec<u8>, GitError> {
        const COMMAND: &str = "git diff";
        let mut args = vec!["-c", NO_LARGE_FILE, "diff"];
        args.push(if renames { "-M" } else { "--no-renames" });
        args.extend(["-U0", "--inter-hunk-context=0", "--no-relative"]);
        args.extend(["--no-color", "--no-ext-diff", "--no-textconv"]);
        args.push("--ignore-submodules");
        let in_index = paths.iter().any(|path| self.is_as_in_index(path));
        if in_index {
            args.push("--cached");
        }
        args.extend(["HEAD", "--"]);
        args.extend(paths);
        let more = variables(&LITERAL);
        let finished = if in_index {
            self.call_with(top, &args, COMMAND, &more, None)?
        } else {
            self.diff_working(top, &args, &more)?
        };
        let finished = succeeded(finished, COMMAND)?;
        Ok(finished.stdout)
    }

    /// The newest commit that changed any of the ranges at `HEAD`, and its
    /// author time (13b, "When the description last changed"):
    /// `git log --no-show-signature --no-color -n 1 --no-patch
    /// --format=%H%x20%at -L<f>,<l>:<path> … HEAD --`.
    /// `None` when git prints no commit, or when `ranges` is empty.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn last_change(
        &self,
        top: &Path,
        ranges: &[Lines],
    ) -> Result<Option<(String, i64)>, GitError> {
        const COMMAND: &str = "git log";
        if ranges.is_empty() {
            return Ok(None);
        }
        let ranges: Vec<String> = ranges.iter().map(range_argument).collect();
        let mut args = vec![
            "log",
            "--no-show-signature",
            "--no-color",
            "-n",
            "1",
            "--no-patch",
            "--format=%H%x20%at",
        ];
        args.extend(ranges.iter().map(String::as_str));
        args.extend(["HEAD", "--"]);
        let more = variables(&LITERAL);
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        Ok(text.lines().find_map(|line| {
            let commit = commit_line(line)?;
            let time = line[commit.len()..].trim().parse().ok()?;
            Some((commit.to_owned(), time))
        }))
    }

    /// The number of commits after `commit` that changed the lines of a
    /// module written inside a file (13b): the lines of
    /// `git log --no-show-signature --no-color --no-patch --format=%H
    /// -L<f>,<l>:<path> <commit>..HEAD --`
    /// that start with a commit.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn span_changes(&self, top: &Path, commit: &str, span: Lines) -> Result<u64, GitError> {
        const COMMAND: &str = "git log";
        let range = range_argument(&span);
        let after = format!("{commit}..HEAD");
        let args = [
            "log",
            "--no-show-signature",
            "--no-color",
            "--no-patch",
            "--format=%H",
            range.as_str(),
            after.as_str(),
            "--",
        ];
        let more = variables(&LITERAL);
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let count = text.lines().filter_map(commit_line).count();
        Ok(u64::try_from(count).unwrap_or(u64::MAX))
    }

    /// The number of commits after `commit` that changed any of the files
    /// (13b): `git rev-list --count <commit>..HEAD -- <file> …`, with
    /// literal paths. 0 when `files` is empty (no call).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails or prints no number.
    pub fn count_commits(&self, top: &Path, commit: &str, files: &[&str]) -> Result<u64, GitError> {
        const COMMAND: &str = "git rev-list";
        if files.is_empty() {
            return Ok(0);
        }
        let after = format!("{commit}..HEAD");
        let mut args = vec!["rev-list", "--count", after.as_str(), "--"];
        args.extend(files);
        let more = variables(&LITERAL);
        let finished = succeeded(self.call_with(top, &args, COMMAND, &more, None)?, COMMAND)?;
        String::from_utf8_lossy(&finished.stdout)
            .trim()
            .parse()
            .map_err(|_| GitError::Failed {
                command: COMMAND.to_owned(),
                message: "its output has no count".to_owned(),
                details: Vec::new(),
            })
    }
}
