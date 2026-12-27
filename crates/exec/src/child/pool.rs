//! The parse children of one reader (03e, "More than one child"; D1101): one
//! child for a small repository, and more of them, up to the cores of the
//! computer, when there is work for them.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ikarita_model::{Give, ParseChannel, ParseStop, ParseUnit, ReaderId};

use super::kept::{Shelf, Shelves};
use super::{Answer, ChildProgram, ParseChild, Take, Work};

/// The most children that work for one reader; all the readers together add
/// one less than this to their first ones (D1101).
const MOST: usize = 8;

/// The bytes of files that are worth the start of one more child.
const BYTES_FOR_A_CHILD: u64 = 256_000;

/// A file from this size goes to the first child only: its parse can take
/// much memory, and so only one of them is in memory at a time.
const LARGE: u64 = 128_000;

/// From so many bytes of files, a run keeps the replies: the parse of less is
/// faster than the look for them.
const BYTES_TO_KEEP: u64 = 256_000;

/// The added children that run now.
static ADDED: Mutex<usize> = Mutex::new(0);

/// True in a run that nobody waits for: it takes half of the children (D1107).
static HALF: AtomicBool = AtomicBool::new(false);

/// From now on, this process uses at most half of the parse children.
pub(crate) fn use_half() {
    HALF.store(true, Ordering::Relaxed);
}

/// The most children of all readers together, over their first ones, and one.
fn most(cores: usize) -> usize {
    let most = cores.min(MOST);
    if HALF.load(Ordering::Relaxed) {
        (most / 2).max(1)
    } else {
        most
    }
}

/// The channel of one reader to its parse children.
pub struct ParseChildren {
    first: ParseChild,
    /// Where the replies of an earlier run are, until the first use.
    shelves: Option<Arc<dyn Shelves>>,
    shelf: Option<Box<dyn Shelf>>,
    /// The bytes of the files of all units.
    asked: u64,
}

impl ParseChildren {
    /// The channel of the reader to children in the folder (the root of
    /// the tree). No child starts before the first request.
    #[must_use]
    pub fn new(program: ChildProgram, reader: ReaderId, folder: PathBuf) -> Self {
        ParseChildren {
            first: ParseChild::new(program, reader, folder, false),
            shelves: None,
            shelf: None,
            asked: 0,
        }
    }

    /// The children of a reader whose replies the tool keeps.
    #[must_use]
    pub fn with_shelves(mut self, shelves: Option<Arc<dyn Shelves>>) -> Self {
        self.shelves = shelves;
        self
    }

    /// Serves the work with the first child, or says for each request why it
    /// cannot run.
    fn serve<'u>(&mut self, next: &mut dyn Iterator<Item = Work<'u>>, give: &Take) {
        if let Err((stop, left)) = self.first.serve(next, give) {
            for work in left.into_iter().chain(next) {
                give(work.at, Err(stop.clone()));
            }
        }
    }
}

impl ParseChannel for ParseChildren {
    fn ask(&mut self, request: &[u8], limit: Duration) -> Result<Vec<u8>, ParseStop> {
        let answer = Mutex::new(Err(ParseStop::Stopped));
        let work = Work {
            at: 0,
            request,
            limit,
            bytes: 0,
        };
        self.serve(&mut std::iter::once(work), &|_, reply| {
            *lock(&answer) = reply.map(|answer: Answer| answer.reply)
        });
        answer.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    fn ask_all(&mut self, units: &[ParseUnit], give: &Give) {
        let bytes = units.iter().map(|unit| unit.bytes);
        self.asked = bytes.fold(self.asked, u64::saturating_add);
        if self.asked >= BYTES_TO_KEEP
            && let Some(shelves) = self.shelves.take()
        {
            self.shelf = shelves.of(self.first.reader);
        }
        let shelf = self.shelf.take();
        let missing = match &shelf {
            Some(shelf) => shelf.find(&self.first.folder, units, give),
            None => (0..units.len()).collect(),
        };
        let units_of = missing.into_iter().map(|at| (at, &units[at]));
        self.parse(units_of, &|at, answer| {
            let kept = shelf.as_ref().zip(units.get(at));
            if let (Ok(answer), Some((shelf, unit))) = (&answer, kept)
                && let Some(source) = &answer.source
            {
                shelf.keep(unit, source, &answer.reply);
            }
            give(at, answer.map(|answer| answer.reply));
        });
        self.shelf = shelf;
    }
}

impl ParseChildren {
    /// Parses the units with the children.
    fn parse<'u>(&mut self, units: impl Iterator<Item = (usize, &'u ParseUnit)>, give: &Take) {
        let all = units.map(Work::of);
        let (large, small): (Vec<_>, Vec<_>) = all.partition(|work| work.bytes >= LARGE);
        let added = Added::for_work(small.iter().map(|work| work.bytes).sum());
        let small = Mutex::new(small.into_iter());
        // The work of an added child that could not run.
        let left = Mutex::new(Vec::new());
        thread::scope(|scope| {
            for _ in 0..added.0 {
                let first = &self.first;
                let (program, folder) = (first.program.clone(), first.folder.clone());
                let mut child = ParseChild::new(program, first.reader, folder, true);
                let (small, left) = (&small, &left);
                // With no thread, the other children do the work.
                let _ = thread::Builder::new().spawn_scoped(scope, move || {
                    let mut next = std::iter::from_fn(|| lock(small).next());
                    if let Err((_, work)) = child.serve(&mut next, give) {
                        lock(left).extend(work);
                    }
                });
            }
            let next = std::iter::from_fn(|| lock(&small).next());
            self.serve(&mut large.into_iter().chain(next), give);
        });
        let left = left.into_inner().unwrap_or_else(PoisonError::into_inner);
        self.serve(&mut left.into_iter(), give);
    }
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many children one call adds, counted until it ends.
struct Added(usize);

impl Added {
    fn for_work(bytes: u64) -> Self {
        let worth = usize::try_from(bytes / BYTES_FOR_A_CHILD).unwrap_or(usize::MAX);
        let cores = thread::available_parallelism().map_or(1, usize::from);
        let mut now = lock(&ADDED);
        let added = worth.min((most(cores) - 1).saturating_sub(*now));
        *now += added;
        Added(added)
    }
}

impl Drop for Added {
    fn drop(&mut self) {
        *lock(&ADDED) -= self.0;
    }
}

#[cfg(test)]
mod tests;
