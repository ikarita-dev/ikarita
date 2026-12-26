//! The commits of a list that are ancestors of a commit (13a, "The
//! default rule"), with at most three git calls whatever the length of
//! the list (audit of M3, finding 5):
//!
//! 1. `git rev-list --no-walk --ignore-missing <commit>…`: the commits of
//!    the list that are in the repository. A commit that is gone, or a
//!    name that is not a commit, is not printed as itself.
//! 2. `git merge-base --octopus --all <of> <commit>…`: the bases, each a
//!    common ancestor of `<of>` and of each commit (exit 1: none).
//! 3. `git rev-list <of> --not <base>…`: the ancestors of `<of>` that are
//!    not ancestors of a base.
//!
//! A commit of the list is an ancestor of `<of>` exactly when step 3
//! prints it or it is a base: an ancestor of a base is also a descendant
//! of that base (a base is a common ancestor), so it is the base itself.
//! A walk that git ends late (dates out of order) prints only more
//! ancestors of `<of>`, never a commit that is not one.

use std::collections::HashSet;
use std::path::Path;

use crate::{Git, GitError, failed, succeeded};

/// The lines of an output, as text.
fn lines(stdout: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(stdout)
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

impl Git {
    /// The newest commit that both commits have (`git merge-base`), or
    /// `None` when they have none, or when a shallow clone does not have it.
    ///
    /// # Errors
    ///
    /// `Failed` when the call fails for another reason.
    pub fn merge_base(
        &self,
        top: &Path,
        one: &str,
        other: &str,
    ) -> Result<Option<String>, GitError> {
        const COMMAND: &str = "git merge-base";
        let finished = self.call(top, &["merge-base", one, other], COMMAND)?;
        match finished.code {
            Some(0) => Ok(lines(&finished.stdout).into_iter().next()),
            Some(1) => Ok(None),
            _ => Err(failed(COMMAND, &finished.stderr)),
        }
    }

    /// The commits of `commits` that are in the repository and are
    /// ancestors of `of` (`of` itself included).
    ///
    /// # Errors
    ///
    /// `Failed` when a call fails (exit 1 of `merge-base`, "no common
    /// ancestor", is not a failure).
    pub fn ancestors_among(
        &self,
        top: &Path,
        commits: &[&str],
        of: &str,
    ) -> Result<HashSet<String>, GitError> {
        const LIST: &str = "git rev-list";
        const BASE: &str = "git merge-base";
        if commits.is_empty() {
            return Ok(HashSet::new());
        }
        let mut args = vec!["rev-list", "--no-walk", "--ignore-missing"];
        args.extend_from_slice(commits);
        let found = lines(&succeeded(self.call(top, &args, LIST)?, LIST)?.stdout);
        let existing: Vec<&str> = commits
            .iter()
            .copied()
            .filter(|commit| found.iter().any(|line| line == commit))
            .collect();
        if existing.is_empty() {
            return Ok(HashSet::new());
        }
        let mut args = vec!["merge-base", "--octopus", "--all", of];
        args.extend_from_slice(&existing);
        let finished = self.call(top, &args, BASE)?;
        let bases = match finished.code {
            Some(0) => lines(&finished.stdout),
            Some(1) => Vec::new(),
            _ => return Err(failed(BASE, &finished.stderr)),
        };
        let mut args = vec!["rev-list", of, "--not"];
        args.extend(bases.iter().map(String::as_str));
        let reachable: HashSet<String> =
            lines(&succeeded(self.call(top, &args, LIST)?, LIST)?.stdout)
                .into_iter()
                .collect();
        Ok(existing
            .into_iter()
            .filter(|commit| reachable.contains(*commit) || bases.iter().any(|base| base == commit))
            .map(str::to_owned)
            .collect())
    }
}
