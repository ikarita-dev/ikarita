//! The change view as a library (13a, 13b): what `open` and `share` read
//! from the git history. `History` holds git, the root of the worktree
//! and the common git folder, and gives:
//!
//! - `uncommitted`: the changes that are not committed (13a, "Now");
//! - `compared_point`: `--since`, else the default rule (13a);
//! - `record_look`: the one function that records a look (13a);
//! - `old_map`: the map of the compared commit, from its exported tree or
//!   from the cache (13a);
//! - `addresses`: the ways of the addresses at a commit (36b);
//! - `ages`: the age of each description (13b);
//! - `code_links`: the links to the code (12e);
//! - `remove_old_folders`: the cleanup of the temporary folders (13a).
//!
//! `open` reads the history only through this module; `map`, `check` and
//! the hook never read it (D69).

mod addresses;
pub(crate) mod ages;
pub mod kept;
pub(crate) mod links;
pub mod looks;
mod map_cache;
mod old_map;
mod point;
pub mod time;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::path::Path;
use std::thread;
use std::time::Duration;

use ikarita_core::{Addresses, CoreMap, map_folder};
use ikarita_git::{Git, Reason, StatusEntry};
use ikarita_model::Map;

use crate::errors::ErrorMessage;
use crate::messages::of_git;
use crate::replies::Replies;
use crate::repository::Repository;

pub use addresses::of_map as addresses_of_map;
pub use ages::{AgeState, Ages, DescriptionAge};
pub use kept::KeptFiles;
pub use looks::Look;
pub use old_map::OldMap;
pub use point::{Case, Compared, ComparedPoint, is_commit, point_words};

/// The time limit of each git call of the ages (13b).
pub const AGE_LIMIT: Duration = Duration::from_secs(10);

/// The git history of one worktree, for one run of `open` or `share`.
pub struct History<'a> {
    git: &'a Git,
    top: &'a Path,
    /// What the tool keeps in the common git folder of the clone, which all
    /// its worktrees share.
    kept: KeptFiles,
    /// The version of the tool: the name of the cache folder.
    version: &'a str,
    /// The `PATH` of the readers in an exported tree.
    path: Option<OsString>,
    /// Git with the time limit of the calls of the ages.
    age_git: Git,
}

impl<'a> History<'a> {
    /// The history of the repository, with the environment of the command
    /// and the version of the tool.
    ///
    /// # Errors
    ///
    /// `git-failed` when the common git folder cannot be found.
    pub fn new(
        repository: &'a Repository,
        env: &[(OsString, OsString)],
        version: &'a str,
    ) -> Result<History<'a>, ErrorMessage> {
        let git = repository.git();
        let top = repository.root.as_path();
        let kept = KeptFiles::of(git, top).map_err(|error| of_git(&error))?;
        let path = env
            .iter()
            .rev()
            .find(|(key, _)| key == "PATH")
            .map(|(_, value)| ikarita_exec::search_path(value, top));
        Ok(History {
            git,
            top,
            kept,
            version,
            path,
            age_git: git.clone().with_limit(AGE_LIMIT),
        })
    }

    /// The same history with another time limit for the calls of the ages
    /// (for the tests).
    #[must_use]
    pub fn with_age_limit(mut self, limit: Duration) -> History<'a> {
        self.age_git = self.git.clone().with_limit(limit);
        self
    }

    /// The kept replies of the parse of its files.
    #[must_use]
    pub fn replies(&self) -> Replies {
        Replies::new(self.git, self.top)
    }

    /// The common git folder of the clone.
    #[must_use]
    pub fn common(&self) -> &Path {
        self.kept.common()
    }

    /// The full commit of `HEAD`, or none in a repository with no commit.
    ///
    /// # Errors
    ///
    /// `git-failed`.
    pub fn head(&self) -> Result<Option<String>, ErrorMessage> {
        self.git
            .revision(self.top, "HEAD^{commit}")
            .map_err(|error| of_git(&error))
    }

    /// The author time of a commit, in seconds since 1970; none when git
    /// does not give it.
    #[must_use]
    pub fn author_time(&self, commit: &str) -> Option<i64> {
        self.git.author_time(self.top, commit).ok()
    }

    /// The changes that are not committed (13a, "Now"), outside the map
    /// folder: the page says "includes changes that are not committed"
    /// when the list is not empty, and the ages read it.
    ///
    /// # Errors
    ///
    /// `git-failed`.
    pub fn uncommitted(&self) -> Result<Vec<StatusEntry>, ErrorMessage> {
        self.git
            .status_entries(self.top, &map_folder())
            .map_err(|error| of_git(&error))
    }

    /// The commits after the compared commit up to `head`, newest first, with no merge.
    /// A failure gives none.
    #[must_use]
    pub fn reasons(&self, commit: &str, head: &str) -> Vec<Reason> {
        self.git.reasons(self.top, commit, head).unwrap_or_default()
    }

    /// The files that changed since the compared commit, with the letter of
    /// git (12d, "The signs of the rows"). A failure gives none: the list
    /// then has no sign.
    #[must_use]
    pub fn changed_files(&self, commit: &str) -> Vec<(char, String)> {
        self.git.changed_files(self.top, commit).unwrap_or_default()
    }

    /// The compared point: `--since <revision>`, else the default rule
    /// (13a).
    ///
    /// # Errors
    ///
    /// `since-not-commit`; `git-failed` when a git call of the rule fails.
    pub fn compared_point(&self, since: Option<&str>) -> Result<ComparedPoint, ErrorMessage> {
        point::compared_point(self.git, self.top, &self.kept, since)
    }

    /// Records a look at `HEAD`, now (13a). `open` calls it after it wrote
    /// the page; `Ok(None)` in a repository with no commit.
    ///
    /// # Errors
    ///
    /// The reason for the warning `look-not-recorded`.
    pub fn record_look(&self) -> Result<Option<Look>, String> {
        self.record_look_at(time::now())
    }

    /// Records a look at `HEAD` with the time, in seconds since 1970.
    ///
    /// # Errors
    ///
    /// The reason for the warning `look-not-recorded`.
    pub fn record_look_at(&self, time: i64) -> Result<Option<Look>, String> {
        let head = self.head().map_err(|error| error.reason)?;
        let Some(commit) = head else {
            return Ok(None);
        };
        looks::record(&self.kept, &commit, time)?;
        Ok(Some(Look { commit, time }))
    }

    /// The looks of the clone, the oldest first.
    #[must_use]
    pub fn looks(&self) -> Vec<Look> {
        looks::read_looks(&self.kept)
    }

    /// The map of a commit (13a, "The map of the compared point").
    ///
    /// # Errors
    ///
    /// The error of the export, of a reader or of the core: the case "the
    /// map of the compared point failed"; `open` goes on.
    pub fn old_map(&self, commit: &str) -> Result<OldMap, ErrorMessage> {
        old_map::old_map(
            self.git,
            self.top,
            &self.kept,
            self.version,
            self.path.clone(),
            commit,
        )
    }

    /// True when a run can keep the map of the commit and has not done it.
    #[must_use]
    pub fn needs_map(&self, commit: &str) -> bool {
        self.kept.keeps() && !map_cache::is_kept(&self.kept, self.version, commit)
    }

    /// The first parent of a commit; none for a commit with no parent.
    ///
    /// # Errors
    ///
    /// `git-failed`.
    pub fn parent(&self, commit: &str) -> Result<Option<String>, ErrorMessage> {
        self.git
            .revision(self.top, &format!("{commit}^"))
            .map_err(|error| of_git(&error))
    }

    /// The ways of the addresses at a commit (36b).
    ///
    /// # Errors
    ///
    /// The error of the export, of a reader or of the core.
    pub fn addresses(&self, commit: &str) -> Result<Addresses, ErrorMessage> {
        let found = self.map_and_addresses(commit, &BTreeSet::new());
        found.map(|(_, ways)| ways)
    }

    /// The map of a commit with the routes that reach each file, which the
    /// cache does not keep, and the ways of its addresses (37a). Each function
    /// of the files `whole` counts.
    ///
    /// # Errors
    ///
    /// As `addresses`.
    pub fn map_and_addresses(
        &self,
        commit: &str,
        whole: &BTreeSet<String>,
    ) -> Result<(CoreMap, Addresses), ErrorMessage> {
        addresses::of_commit(self.git, self.top, self.path.clone(), commit, whole)
    }

    /// The ages of the descriptions of the map of now (13b): the ones that
    /// need no call of the history, and the others when something asks.
    /// `status` is the list of `uncommitted`.
    #[must_use]
    pub fn ages(&self, now: &Map, status: &[StatusEntry]) -> Ages<'a> {
        let git = self.age_git.clone();
        ages::ages(git, self.top, &self.kept, self.version, now, status)
    }

    /// The map of the compared commit and the ages, made at the same time
    /// (13b, "Keeping open fast", step 1). With no compared commit, no map.
    /// With `later`, the ages that need the history wait (the local server).
    pub fn old_map_and_ages(
        &self,
        commit: Option<&str>,
        now: &Map,
        status: &[StatusEntry],
        later: bool,
    ) -> (Option<Result<OldMap, ErrorMessage>>, Ages<'a>) {
        thread::scope(|scope| {
            let old = commit.map(|commit| scope.spawn(move || self.old_map(commit)));
            let ages = self.ages(now, status);
            if !later {
                let _ = ages.all();
            }
            let old = old.map(|handle| {
                handle.join().unwrap_or_else(|_| {
                    Err(crate::messages::internal("the map of a commit failed"))
                })
            });
            (old, ages)
        })
    }

    /// Deletes the temporary folders that a stopped process left (13a,
    /// "The cleanup"). `open` and `share` call it when they start.
    pub fn remove_old_folders(&self) {
        old_map::remove_old_folders(self.git, self.top);
    }
}
