//! The thread with a large stack on which the Go reader parses and reads
//! the Go files and runs the patterns (05c). tree-sitter parses with a
//! stack of its own, and the code of the reader walks a tree with a
//! cursor, not by recursion; the large stack is a margin for the code of
//! the libraries.

use ikarita_model::ReaderError;

/// The size of the stack: virtual memory, of which only the pages that
/// the work uses are taken.
const STACK: usize = 256 << 20;

/// Runs the work on a new thread with the large stack, and waits for it. A
/// panic of the work goes on in the thread of the caller.
///
/// # Errors
///
/// `Internal` when the system cannot start the thread.
pub(crate) fn on_large_stack<T: Send>(work: impl FnOnce() -> T + Send) -> Result<T, ReaderError> {
    std::thread::scope(|scope| {
        let handle = std::thread::Builder::new()
            .name("go-reader".to_owned())
            .stack_size(STACK)
            .spawn_scoped(scope, work)
            .map_err(|error| ReaderError::Internal {
                message: format!("the Go reader cannot start its thread: {error}"),
            })?;
        match handle.join() {
            Ok(value) => Ok(value),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}
