//! The ages from one pass over the history (13b, "One pass for many ages"):
//! the same results as the two git calls of each part, only where the pass
//! proves them. Each other part goes to git as before.

mod changes;
mod walk;

use std::collections::HashSet;
use std::path::Path;

use ikarita_git::{Git, PassedCommit, in_calls};

use super::calls::{Found, LastChange};
use super::prepare::{Job, Range};
use super::store::Head;
use changes::Changes;
use walk::{Step, Walk};

/// With fewer parts, git gets the calls of each part.
pub(super) const FEW: usize = 50;

/// The commits of one block. The pass reads the next block only when enough
/// parts still wait.
const BLOCK: usize = 1000;

/// The most commits that the pass knows: git looks in the older ones.
const MOST: usize = 50_000;

/// What the pass proved of one job.
pub(super) enum Known {
    All(Found),
    /// Only the last change: git gives the count.
    Change(String, i64),
}

/// Gives `known` what the pass proves of the jobs, each one by its place. It
/// stops when fewer than `few` jobs wait, or when a call of git fails: the
/// others are then for git.
pub(super) fn one_pass(
    git: &Git,
    top: &Path,
    head: &Head,
    jobs: &[&Job],
    few: usize,
    mut known: impl FnMut(usize, Known),
) {
    let Ok(commits) = git.passed_commits(top, &head.commit, MOST) else {
        return;
    };
    let Ok(lines) = Lines::read(git, top, &head.commit, jobs) else {
        return;
    };
    let Ok(copies) = git.follows_copies(top) else {
        return;
    };
    let mut changes = Changes::new(&commits, jobs, copies);
    let mut waiting: Vec<(usize, Walk)> = jobs
        .iter()
        .enumerate()
        .filter(|(_, job)| lines.has(job))
        .map(|(at, job)| (at, Walk::of(&job.ranges)))
        .collect();
    for end in (BLOCK..).step_by(BLOCK) {
        let end = end.min(commits.len());
        let open: HashSet<&str> = waiting.iter().flat_map(|(_, walk)| walk.paths()).collect();
        if waiting.len() < few || changes.read(git, top, end, &open).is_err() {
            return;
        }
        waiting.retain_mut(|(at, walk)| {
            match walk.find_last_change(&changes) {
                Step::Later => return true,
                Step::AskGit => {}
                Step::Change(commit) => {
                    known(*at, of_change(&changes, jobs[*at], commit, head));
                }
            }
            false
        });
        if end == commits.len() {
            return;
        }
    }
}

/// The age, or only its last change when the pass cannot prove the count.
fn of_change(changes: &Changes, job: &Job, commit: usize, head: &Head) -> Known {
    let PassedCommit { id, time, .. } = changes.commit(commit);
    let (commit_id, time): LastChange = (id.clone(), *time);
    match walk::count(changes, &job.count, commit) {
        Some(after) => Known::All(Found {
            oldest: head.shallow.contains(&commit_id),
            commit: commit_id,
            time,
            after,
        }),
        None => Known::Change(commit_id, time),
    }
}

/// The number of lines at `HEAD` of the files with a range. With a filter of
/// git, the file of the working folder can have more lines: git then refuses
/// or cuts a range, so the pass takes no such job.
struct Lines(std::collections::HashMap<String, u32>);

impl Lines {
    fn read(
        git: &Git,
        top: &Path,
        head: &str,
        jobs: &[&Job],
    ) -> Result<Lines, ikarita_git::GitError> {
        let ranges = jobs.iter().flat_map(|job| ranges_of(job));
        let paths: std::collections::BTreeSet<&str> =
            ranges.map(|range| range.path.as_str()).collect();
        let paths: Vec<&str> = paths.into_iter().collect();
        let mut lines = std::collections::HashMap::new();
        for paths in in_calls(&paths) {
            lines.extend(git.line_counts(top, head, &paths)?);
        }
        Ok(Lines(lines))
    }

    fn has(&self, job: &Job) -> bool {
        ranges_of(job).all(|range| {
            let lines = self.0.get(&range.path);
            lines.is_some_and(|lines| range.last <= *lines)
        })
    }
}

/// The ranges of the description and the span.
fn ranges_of(job: &Job) -> impl Iterator<Item = &Range> {
    let span = match &job.count {
        super::prepare::Count::Span(span) => Some(span),
        super::prepare::Count::Files(_) => None,
    };
    job.ranges.iter().chain(span)
}
