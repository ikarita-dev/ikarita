//! The ages of one map (13b, "Keeping `open` fast"): the ones that the
//! cache has, and the ones that git must still give. `--out`, `share` and
//! `--import` ask for all; the local server asks for the one of the card
//! that opens, and makes the others in the background.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use ikarita_git::Git;
use ikarita_model::StableName;

use super::calls::{Found, LastChange, run_job, shallow_commits};
use super::pass::{FEW, Known, one_pass};
use super::prepare::Job;
use super::{AgeState, DescriptionAge, cache};
use crate::history::kept::KeptFiles;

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
    /// The commit of the last change and its time: only the count is missing.
    Changed(String, i64),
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
    kept_files: KeptFiles,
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
    /// One pass at a time; git gets fewer jobs than this one by one.
    passing: Mutex<usize>,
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
        kept_files: &KeptFiles,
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
            cache::load(&git, top, kept_files, version, &head.commit)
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
            kept_files: kept_files.clone(),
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
            passing: Mutex::new(FEW),
        };
        // The ages of an older commit are now the ones of this commit.
        if kept.is_of_older() {
            ages.keep();
        }
        ages
    }

    /// The same ages, with one pass over the history also for a few of them.
    #[must_use]
    pub fn always_in_one_pass(self) -> Ages<'a> {
        Ages {
            passing: Mutex::new(1),
            ..self
        }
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

    /// The ages that are known now, and each other one as not read yet: for a file
    /// that is written before git answered.
    #[must_use]
    pub fn until_now(&self) -> Vec<DescriptionAge> {
        let mut all = self.known();
        let known: HashSet<StableName> = all.iter().map(|age| age.part.clone()).collect();
        let others = self.jobs.iter().filter(|job| !known.contains(&job.part));
        let others = others.map(|job| DescriptionAge::without(job.part.clone(), AgeState::NotRead));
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
                Slot::Waiting | Slot::Changed(..) => {
                    let known = self.start(&mut state, at);
                    drop(state);
                    self.run(at, known);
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

    /// Finds what one pass over the history can prove. The jobs wait on, so
    /// that the card of a part can ask for its age at the same time.
    fn pass(&self) {
        let few = self.passing.lock().unwrap_or_else(PoisonError::into_inner);
        let state = self.lock();
        let is_waiting = |at: &usize| matches!(state.slots[*at], Slot::Waiting);
        let waiting: Vec<usize> = (0..self.jobs.len()).filter(is_waiting).collect();
        drop(state);
        let Some(head) = self.head.as_ref().filter(|_| waiting.len() >= *few) else {
            return;
        };
        let jobs: Vec<&Job> = waiting.iter().map(|at| &self.jobs[*at]).collect();
        one_pass(&self.git, self.top, head, &jobs, *few, |job, known| {
            let mut state = self.lock();
            let slot = &mut state.slots[waiting[job]];
            if matches!(slot, Slot::Waiting) {
                *slot = match known {
                    Known::All(found) => Slot::Made(Some(found)),
                    Known::Change(commit, time) => Slot::Changed(commit, time),
                };
                state.new += 1;
            }
            drop(state);
            self.changed.notify_all();
        });
    }

    /// Makes each waiting age, then keeps them.
    fn work(&self, most: usize) {
        self.pass();
        let waiting = || self.take().into_iter();
        let first: Vec<_> = (0..most).flat_map(|_| waiting()).collect();
        thread::scope(|scope| {
            for at in first {
                scope.spawn(move || {
                    let mut next = Some(at);
                    while let Some((at, known)) = next {
                        self.run(at, known);
                        next = self.take();
                    }
                });
            }
        });
        self.keep();
    }

    /// The next waiting job, which runs from now.
    fn take(&self) -> Option<(usize, Option<LastChange>)> {
        let mut state = self.lock();
        let is_waiting = |slot: &Slot| matches!(slot, Slot::Waiting | Slot::Changed(..));
        let at = state.slots.iter().position(is_waiting)?;
        let known = self.start(&mut state, at);
        Some((at, known))
    }

    /// The job runs from now; gives its last change when a pass found it.
    fn start(&self, state: &mut State, at: usize) -> Option<LastChange> {
        match std::mem::replace(&mut state.slots[at], Slot::Running) {
            Slot::Changed(commit, time) => Some((commit, time)),
            _ => None,
        }
    }

    fn run(&self, at: usize, known: Option<LastChange>) {
        // Without `HEAD` there is no job.
        let found = self.head.as_ref();
        let found =
            found.and_then(|head| run_job(&self.git, self.top, &self.jobs[at], head, known));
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
            cache::save(&self.kept_files, self.version, &head.commit, &made);
        }
    }
}

fn age_of(job: &Job, slot: &Slot) -> Option<DescriptionAge> {
    match slot {
        Slot::Made(Some(found)) => Some(DescriptionAge::found(job.part.clone(), found)),
        Slot::Made(None) => Some(DescriptionAge::without(job.part.clone(), AgeState::Unknown)),
        Slot::Waiting | Slot::Changed(..) | Slot::Running => None,
    }
}
