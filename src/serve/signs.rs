//! The signs of life of the pages of the local server (23c): each open page
//! asks for something at least one time in a minute. A server with no
//! terminal stops some time after the last sign.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The time with no sign after which a server with no terminal stops.
pub const QUIET: Duration = Duration::from_secs(30 * 60);

/// The longest step of the clock.
const STEP: Duration = Duration::from_secs(5);

/// The clock of the quiet time. It counts steps and not the time of day: the
/// computer can sleep in a step, and a sleep is no quiet time.
#[derive(Debug, Default)]
pub struct Clock(Duration);

impl Clock {
    /// Counts one step of about `step`, which took `took`. Gives the quiet
    /// time until now; a sign in the step starts it again.
    pub fn count(&mut self, step: Duration, took: Duration, sign: bool) -> Duration {
        self.0 = if sign {
            Duration::ZERO
        } else {
            self.0 + took.min(step * 2)
        };
        self.0
    }
}

#[derive(Debug, Default)]
struct State {
    /// A page showed that it is there since the last look.
    sign: bool,
    /// The browser asked for the page.
    opened: bool,
    /// The requests that wait for their answer.
    asked: usize,
    /// A new server of the same repository asked this one to stop.
    ends: bool,
}

/// What the requests say to the thread that waits.
#[derive(Debug, Default)]
pub struct Signs {
    state: Mutex<State>,
    changed: Condvar,
}

impl Signs {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A page of this server asked for something.
    pub fn sign(&self) {
        self.state().sign = true;
    }

    /// The browser asked for the page.
    pub fn open(&self) {
        let mut state = self.state();
        state.opened = true;
        state.sign = true;
        self.changed.notify_all();
    }

    /// The server must stop.
    pub fn end(&self) {
        self.state().ends = true;
        self.changed.notify_all();
    }

    /// True when the server must stop or stopped.
    #[must_use]
    pub fn is_ended(&self) -> bool {
        self.state().ends
    }

    /// One complete request, until the end of its answer.
    pub fn during(&self, request: impl FnOnce()) {
        self.state().asked += 1;
        request();
        self.state().asked -= 1;
        self.changed.notify_all();
    }

    /// Waits until the browser asked for the page, at most `most`.
    #[must_use]
    pub fn wait_for_page(&self, most: Duration) -> bool {
        let waited = self
            .changed
            .wait_timeout_while(self.state(), most, |state| !state.opened);
        waited.unwrap_or_else(PoisonError::into_inner).0.opened
    }

    /// Waits until there was no sign for `quiet`, or until `end`. A request
    /// that waits for its answer is a sign. True when no answer waits any
    /// more at the end.
    pub fn wait_for_end(&self, quiet: Duration) -> bool {
        let step = STEP.min(quiet / 4);
        let mut clock = Clock::default();
        loop {
            let started = Instant::now();
            let waited = self
                .changed
                .wait_timeout_while(self.state(), step, |state| !state.ends);
            let mut state = waited.unwrap_or_else(PoisonError::into_inner).0;
            if state.ends {
                break;
            }
            let sign = std::mem::take(&mut state.sign) || state.asked > 0;
            drop(state);
            if clock.count(step, started.elapsed(), sign) >= quiet {
                return true;
            }
        }
        // The answer to the request that ended the server goes out first.
        let waited =
            self.changed
                .wait_timeout_while(self.state(), Duration::from_secs(1), |state| {
                    state.asked > 0
                });
        !waited.unwrap_or_else(PoisonError::into_inner).1.timed_out()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    use super::{Clock, Signs};

    const STEP: Duration = Duration::from_secs(5);

    #[test]
    fn the_sleep_of_the_computer_is_no_quiet_time() {
        let mut clock = Clock::default();
        assert_eq!(clock.count(STEP, STEP, false), STEP);
        // The lid was closed for a night inside one step.
        let night = Duration::from_secs(8 * 3600);
        assert_eq!(clock.count(STEP, night, false), STEP * 3);
        assert_eq!(clock.count(STEP, STEP, true), Duration::ZERO);
        assert_eq!(clock.count(STEP, STEP, false), STEP);
    }

    /// The clock never counts more than the real time, so a slow computer only
    /// makes the wait longer.
    #[test]
    fn a_sign_starts_the_quiet_time_again() {
        let signs = Signs::default();
        let quiet = Duration::from_millis(400);
        signs.sign();
        let started = Instant::now();
        signs.wait_for_end(quiet);
        // The step with the sign, then the complete quiet time.
        let took = started.elapsed();
        assert!(took >= quiet / 4 + quiet, "{took:?}");
    }

    /// The request is there before the wait starts, and the test looks at the
    /// order and not at a time.
    #[test]
    fn a_request_that_waits_for_its_answer_keeps_the_server() {
        let signs = Signs::default();
        let quiet = Duration::from_millis(200);
        let answered = AtomicBool::new(false);
        let (begins, begun) = mpsc::channel();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                signs.during(|| {
                    begins.send(()).expect("the test waits");
                    std::thread::sleep(quiet * 5);
                    answered.store(true, Ordering::SeqCst);
                });
            });
            begun.recv().expect("the request begins");
            signs.wait_for_end(quiet);
            assert!(
                answered.load(Ordering::SeqCst),
                "the server ended before the answer"
            );
        });
    }

    #[test]
    fn end_stops_it_at_once_and_a_page_that_never_comes_is_known() {
        let signs = Signs::default();
        assert!(!signs.wait_for_page(Duration::from_millis(50)));
        signs.open();
        assert!(signs.wait_for_page(Duration::from_secs(60)));
        signs.end();
        signs.wait_for_end(Duration::from_secs(60));
    }
}
