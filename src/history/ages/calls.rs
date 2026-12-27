//! The git calls of the ages (13b, "When the description last changed",
//! "How many commits changed the part after that").

use std::collections::HashSet;
use std::path::Path;

use ikarita_git::{Git, Lines};

use super::prepare::{Count, Job, Range};
use super::store::Head;
use crate::guarded::read_kept;

/// The result of the calls of one part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub commit: String,
    pub time: i64,
    pub oldest: bool,
    pub after: u64,
}

/// The commit of the last change of a description, and its author time.
pub(crate) type LastChange = (String, i64);

fn lines(range: &Range) -> Lines<'_> {
    Lines {
        path: &range.path,
        first: range.first,
        last: range.last,
    }
}

/// The oldest commits of a shallow clone: the lines of the file
/// `git rev-parse --git-path shallow`; none when it does not exist.
pub(crate) fn shallow_commits(git: &Git, top: &Path) -> HashSet<String> {
    git.git_path(top, "shallow")
        .ok()
        .and_then(|path| read_kept(&path).ok())
        .map(|bytes| {
            let text = String::from_utf8_lossy(&bytes);
            text.lines().map(str::to_owned).collect()
        })
        .unwrap_or_default()
}

/// The calls of one part, with no call for a last change that is `known`;
/// `None` when a call fails or gives no commit.
pub(crate) fn run_job(
    git: &Git,
    top: &Path,
    job: &Job,
    head: &Head,
    known: Option<LastChange>,
) -> Option<Found> {
    let ranges: Vec<Lines> = job.ranges.iter().map(lines).collect();
    let (commit, time) = match known {
        Some(known) => known,
        None => git.last_change(top, &ranges).ok()??,
    };
    let after = match &job.count {
        Count::Files(files) => {
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            git.count_commits(top, &commit, &files).ok()?
        }
        // Git refuses to follow lines in an empty list of commits.
        Count::Span(_) if commit == head.commit => 0,
        Count::Span(span) => git.span_changes(top, &commit, lines(span)).ok()?,
    };
    Some(Found {
        oldest: head.shallow.contains(&commit),
        commit,
        time,
        after,
    })
}
