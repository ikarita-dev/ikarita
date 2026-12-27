//! The map that the next `open` compares with (13a, D1107): the look of this
//! page is at `HEAD`, so after a commit the next page compares with this
//! commit. While the person reads the page, the local server makes this map
//! in a run of the tool of its own, and keeps it.
//!
//! The run is for later, so it is in the way of nothing: it has a low priority
//! and half of the parse children, it stops when the server ends or when a
//! request needs the readers, and it prints nothing.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use ikarita_exec::{Background, be_in_background};

use super::served::Page;
use crate::history::History;
use crate::repository::Repository;

/// The first word of the run; the second one is the commit. It is no command:
/// the help does not show it.
const RUN: &str = "__keep-map";

/// How often the server looks if the run ended.
const LOOK: Duration = Duration::from_millis(100);

#[derive(Default)]
struct State {
    /// The requests that use the readers now.
    requests: usize,
    run: Option<Background>,
    /// A request stopped the run: start it again after the request.
    stopped: bool,
}

/// The run of one server.
#[derive(Default)]
pub struct NextMap {
    state: Mutex<State>,
    changed: Condvar,
}

impl NextMap {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Does the work of a request that uses the readers. The run stops now.
    pub fn after<T>(&self, work: impl FnOnce() -> T) -> T {
        {
            let mut state = self.state();
            state.requests += 1;
            if let Some(run) = &mut state.run {
                run.stop();
                state.stopped = true;
            }
        }
        // Also counts a work that panics.
        let _request = Request(self);
        work()
    }

    /// Starts the run when no request uses the readers, and waits for its end.
    /// `start` gives none when there is nothing to do.
    fn make(&self, start: impl Fn() -> Option<Background>) {
        loop {
            let waited = self
                .changed
                .wait_while(self.state(), |state| state.requests > 0);
            let mut state = waited.unwrap_or_else(PoisonError::into_inner);
            state.stopped = false;
            state.run = start();
            loop {
                let Some(run) = &mut state.run else {
                    return;
                };
                if run.is_ended() {
                    break;
                }
                let waited = self.changed.wait_timeout(state, LOOK);
                state = waited.unwrap_or_else(PoisonError::into_inner).0;
            }
            state.run = None;
            if !state.stopped {
                return;
            }
        }
    }

    /// Makes and keeps the map of `HEAD`, when it is not kept.
    pub fn keep(&self, page: &Page, env: &[(OsString, OsString)]) {
        let Some(commit) = &page.now.commit else {
            return;
        };
        self.make(|| {
            if !page.now.history.needs_map(&commit.id) {
                return None;
            }
            let program = crate::parse_child::program()?.program;
            let args = [RUN.into(), (&commit.id).into()];
            Background::start(&program, &args, &page.repository.root, env).ok()
        });
    }
}

struct Request<'n>(&'n NextMap);

impl Drop for Request<'_> {
    fn drop(&mut self) {
        self.0.state().requests -= 1;
        self.0.changed.notify_all();
    }
}

/// The run itself, when the arguments are the ones of it: gives the exit code.
/// An error is not said: the next `open` makes the map and says it.
#[must_use]
pub fn keep_when_asked(args: &[OsString], version: &str) -> Option<i32> {
    let [first, commit] = args else {
        return None;
    };
    if first != RUN {
        return None;
    }
    be_in_background(|| crate::write::stop(1));
    let env: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let folder: PathBuf = std::env::current_dir().ok()?;
    let keep = || {
        let repository = Repository::open(&folder, &env).ok()?;
        let history = History::new(&repository, &env, version).ok()?;
        history.old_map(commit.to_str()?).ok()
    };
    Some(i32::from(keep().is_none()))
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Instant;

    use super::*;

    /// A run that goes on until its input ends.
    fn cat() -> Option<Background> {
        Background::start(Path::new("/bin/cat"), &[], Path::new("/"), &[]).ok()
    }

    fn wait(what: &str, is_so: impl Fn() -> bool) {
        let begin = Instant::now();
        while !is_so() {
            assert!(begin.elapsed() < Duration::from_secs(20), "{what}");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn a_request_stops_the_run_and_it_starts_again_after_it() {
        let next = NextMap::default();
        let starts = AtomicUsize::new(0);
        let start = || {
            // The third time, the map is kept.
            let number = starts.fetch_add(1, Ordering::SeqCst);
            if number < 2 { cat() } else { None }
        };
        std::thread::scope(|scope| {
            let made = scope.spawn(|| next.make(start));
            let runs = || next.state().run.is_some();
            wait("the first run", runs);
            next.after(|| {
                wait("no run in the request", || !runs());
                std::thread::sleep(LOOK * 2);
                assert!(!runs() && starts.load(Ordering::SeqCst) == 1);
            });
            wait("the second run", runs);
            next.after(|| wait("no run in the request", || !runs()));
            made.join().expect("the end");
        });
        assert_eq!(starts.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn nothing_starts_with_a_kept_map_or_in_a_request() {
        let next = NextMap::default();
        next.make(|| None);
        std::thread::scope(|scope| {
            let made = next.after(|| {
                let made = scope.spawn(|| next.make(|| None));
                std::thread::sleep(LOOK);
                assert!(!made.is_finished());
                made
            });
            made.join().expect("the end");
        });
    }
}
