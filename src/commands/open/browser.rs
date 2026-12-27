//! The browser (10c, "The browser"): `open` on macOS, `xdg-open` on
//! Linux, with the absolute path of the page and no `#`. The program gets
//! an empty standard input and its output goes nowhere; the tool waits at
//! most 5 seconds and never stops it. With `CI` or `GITHUB_ACTIONS` set
//! to `true`, the tool starts no program: a CI machine has no person at a
//! browser (the rule of 11b for the hooks).

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::time::Duration;

use ikarita_exec::{Launched, find_program, launch, search_path};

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
pub fn open_browser(page: &Path, repository: &Path, env: &[(OsString, OsString)]) -> bool {
    let folder = page.parent().unwrap_or(Path::new("/"));
    launch_browser(page.as_os_str(), folder, repository, env)
}

/// Opens the address of the local server in the browser (23b), with the
/// same rules as a page file.
#[must_use]
pub fn open_address(address: &str, repository: &Path, env: &[(OsString, OsString)]) -> bool {
    launch_browser(OsStr::new(address), Path::new("/"), repository, env)
}

/// Starts the program of the system on the target; it is never a file of the
/// repository (D1082).
fn launch_browser(
    target: &OsStr,
    folder: &Path,
    repository: &Path,
    env: &[(OsString, OsString)],
) -> bool {
    if in_ci(env) {
        return false;
    }
    let path = env
        .iter()
        .rev()
        .find(|(key, _)| key == "PATH")
        .map(|(_, value)| search_path(value, repository));
    let Some(found) = find_program(program(), path.as_deref()) else {
        return false;
    };
    if is_real_in_a_test(&found, env) {
        eprintln!(
            "A test must not open the browser of the person: put a stand-in for \"{}\" first on its PATH (tests/commands/tool_path.rs).",
            program()
        );
        std::process::exit(101);
    }
    let args: [&OsStr; 1] = [target];
    matches!(
        launch(&found, &args, folder, env, WAIT),
        Ok(Launched::Exited(Some(0)) | Launched::Running)
    )
}

/// True when a test (`<NAME>_TEST_RUN` is `1`) would start a program that is
/// not a stand-in: a script with the word `stand-in`.
fn is_real_in_a_test(program: &Path, env: &[(OsString, OsString)]) -> bool {
    let name = format!("{}_TEST_RUN", ikarita_model::NAME.to_ascii_uppercase());
    let is_test = env.iter().any(|(key, value)| *key == *name && value == "1");
    is_test && !std::fs::read_to_string(program).is_ok_and(|text| text.contains("stand-in"))
}
