//! The usage errors of the arguments (10a, "Options and usage errors";
//! 10d, "The common errors"): code `usage`, exit 2.

use ikarita_model::NAME;

use crate::errors::ErrorMessage;

/// `usage`: an unknown command.
#[must_use]
pub fn unknown_command(word: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("unknown command '{word}'"),
        &format!(
            "The commands are {}. Run \"{NAME} --help\".",
            crate::cli::listing::names_in_words()
        ),
        Vec::new(),
    )
}

/// `usage`: an unknown option of a command.
#[must_use]
pub fn unknown_option(option: &str, command: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("unknown option '{option}' for \"{NAME} {command}\""),
        &format!("Run \"{NAME} {command} --help\"."),
        Vec::new(),
    )
}

/// `usage`: an option that is given two times.
#[must_use]
pub fn option_two_times(option: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("the option {option} is given two times"),
        "Give it one time.",
        Vec::new(),
    )
}

/// `usage`: an option that needs a value and has none, with the example
/// of its value (10d).
#[must_use]
pub fn needs_value(command: &str, option: &str, example: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("the option {option} needs a value"),
        &format!("For example: {NAME} {command} {option} {example}."),
        Vec::new(),
    )
}

/// `usage`: two options that cannot go together.
#[must_use]
pub fn cannot_go_with(command: &str, option: &str, other: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("{option} cannot go with {other}"),
        &format!("Run \"{NAME} {command} --help\"."),
        Vec::new(),
    )
}

/// `usage`: one argument too many, for a command that takes no argument.
#[must_use]
pub fn too_many(command: &str, word: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("\"{NAME} {command}\" takes no argument and got '{word}'"),
        &format!("Run \"{NAME} {command} --help\"."),
        Vec::new(),
    )
}

/// `usage`: one argument too many, for a command that takes one position
/// (`open`, `share`).
#[must_use]
pub fn too_many_positions(command: &str, word: &str) -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("\"{NAME} {command}\" takes one position and got '{word}'"),
        &format!("Put a position in single quotes. Run \"{NAME} {command} --help\"."),
        Vec::new(),
    )
}

/// `usage`: `unshare` with no argument (10d).
#[must_use]
pub fn needs_share_argument() -> ErrorMessage {
    ErrorMessage::new(
        "usage",
        &format!("\"{NAME} unshare\" needs a link or an identifier"),
        &format!("For example: {NAME} unshare 3q2-7wAAAAC-ASNFZ4mrzQ."),
        Vec::new(),
    )
}
