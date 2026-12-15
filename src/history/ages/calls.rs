//! The git calls of the ages (13b, "When the description last changed",
//! "How many commits changed the part after that"), at most as many at
//! the same time as the computer has cores, and at most 8.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use ikarita_git::{Git, Lines};

use super::prepare::{Count, Job, Range};

/// The most git calls at the same time.
const MOST_AT_ONCE: usize = 8;

/// The result of the calls of one part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Found {
    pub commit: String,
    pub time: i64,
    pub oldest: bool,
    pub after: u64,
}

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
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|text| text.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The calls of one part; `None` when a call fails or gives no commit.
fn run_job(git: &Git, top: &Path, job: &Job, shallow: &HashSet<String>) -> Option<Found> {
    let ranges: Vec<Lines> = job.ranges.iter().map(lines).collect();
    let (commit, time) = git.last_change(top, &ranges).ok()??;
    let after = match &job.count {
        Count::Files(files) => {
            let files: Vec<&str> = files.iter().map(String::as_str).collect();
            git.count_commits(top, &commit, &files).ok()?
        }
        Count::Span(span) => git.span_changes(top, &commit, lines(span)).ok()?,
    };
    Some(Found {
        oldest: shallow.contains(&commit),
        commit,
        time,
        after,
    })
}

/// The calls of each job, in the order of the jobs.
pub(crate) fn run_jobs(
    git: &Git,
    top: &Path,
    jobs: &[&Job],
    shallow: &HashSet<String>,
) -> Vec<Option<Found>> {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    let workers = cores.clamp(1, MOST_AT_ONCE).min(jobs.len());
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Found>>> = Mutex::new(vec![None; jobs.len()]);
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let at = next.fetch_add(1, Ordering::Relaxed);
                    let Some(job) = jobs.get(at) else {
                        break;
                    };
                    let found = run_job(git, top, job, shallow);
                    if let Ok(mut results) = results.lock() {
                        results[at] = found;
                    }
                }
            });
        }
    });
    results.into_inner().unwrap_or_default()
}
