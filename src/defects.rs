//! A panic is a defect of the tool (07a, 10d): the person gets the error
//! `internal` with the place in the code, and never a stop with no message.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, PoisonError};

use ikarita_core::CoreError;

use crate::errors::ErrorMessage;

/// The place of the last panic.
static LAST: Mutex<Option<String>> = Mutex::new(None);

/// Installs a panic hook that prints nothing and keeps the place: no line
/// `thread … panicked` reaches standard error.
pub fn quiet_panics() {
    std::panic::set_hook(Box::new(|panic| {
        let place = panic
            .location()
            .map(|place| format!("{}:{}", short(place.file()), place.line()));
        *LAST.lock().unwrap_or_else(PoisonError::into_inner) = place;
    }));
}

/// The path of a file from the folder of its crate: a path of the computer
/// that made the build says nothing to a person.
fn short(path: &str) -> &str {
    let Some(at) = path.rfind("/src/") else {
        return path;
    };
    &path[path[..at].rfind('/').map_or(0, |above| above + 1)..]
}

/// Runs a part of the tool; a panic in it becomes the error `internal`.
///
/// # Errors
///
/// `internal` after a panic.
pub fn caught<T>(run: impl FnOnce() -> T) -> Result<T, ErrorMessage> {
    catch_unwind(AssertUnwindSafe(run)).map_err(|_| {
        let place = LAST.lock().unwrap_or_else(PoisonError::into_inner).take();
        let place = place.map(|place| format!(" at {place}"));
        ErrorMessage::of_core(&CoreError::Internal {
            message: format!("the tool stopped{}", place.unwrap_or_default()),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{caught, quiet_panics, short};

    #[test]
    fn a_defect_gives_a_message_with_its_place() {
        quiet_panics();
        assert_eq!(caught(|| 1), Ok(1));
        let looks: Vec<u8> = Vec::new();
        let at = looks.len();
        let error = caught(|| looks[at]).expect_err("a panic");
        assert_eq!(error.code, "internal");
        let start = "internal error: the tool stopped at src/defects.rs:";
        assert!(error.message.starts_with(start), "{}", error.message);
        assert!(error.message.contains("Report it at"));
    }

    #[test]
    fn a_place_starts_at_the_folder_of_the_crate() {
        let own = "/home/x/.cargo/registry/src/index/ikarita-core-1.0.0/src/request/data.rs";
        assert_eq!(short(own), "ikarita-core-1.0.0/src/request/data.rs");
        assert_eq!(short("crates/core/src/flow.rs"), "core/src/flow.rs");
        assert_eq!(short("src/cli.rs"), "src/cli.rs");
    }
}
