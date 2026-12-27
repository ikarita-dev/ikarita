//! One pass over the history (13b, "One pass for many ages"): the commits
//! before `HEAD`, the files that each one changes against each parent, the
//! hunks of some of these changes, and the number of lines of a file. A few
//! calls of git in place of two for each part.

mod patch;

use std::collections::HashMap;
use std::path::Path;

pub use patch::Hunks;
use patch::read_hunks;

use super::{LITERAL, commit_line, variables};
use crate::changes::NO_LARGE_FILE;
use crate::unwritten::write_list;
use crate::{Git, GitError, succeeded};

const DIFF_TREE: &str = "git diff-tree";

/// The most bytes of paths in the arguments of one call.
const ARGUMENTS: usize = 64 * 1024;

/// The tree with no file, for the two forms of the ids of git.
const NO_FILE: [&str; 2] = [
    "4b825dc642cb6eb9a060e54bf8d69288fbee4904",
    "6ef19b41225c5369f1c104d45d8d85efa9b057b53b14b4b9b939dd74decc5321",
];

/// One commit, with its author time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassedCommit {
    pub id: String,
    pub time: i64,
    pub parents: Vec<String>,
}

/// One file that a commit changes against one parent, or against nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawChange<'a> {
    /// The letter of git: `A`, `D`, `M` or `T`.
    pub status: u8,
    pub old: &'a str,
    pub new: &'a str,
    pub path: &'a [u8],
}

impl Git {
    /// The commit `head` and the ones before it, at most `most`; a parent can
    /// be one that is not in the list.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn passed_commits(
        &self,
        top: &Path,
        head: &str,
        most: usize,
    ) -> Result<Vec<PassedCommit>, GitError> {
        const COMMAND: &str = "git log";
        let most = most.to_string();
        let args = [
            "log",
            "--no-show-signature",
            "--no-color",
            "-n",
            &most,
            "--format=%H %at %P",
            head,
            "--",
        ];
        let finished = succeeded(self.call(top, &args, COMMAND)?, COMMAND)?;
        let text = String::from_utf8_lossy(&finished.stdout);
        let commit = |line: &str| {
            let id = commit_line(line)?.to_owned();
            let mut rest = line[id.len()..].split_whitespace();
            let time = rest.next()?.parse().ok()?;
            Some(PassedCommit {
                id,
                time,
                parents: rest.map(str::to_owned).collect(),
            })
        };
        Ok(text.lines().filter_map(commit).collect())
    }

    /// Gives `each` the changes of each pair, in the order of the pairs: a
    /// commit against one parent, or a first commit against nothing. A rename
    /// is a removed and a new path.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails or does not answer each pair.
    pub fn raw_changes(
        &self,
        top: &Path,
        pairs: &[(&str, Option<&str>)],
        mut each: impl FnMut(usize, RawChange),
    ) -> Result<(), GitError> {
        let args = ["--raw", "-z", "--no-abbrev"];
        let out = self.diff_trees(top, pairs, &args, &[])?;
        let mut fields = out.split(|byte| *byte == 0);
        let mut at = None;
        while let Some(field) = fields.next() {
            let Some(entry) = field.strip_prefix(b":") else {
                at = next_pair(at, field, pairs)?;
                continue;
            };
            let entry = std::str::from_utf8(entry).unwrap_or_default();
            let parts: Vec<&str> = entry.split(' ').collect();
            let (Some(pair), &[_, _, old, new, status], Some(path)) =
                (at, &parts[..], fields.next())
            else {
                return Err(no_answer());
            };
            let status = status.bytes().next().unwrap_or(b'?');
            let change = RawChange {
                status,
                old,
                new,
                path,
            };
            each(pair, change);
        }
        all_answered(at, pairs)
    }

    /// The hunk headers of the changes of `paths` in the pairs, by their
    /// blobs. The lines of the hunks are the ones of `git log -L`: the same
    /// algorithm, and no setting of the person. `paths` goes in one call: the
    /// caller divides it (`in_calls`).
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails or does not answer each pair.
    pub fn blob_hunks(
        &self,
        top: &Path,
        pairs: &[(&str, Option<&str>)],
        paths: &[&str],
    ) -> Result<Hunks, GitError> {
        let args = [
            "-p",
            "-U0",
            "--full-index",
            "--diff-algorithm=myers",
            "--no-indent-heuristic",
            "--inter-hunk-context=0",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
        ];
        let out = self.diff_trees(top, pairs, &args, paths)?;
        read_hunks(&out, pairs)
    }

    /// The number of lines of each of `paths` at `head`; none for a file that
    /// git shows as binary, and for a path that is no file there.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails.
    pub fn line_counts(
        &self,
        top: &Path,
        head: &str,
        paths: &[&str],
    ) -> Result<HashMap<String, u32>, GitError> {
        let empty = NO_FILE.iter().find(|id| id.len() == head.len());
        let Some(empty) = empty else {
            return Ok(HashMap::new());
        };
        let mut args = vec!["-c", NO_LARGE_FILE, "diff-tree", "-r", "--numstat", "-z"];
        args.extend(["--no-renames", "--no-relative", "--no-ext-diff"]);
        args.extend(["--no-textconv", empty, head, "--"]);
        args.extend(paths);
        let finished = self.call_with(top, &args, DIFF_TREE, &variables(&LITERAL), None)?;
        let out = succeeded(finished, DIFF_TREE)?.stdout;
        // `<added> TAB <removed> TAB <path>`, and `-` for a binary file.
        let count = |entry: &[u8]| {
            let entry = std::str::from_utf8(entry).ok()?;
            let mut fields = entry.splitn(3, '\t');
            let added = fields.next()?.parse().ok()?;
            Some((fields.nth(1)?.to_owned(), added))
        };
        Ok(out.split(|byte| *byte == 0).filter_map(count).collect())
    }

    /// True when git follows a copy as a rename (`diff.renames=copies`).
    ///
    /// # Errors
    ///
    /// `Failed` when the call cannot run.
    pub fn follows_copies(&self, top: &Path) -> Result<bool, GitError> {
        const COMMAND: &str = "git config";
        let finished = self.call(top, &["config", "--get", "diff.renames"], COMMAND)?;
        let value = String::from_utf8_lossy(&finished.stdout).to_lowercase();
        Ok(value.trim().starts_with("cop"))
    }

    fn diff_trees(
        &self,
        top: &Path,
        pairs: &[(&str, Option<&str>)],
        form: &[&str],
        paths: &[&str],
    ) -> Result<Vec<u8>, GitError> {
        let folder = self.temp_folder(top)?;
        let list = folder.path().join("pairs");
        let lines: Vec<String> = pairs
            .iter()
            .map(|(commit, parent)| match parent {
                Some(parent) => format!("{commit} {parent}"),
                None => (*commit).to_owned(),
            })
            .collect();
        write_list(&list, lines.iter().map(String::as_str), b'\n')?;
        let mut args = vec![
            "-c",
            NO_LARGE_FILE,
            "diff-tree",
            "--stdin",
            "--always",
            "-r",
            "--root",
        ];
        args.extend(["--no-renames", "--no-relative", "--ignore-submodules=none"]);
        args.extend(form);
        args.push("--");
        args.extend(paths);
        let more = variables(&LITERAL);
        let finished = self.call_with(top, &args, DIFF_TREE, &more, Some(&list))?;
        Ok(succeeded(finished, DIFF_TREE)?.stdout)
    }
}

/// The paths in groups, each one short enough for the arguments of a call.
#[must_use]
pub fn in_calls<'a>(paths: &[&'a str]) -> Vec<Vec<&'a str>> {
    let mut calls: Vec<Vec<&str>> = Vec::new();
    let mut size = ARGUMENTS;
    for path in paths {
        size += path.len() + 1;
        if size > ARGUMENTS {
            calls.push(Vec::new());
            size = path.len() + 1;
        }
        if let Some(call) = calls.last_mut() {
            call.push(path);
        }
    }
    calls
}

fn no_answer() -> GitError {
    GitError::Failed {
        command: DIFF_TREE.to_owned(),
        message: "it did not give an answer for each commit".to_owned(),
        details: Vec::new(),
    }
}

/// The pair whose answer starts with this line: the next one.
fn next_pair(
    at: Option<usize>,
    line: &[u8],
    pairs: &[(&str, Option<&str>)],
) -> Result<Option<usize>, GitError> {
    if line.is_empty() {
        return Ok(at);
    }
    let next = at.map_or(0, |at| at + 1);
    match pairs.get(next) {
        Some((commit, _)) if commit.as_bytes() == line => Ok(Some(next)),
        _ => Err(no_answer()),
    }
}

fn all_answered(at: Option<usize>, pairs: &[(&str, Option<&str>)]) -> Result<(), GitError> {
    match at.map_or(0, |at| at + 1) == pairs.len() {
        true => Ok(()),
        false => Err(no_answer()),
    }
}

#[cfg(test)]
mod tests {
    use super::{ARGUMENTS, in_calls};

    #[test]
    fn many_paths_go_in_more_than_one_call() {
        assert!(in_calls(&[]).is_empty());
        let long = "p".repeat(ARGUMENTS / 2);
        let calls = in_calls(&["a", &long, &long, "b"]);
        assert_eq!(calls, [vec!["a", &long], vec![&long, "b"]]);
    }
}
