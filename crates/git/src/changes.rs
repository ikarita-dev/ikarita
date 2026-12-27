//! The calls of the rule of the descriptions (10b, 11a, D341): the commit
//! of a base, the paths that a change touches, and the hunks of one file.
//! The change goes from a commit to the working folder (`map`, `check`)
//! or to the index of the environment (the hook `pre-commit`).
//!
//! Each call names the options that its output needs (`--no-renames`,
//! `--no-relative`, `--no-ext-diff`, `--no-textconv`, `--no-color`), so a
//! setting of the person changes nothing. With `-z`, git never quotes a
//! path.

use std::path::Path;

use super::history::{LITERAL, variables};
use super::{Git, GitError, succeeded};

/// The end of a change: the working folder, with the files that git does
/// not track and does not ignore, or the index of the environment (the
/// index of the commit in a hook).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Working,
    Index,
}

/// The paths of NUL-separated output, as text.
fn split_paths(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect()
}

/// git keeps a whole file and its hunks in memory, up to 512 MB of it. The
/// readers read no code file of this size, so a larger one has no hunks.
pub(crate) const NO_LARGE_FILE: &str = "core.bigFileThreshold=20m";

impl Git {
    /// The full hash of the commit of a revision
    /// (`git rev-parse -q --verify --end-of-options <revision>^{commit}`),
    /// or `None` when this clone has no such commit.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails for another reason.
    pub fn commit_of(&self, top: &Path, revision: &str) -> Result<Option<String>, GitError> {
        self.revision(top, &format!("{revision}^{{commit}}"))
    }

    /// The paths that differ between the commit `base` and the side:
    /// `git diff --name-only -z --no-renames [--cached] <base> --`, and for
    /// the working folder also the files that git does not track and does
    /// not ignore. A rename is a delete and a new file. With no base (no
    /// commit yet), each path of the side. Sorted, with no duplicate.
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails.
    pub fn changed_paths(
        &self,
        top: &Path,
        base: Option<&str>,
        side: Side,
    ) -> Result<Vec<String>, GitError> {
        let mut paths = match (base, side) {
            (None, Side::Working) => self
                .working_paths(top)?
                .iter()
                .map(|path| String::from_utf8_lossy(path).into_owned())
                .collect(),
            (None, Side::Index) => {
                const COMMAND: &str = "git ls-files";
                let args = ["ls-files", "-z", "--cached"];
                split_paths(&succeeded(self.call(top, &args, COMMAND)?, COMMAND)?.stdout)
            }
            (Some(base), side) => {
                const COMMAND: &str = "git diff";
                let mut args = vec!["diff", "--name-only", "-z", "--no-renames"];
                args.extend(["--no-relative", "--no-ext-diff", "--no-textconv"]);
                args.push("--ignore-submodules");
                if side == Side::Index {
                    args.push("--cached");
                }
                args.extend([base, "--"]);
                let finished = match side {
                    Side::Working => self.diff_working(top, &args, &[])?,
                    Side::Index => self.call(top, &args, COMMAND)?,
                };
                let finished =
                    succeeded(finished, COMMAND).map_err(|error| self.or_partial(top, error))?;
                let mut paths = split_paths(&finished.stdout);
                if side == Side::Working {
                    let same = self.drop_same(top, base, &paths)?;
                    paths.retain(|path| !same.contains(path));
                    const OTHERS: &str = "git ls-files";
                    let args = ["ls-files", "-z", "--others", "--exclude-standard"];
                    let others = succeeded(self.call(top, &args, OTHERS)?, OTHERS)?;
                    paths.extend(split_paths(&others.stdout));
                }
                paths
            }
        };
        paths.sort();
        paths.dedup();
        Ok(paths)
    }

    /// The files that differ between the commit `base` and the working
    /// folder, each with the letter of git: `A` for a new file, `D` for a
    /// removed one, another letter for a changed one
    /// (`git diff --name-status -z --no-renames <base> --`). The files that
    /// git does not track are not in it.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn changed_files(&self, top: &Path, base: &str) -> Result<Vec<(char, String)>, GitError> {
        const COMMAND: &str = "git diff";
        let mut args = vec!["diff", "--name-status", "-z", "--no-renames"];
        args.extend(["--no-relative", "--no-ext-diff", "--no-textconv"]);
        args.extend(["--ignore-submodules", base, "--"]);
        let finished = succeeded(self.diff_working(top, &args, &[])?, COMMAND)
            .map_err(|error| self.or_partial(top, error))?;
        let fields = split_paths(&finished.stdout);
        let mut files: Vec<(char, String)> = fields
            .as_chunks::<2>()
            .0
            .iter()
            .filter_map(|[letter, path]| Some((letter.chars().next()?, path.clone())))
            .collect();
        let paths: Vec<String> = files.iter().map(|(_, path)| path.clone()).collect();
        let same = self.drop_same(top, base, &paths)?;
        files.retain(|(_, path)| !same.contains(path));
        Ok(files)
    }

    /// The hunks of one file between the commit `base` and the side:
    /// `git diff --no-renames -U0 --inter-hunk-context=0 --no-relative
    /// --no-color --no-ext-diff --no-textconv [--cached] <base> -- <path>`,
    /// with a literal path. Gives the output as bytes, with `Binary files …`
    /// for a file over the limit of `NO_LARGE_FILE`.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn file_hunks(
        &self,
        top: &Path,
        base: &str,
        side: Side,
        path: &str,
    ) -> Result<Vec<u8>, GitError> {
        const COMMAND: &str = "git diff";
        let mut args = vec!["-c", NO_LARGE_FILE, "diff", "--no-renames"];
        args.extend(["-U0", "--inter-hunk-context=0"]);
        args.extend([
            "--no-relative",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules",
        ]);
        let side = match side {
            Side::Working if self.is_as_in_index(path) => Side::Index,
            side => side,
        };
        if side == Side::Index {
            args.push("--cached");
        }
        args.extend([base, "--", path]);
        let more = variables(&LITERAL);
        let finished = match side {
            Side::Working => self.diff_working(top, &args, &more)?,
            Side::Index => self.call_with(top, &args, COMMAND, &more, None)?,
        };
        Ok(succeeded(finished, COMMAND)?.stdout)
    }
}
