//! The thread with a large stack on which a reader parses and walks its
//! files (04b, 05a). The stack is virtual memory: only the pages that the
//! work uses are taken.

use crate::runner::ReaderError;

/// Runs the work on a new thread with a stack of `size` bytes, and waits
/// for it. A panic of the work goes on in the thread of the caller, so
/// that the core reports it as for each other reader.
///
/// # Errors
///
/// `Internal` when the system cannot start the thread.
pub fn on_large_stack<T: Send>(
    name: &str,
    size: usize,
    work: impl FnOnce() -> T + Send,
) -> Result<T, ReaderError> {
    std::thread::scope(|scope| {
        let handle = std::thread::Builder::new()
            .name(name.to_owned())
            .stack_size(size)
            .spawn_scoped(scope, work)
            .map_err(|error| ReaderError::Internal {
                message: format!("the thread {name} cannot start: {error}"),
            })?;
        match handle.join() {
            Ok(value) => Ok(value),
            Err(panic) => std::panic::resume_unwind(panic),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_work_runs_and_gives_its_value() {
        let value = on_large_stack("test", 1 << 20, || 6 * 7).expect("the thread starts");
        assert_eq!(value, 42);
    }
}
