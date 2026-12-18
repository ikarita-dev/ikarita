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
