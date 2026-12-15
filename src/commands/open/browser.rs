//! The browser (10c, "The browser"): `open` on macOS, `xdg-open` on
//! Linux, with the absolute path of the page and no `#`. The program gets
//! an empty standard input and its output goes nowhere; the tool waits at
//! most 5 seconds and never stops it. With `CI` or `GITHUB_ACTIONS` set
//! to `true`, the tool starts no program: a CI machine has no person at a
//! browser (the rule of 11b for the hooks).

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::Duration;

use ikarita_exec::{Launched, find_program, launch};

use crate::setup::in_ci;

/// The longest wait for the program (10c).
const WAIT: Duration = Duration::from_secs(5);

/// The program that opens a file in the browser on this system.
const fn program() -> &'static str {
    if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    }
}

/// Opens the page in the browser. True when the browser is open: the
/// program exits 0, or still runs after 5 seconds. False when the program
/// is not found, does not start or exits with another code, and in CI.
#[must_use]
pub fn open_browser(page: &Path, env: &[(OsString, OsString)]) -> bool {
    if in_ci(env) {
        return false;
    }
    let path = env
        .iter()
        .rev()
        .find(|(key, _)| key == "PATH")
        .map(|(_, value)| value.as_os_str());
    let Some(found) = find_program(program(), path) else {
        return false;
    };
    let folder = page.parent().unwrap_or(Path::new("/"));
    let args: [&OsStr; 1] = [page.as_os_str()];
    matches!(
        launch(&found, &args, folder, env, WAIT),
        Ok(Launched::Exited(Some(0)) | Launched::Running)
    )
}
