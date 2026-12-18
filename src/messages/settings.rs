//! The messages of the settings file `ikarita.toml` (23a, D346) and of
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
