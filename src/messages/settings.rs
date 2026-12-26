//! The messages of the settings file `<name>.toml` (D346, D590, D594) and
//! of the local server.

use ikarita_model::NAME;

use super::Notice;
use crate::errors::ErrorMessage;
use crate::serve::signs::QUIET;

/// The name of the settings file at the root of git.
#[must_use]
pub fn settings_file() -> String {
    format!("{NAME}.toml")
}

/// `settings-bad`: the file cannot be read, or a value breaks a rule.
/// `line` is the line of the value, from 1.
#[must_use]
pub fn settings_bad(line: Option<usize>, reason: &str) -> ErrorMessage {
    let place = match line {
        Some(line) => format!("{}:{line}", settings_file()),
        None => settings_file(),
    };
    ErrorMessage::new(
        "settings-bad",
        &format!("{place}: {reason}"),
        "Repair the file, then run the command again.",
        Vec::new(),
    )
}

/// `settings-key-unknown`: a key that this version does not know. A newer
/// version of the tool may have written it, so it stays.
#[must_use]
pub fn settings_key_unknown(line: Option<usize>, key: &str) -> Notice {
    let place = match line {
        Some(line) => format!("{}:{line}", settings_file()),
        None => settings_file(),
    };
    Notice {
        code: "settings-key-unknown",
        message: format!(
            "{place}: this version of {NAME} does not know the key '{key}'. It stays as it is."
        ),
    }
}

/// `settings-key-old`: a key of the choice of where descriptions go,
/// which 0.1.0-alpha.19 removed (D590).
#[must_use]
pub fn settings_key_old(line: Option<usize>, key: &str) -> Notice {
    let place = match line {
        Some(line) => format!("{}:{line}", settings_file()),
        None => settings_file(),
    };
    Notice {
        code: "settings-key-old",
        message: format!(
            "{place}: the key '{key}' does nothing now: each description goes into docs/{NAME}/descriptions/. Remove the key."
        ),
    }
}

/// `command-removed`: `template`, for one release (D590).
#[must_use]
pub fn template_removed() -> ErrorMessage {
    ErrorMessage::new(
        "command-removed",
        &format!(
            "\"{NAME} template\" is gone: there is nothing to choose, each description goes into docs/{NAME}/descriptions/"
        ),
        &format!("Write one with: {NAME} describe <part> \"<what it does>\""),
        Vec::new(),
    )
}

/// The two lines of `open` served by the local server (23b). When no
/// browser opens, the first line gives the address to open.
#[must_use]
pub fn served_lines(repository: &str, address: &str, opened: bool) -> String {
    let first = if opened {
        format!("Opened the map of {repository} in the browser: {address}")
    } else {
        format!("The browser could not be opened. Open the map of {repository} at: {address}")
    };
    format!("{first}\nThe page can save the descriptions that you edit. Stop with Ctrl+C.\n")
}

/// The lines of `open` with the local server that continues (23c).
#[must_use]
pub fn left_lines(repository: &str, address: &str, words: &str, stop_now: &str) -> String {
    let minutes = QUIET.as_secs() / 60;
    format!(
        "Opened the map of {repository} in the browser: {address}\n{words}\nIts server continues after this command. It stops by itself {minutes} minutes after the last page closed. To stop it now: {stop_now}\n"
    )
}

/// `server-failed`: the local server cannot start (23b).
#[must_use]
pub fn server_failed(reason: &str) -> ErrorMessage {
    ErrorMessage::new(
        "server-failed",
        &format!("the local server of the page could not start: {reason}"),
        &format!("Write the page as a file with: {NAME} open --json"),
        Vec::new(),
    )
}
