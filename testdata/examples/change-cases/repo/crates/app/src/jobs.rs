//! The jobs that the app runs each night.

mod sweep;

/// Runs each job one time.
pub fn run() -> usize {
    sweep::run()
}
