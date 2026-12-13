//! The record of the children that run now, so that a signal can stop
//! them (03e, 10a).

use std::sync::{Mutex, MutexGuard, PoisonError};

use rustix::process::{Pid, Signal, kill_process_group};

/// The process group of each child that runs now: its number is the
/// number of the child (`process_group(0)`).
static RUNNING: Mutex<Vec<u32>> = Mutex::new(Vec::new());

pub(super) fn running_groups() -> MutexGuard<'static, Vec<u32>> {
    RUNNING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Kills the process group of each child that runs now, then runs `then`
/// while it holds the record, so that no new child starts (03e, 10a: on a
/// signal, no child runs on). `then` usually stops the process.
pub fn kill_children_and(then: impl FnOnce()) {
    let running = running_groups();
    for group in running.iter() {
        if let Ok(raw) = i32::try_from(*group)
            && let Some(pid) = Pid::from_raw(raw)
        {
            let _ = kill_process_group(pid, Signal::KILL);
        }
    }
    then();
    drop(running);
}
