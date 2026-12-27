//! The parse children of one reader (03e, "More than one child"; D1101): one
//! child for a small repository, and more of them, up to the cores of the
//! computer, when there is work for them.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use ikarita_model::{Give, ParseChannel, ParseStop, ParseUnit, ReaderId};

use super::{ChildProgram, ParseChild, Work};

/// The most children that work for one reader; all the readers together add
/// one less than this to their first ones (D1101).
const MOST: usize = 8;

/// The bytes of files that are worth the start of one more child.
const BYTES_FOR_A_CHILD: u64 = 256_000;

/// A file from this size goes to the first child only: its parse can take
/// much memory, and so only one of them is in memory at a time.
const LARGE: u64 = 128_000;

/// The added children that run now.
static ADDED: Mutex<usize> = Mutex::new(0);

/// The channel of one reader to its parse children.
pub struct ParseChildren {
    first: ParseChild,
}

impl ParseChildren {
    /// The channel of the reader to children in the folder (the root of
    /// the tree). No child starts before the first request.
    #[must_use]
    pub fn new(program: ChildProgram, reader: ReaderId, folder: PathBuf) -> Self {
        ParseChildren {
            first: ParseChild::new(program, reader, folder, false),
        }
    }

    /// Serves the work with the first child, or says for each request why it
    /// cannot run.
    fn serve<'u>(&mut self, next: &mut dyn Iterator<Item = Work<'u>>, give: &Give) {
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
            *lock(&answer) = reply
        });
        answer.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    fn ask_all(&mut self, units: &[ParseUnit], give: &Give) {
        let all = units.iter().enumerate().map(Work::of);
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
        let added = worth.min((cores.min(MOST) - 1).saturating_sub(*now));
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
