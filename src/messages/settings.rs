//! The messages of the settings file `<name>.toml` (23a, D346) and of
//! the command `template` (D358).

use ikarita_model::NAME;

use super::Notice;
use crate::errors::ErrorMessage;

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
        &format!("Repair the file, or choose the template again with: {NAME} template"),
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

/// The line of `template <name>` that wrote the file.
#[must_use]
pub fn template_saved(title: &str) -> String {
    format!(
        "Saved the description template {title} in {}. Commit it with your next change.",
        settings_file()
    )
}

/// The line of `template <name>` when the file has that template already.
#[must_use]
pub fn template_same(title: &str) -> String {
    format!(
        "The description template is already {title} ({}).",
        settings_file()
    )
}

/// The line of `template` with no name and no terminal: the state.
#[must_use]
pub fn template_state(title: Option<&str>) -> String {
    match title {
        Some(title) => format!("Description template: {title} ({}).", settings_file()),
        None => format!("No description template yet. A person chooses it with: {NAME} template"),
    }
}

/// The two lines of `open` and `template` served by the local server
/// (23a, 23b). When no browser opens, the first line gives the address
/// to open.
#[must_use]
pub fn served_lines(repository: &str, address: &str, template: bool, opened: bool) -> String {
    let what = if template {
        "the description templates"
    } else {
        "the map"
    };
    let first = if opened {
        format!("Opened {what} of {repository} in the browser: {address}")
    } else {
        format!("The browser could not be opened. Open {what} of {repository} at: {address}")
    };
    let second = if template {
        "Stop with Ctrl+C.".to_owned()
    } else {
        format!(
            "The page can save your description template in {}. Stop with Ctrl+C.",
            settings_file()
        )
    };
    format!("{first}\n{second}\n")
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
