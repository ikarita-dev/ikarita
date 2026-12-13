//! The thread with a large stack on which the reader parses and walks the
//! Rust files (04b, "A file that the reader does not parse"). `syn` parses
//! by recursion, so a hostile file (50 000 `!` in one expression, 5 000
//! nested modules) needs a deep stack. Measured with `syn` 3.0.10: at most
//! 256 MiB in a debug build and 96 MiB in a release build. The stack is
//! virtual memory: only the pages that a parse uses are taken.

use ikarita_model::ReaderError;

/// The size of the stack: four times the measured need.
const STACK: usize = 1 << 30;

/// Runs the work on a new thread with the large stack, and waits for it. A
/// panic of the work goes on in the thread of the caller, so that the core
/// reports it as for each other reader.
///
/// # Errors
///
/// `Internal` when the system cannot start the thread.
pub(crate) fn on_large_stack<T: Send>(work: impl FnOnce() -> T + Send) -> Result<T, ReaderError> {
    std::thread::scope(|scope| {
        let handle = std::thread::Builder::new()
            .name("rust-reader".to_owned())
            .stack_size(STACK)
            .spawn_scoped(scope, work)
            .map_err(|error| ReaderError::Internal {
                message: format!("the Rust reader cannot start its thread: {error}"),
            })?;
        match handle.join() {
            Ok(value) => Ok(value),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}
