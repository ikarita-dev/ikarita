//! The ages of one map (13b, "Keeping `open` fast"): the ones that the
//! cache has, and the ones that git must still give. `--out`, `share` and
//! `--import` ask for all; the local server asks for the one of the card
//! that opens, and makes the others in the background.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use ikarita_git::Git;
use ikarita_model::StableName;

use super::calls::{Found, run_job, shallow_commits};
use super::prepare::Job;
use super::{AgeState, DescriptionAge, cache};

/// The most git calls at the same time.
const MOST_AT_ONCE: usize = 8;

/// The time that the page has for its first picture.
const FIRST_PICTURE: Duration = Duration::from_secs(1);

/// The results are kept after this many new ones, and at the end.
const KEEP_EACH: usize = 200;

/// What is known of the age of one job.
#[derive(Clone)]
enum Slot {
    Waiting,
    Running,
    /// `None`: a call failed.
    Made(Option<Found>),
}

#[derive(Default)]
struct State {
    slots: Vec<Slot>,
    /// The page of the server asked for its data: a person looks at it.
    looked: bool,
    /// The new results that are not kept yet.
    new: usize,
}

/// The commit of the ages and the oldest commits of the clone.
pub(super) struct Head {
    pub commit: String,
    pub shallow: HashSet<String>,
}

/// The ages of the descriptions of one map.
pub struct Ages<'a> {
    git: Git,
    top: &'a Path,
    common: PathBuf,
    version: &'a str,
    /// None in a repository with no commit: then no job is left.
    head: Option<Head>,
    /// The ages that need no call of the history.
    ready: Vec<DescriptionAge>,
    jobs: Vec<Job>,
    by_part: HashMap<String, usize>,
    state: Mutex<State>,
    changed: Condvar,
    keeping: Mutex<()>,
}

/// As many as the computer has cores, and at most 8.
fn workers() -> usize {
    let cores = thread::available_parallelism().map_or(1, usize::from);
    cores.min(MOST_AT_ONCE)
}

impl<'a> Ages<'a> {
    pub(super) fn new(
        git: Git,
        top: &'a Path,
        common: &Path,
        version: &'a str,
        head: Option<String>,
        ready: Vec<DescriptionAge>,
        jobs: Vec<Job>,
    ) -> Ages<'a> {
        let head = head.map(|commit| Head {
            shallow: shallow_commits(&git, top),
            commit,
        });
        let kept = head.as_ref().map_or_else(cache::Kept::default, |head| {
            cache::load(&git, top, common, version, &head.commit)
        });
        let slots: Vec<Slot> = jobs
            .iter()
            .map(|job| match kept.find(job) {
                Some(found) => Slot::Made(Some(found)),
                None => Slot::Waiting,
            })
            .collect();
        let by_part = jobs.iter().enumerate();
        let ages = Ages {
            git,
            top,
            common: common.to_owned(),
            version,
            head,
            ready,
            by_part: by_part
                .map(|(at, job)| (job.part.as_str().to_owned(), at))
                .collect(),
            jobs,
            state: Mutex::new(State {
                slots,
                ..State::default()
            }),
            changed: Condvar::new(),
            keeping: Mutex::new(()),
        };
        // The ages of an older commit are now the ones of this commit.
        if kept.is_of_older() {
            ages.keep();
        }
        ages
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'g>(&self, state: MutexGuard<'g, State>) -> MutexGuard<'g, State> {
        self.changed
            .wait(state)
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// The ages that are known now, sorted by part.
    #[must_use]
    pub fn known(&self) -> Vec<DescriptionAge> {
        let state = self.lock();
        let made = self.jobs.iter().zip(&state.slots);
        let made = made.filter_map(|(job, slot)| age_of(job, slot));
        let mut all: Vec<DescriptionAge> = self.ready.iter().cloned().chain(made).collect();
        all.sort_by(|a, b| a.part.cmp(&b.part));
        all
    }

    /// The ages that are known now, and each other one as not known: for a file
    /// that is written before git answered.
    #[must_use]
    pub fn until_now(&self) -> Vec<DescriptionAge> {
        let mut all = self.known();
        let known: HashSet<StableName> = all.iter().map(|age| age.part.clone()).collect();
        let others = self.jobs.iter().filter(|job| !known.contains(&job.part));
        let others = others.map(|job| DescriptionAge::without(job.part.clone(), AgeState::Unknown));
        all.extend(others.collect::<Vec<_>>());
        all.sort_by(|a, b| a.part.cmp(&b.part));
        all
    }

    /// All ages, sorted by part: makes the ones that are missing.
    #[must_use]
    pub fn all(&self) -> Vec<DescriptionAge> {
        self.work(workers());
        let mut state = self.lock();
        while state.slots.iter().any(|slot| matches!(slot, Slot::Running)) {
            state = self.wait(state);
        }
        drop(state);
        self.known()
    }

    /// The age of one part, for its card: it does not wait for the others.
    /// None for a part with no age.
    #[must_use]
    pub fn one(&self, part: &str) -> Option<DescriptionAge> {
        if let Some(age) = self.ready.iter().find(|age| age.part.as_str() == part) {
            return Some(age.clone());
        }
        let at = *self.by_part.get(part)?;
        let mut state = self.lock();
        loop {
            match &state.slots[at] {
                Slot::Made(_) => return age_of(&self.jobs[at], &state.slots[at]),
                Slot::Running => state = self.wait(state),
                Slot::Waiting => {
                    state.slots[at] = Slot::Running;
                    drop(state);
                    self.run(at);
                    self.keep();
                    state = self.lock();
                }
            }
        }
    }

    /// The page asked for its data.
    pub fn look(&self) {
        self.lock().looked = true;
        self.changed.notify_all();
    }

    /// Waits for the page and its first picture, then makes the missing
    /// ages with half of the workers. A signal kills the calls and stops the
    /// tool, as for each other call.
    pub fn in_background(&self) {
        let mut state = self.lock();
        while !state.looked {
            state = self.wait(state);
        }
        drop(state);
        thread::sleep(FIRST_PICTURE);
        self.work((workers() / 2).max(1));
    }

    /// Makes each waiting age, then keeps them.
    fn work(&self, most: usize) {
        let waiting = || self.take().into_iter();
        let first: Vec<usize> = (0..most).flat_map(|_| waiting()).collect();
        thread::scope(|scope| {
            for at in first {
                scope.spawn(move || {
                    let mut next = Some(at);
                    while let Some(at) = next {
                        self.run(at);
                        next = self.take();
                    }
                });
            }
        });
        self.keep();
    }

    /// The next waiting job, which runs from now.
    fn take(&self) -> Option<usize> {
        let mut state = self.lock();
        let is_waiting = |slot: &Slot| matches!(slot, Slot::Waiting);
        let at = state.slots.iter().position(is_waiting)?;
        state.slots[at] = Slot::Running;
        Some(at)
    }

    fn run(&self, at: usize) {
        let none = HashSet::new();
        let shallow = self.head.as_ref().map_or(&none, |head| &head.shallow);
        let found = run_job(&self.git, self.top, &self.jobs[at], shallow);
        let mut state = self.lock();
        state.slots[at] = Slot::Made(found);
        state.new += 1;
        let many = state.new >= KEEP_EACH;
        drop(state);
        self.changed.notify_all();
        if many {
            self.keep();
        }
    }

    /// Keeps the results in the cache of `HEAD`.
    fn keep(&self) {
        let _one = self.keeping.lock().unwrap_or_else(PoisonError::into_inner);
        let mut state = self.lock();
        state.new = 0;
        let slots = state.slots.clone();
        drop(state);
        let made: Vec<(&Job, &Found)> = self
            .jobs
            .iter()
            .zip(&slots)
            .filter_map(|(job, slot)| match slot {
                Slot::Made(Some(found)) => Some((job, found)),
                _ => None,
            })
            .collect();
        if let Some(head) = &self.head {
            cache::save(&self.common, self.version, &head.commit, &made);
        }
    }
}

fn age_of(job: &Job, slot: &Slot) -> Option<DescriptionAge> {
    match slot {
        Slot::Made(Some(found)) => Some(DescriptionAge::found(job.part.clone(), found)),
        Slot::Made(None) => Some(DescriptionAge::without(job.part.clone(), AgeState::Unknown)),
        Slot::Waiting | Slot::Running => None,
    }
}
