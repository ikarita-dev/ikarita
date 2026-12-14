//! The messages of the commands `map` and `check` (10d): the common
//! errors, the messages of map and check, and the usage errors. Each text
//! is the one of the table of 10d, with the name of the tool from its one
//! definition.

use std::io;

use ikarita_git::{GitError, GitVersion};
use ikarita_model::NAME;

use crate::errors::ErrorMessage;
use crate::version::{KeyLine, Version};

mod skill;
pub use skill::{no_home, skill_foreign, skill_not_file, skill_outdated, skill_write_failed};

/// One line of a warning or a note on standard error, and its item of
/// `warnings` in JSON (10a): the code, and the text without `<name>: `.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notice {
    pub code: &'static str,
    pub message: String,
}

/// An error whose whole line is fixed (the tables with the column
/// "Text").
fn whole(code: &'static str, message: String) -> ErrorMessage {
    ErrorMessage::whole(code, &message, Vec::new())
}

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

/// `not-a-repository`.
#[must_use]
pub fn not_a_repository() -> ErrorMessage {
    ErrorMessage::new(
        "not-a-repository",
        "the current folder is not inside the working folder of a git repository",
        "Run the command inside the repository to map.",
        Vec::new(),
    )
}

/// `git-too-old`.
#[must_use]
pub fn git_too_old(version: GitVersion) -> ErrorMessage {
    ErrorMessage::new(
        "git-too-old",
        &format!("this is git {version}, and {NAME} needs git 2.31 or later"),
        "Install a newer git, then run the command again.",
        Vec::new(),
    )
}

/// `git-missing` or `git-failed`.
#[must_use]
pub fn of_git(error: &GitError) -> ErrorMessage {
    match error {
        GitError::Missing => ErrorMessage::new(
            "git-missing",
            "the command \"git\" was not found",
            "Install git 2.31 or later, then run the command again.",
            Vec::new(),
        ),
        GitError::Failed {
            command,
            message,
            details,
        } => ErrorMessage::new(
            "git-failed",
            &format!("\"{command}\" failed: {message}"),
            "Run the command again; if it fails again, run that git command to see why.",
            details.clone(),
        ),
        GitError::Write { path, message } => ErrorMessage::new(
            "write-failed",
            &format!("{} cannot be written ({message})", path.display()),
            "Check the free space, the folder and its permissions, then run the command again.",
            Vec::new(),
        ),
    }
}

/// The message of the system of an error, without its number.
#[must_use]
pub fn system_message(error: &io::Error) -> String {
    without_number(&error.to_string())
}

/// The text of a message of the system without ` (os error <n>)` at its
/// end.
#[must_use]
pub fn without_number(text: &str) -> String {
    match text.rfind(" (os error ") {
        Some(at) if text.ends_with(')') => text[..at].to_owned(),
        _ => text.to_owned(),
    }
}

/// `write-failed`: a file of the path (from the root) cannot be written.
/// A path that is too long for the file system names its cause (10d).
#[must_use]
pub fn write_failed(path: &str, error: &io::Error) -> ErrorMessage {
    if error.kind() == io::ErrorKind::InvalidFilename {
        return ErrorMessage::new(
            "write-failed",
            &format!("{path} cannot be written: the path is too long for the file system"),
            "The path of a page comes from the module path of its part: the folders after the \
             crate in this path. Make the names of those modules shorter, or the modules less \
             deep, then run the command again.",
            Vec::new(),
        );
    }
    ErrorMessage::new(
        "write-failed",
        &format!("{path} cannot be written ({})", system_message(error)),
        "Check the free space, the folder and its permissions, then run the command again.",
        Vec::new(),
    )
}

/// `internal`: a defect of the tool.
#[must_use]
pub fn internal(message: &str) -> ErrorMessage {
    ErrorMessage::of_core(&ikarita_core::CoreError::Internal {
        message: message.to_owned(),
    })
}

/// Why the map folder blocks the map (09a, steps 1 and 2). Each names
/// the path from the root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Blocked {
    /// `docs` or the map folder is a file.
    NotAFolder(String),
    /// `docs` or the map folder is a symbolic link.
    Link(String),
    /// A foreign file at the path of a map file.
    Foreign(String),
    /// A folder at the path of a page.
    Folder(String),
    /// A file where the path of a page needs a folder.
    File(String),
    /// A symbolic link where the path of a page needs a folder.
    LinkFolder(String),
    /// `docs` or the map folder is another git repository: it holds
    /// `.git`, or the index has a gitlink (a submodule) at its path.
    Repository(String),
    /// A folder inside the map folder is another git repository.
    RepositoryInside(String),
}

/// `map-folder-blocked`.
#[must_use]
pub fn map_folder_blocked(blocked: &Blocked) -> ErrorMessage {
    let away = format!("Move it away, then run \"{NAME} map\" again.");
    let again = format!("Move it out of docs/{NAME}/, then run \"{NAME} map\" again.");
    let other = "is another git repository (a submodule or a nested repository)";
    let git_mv = "(with \"git mv\" for a submodule), then run";
    whole(
        "map-folder-blocked",
        match blocked {
            Blocked::NotAFolder(path) => format!("{path} is not a folder. {away}"),
            Blocked::Link(path) => format!("{path} is a symbolic link. {away}"),
            Blocked::Foreign(path) => {
                format!("{path} was not made by {NAME}, and the map needs this path. {again}")
            }
            Blocked::Folder(path) => {
                format!("{path} is a folder, and the map needs this path for a page. {again}")
            }
            Blocked::File(path) => {
                format!("{path} is a file, and the map needs a folder there. {again}")
            }
            Blocked::LinkFolder(path) => {
                format!("{path} is a symbolic link, and the map needs a folder there. {again}")
            }
            Blocked::Repository(path) => format!(
                "{path} {other}, and the map of this repository cannot be committed there. Move it away {git_mv} \"{NAME} map\" again."
            ),
            Blocked::RepositoryInside(path) => format!(
                "{path} {other}, and {NAME} writes no file in it. Move it out of docs/{NAME}/ {git_mv} \"{NAME} map\" again."
            ),
        },
    )
}

/// `tool-older` (11c). When the version of the map has a pre-release
/// part, the repair names it with `--version`: with no `--version`,
/// `cargo install` never selects a pre-release ("Version requirements
/// exclude pre-release versions [...] cargo install will avoid
/// pre-releases unless explicitly asked to install one", The Cargo Book,
/// "Specifying Dependencies", "Pre-releases"), and a version with no
/// requirement operator installs exactly that version (`cargo help
/// install`, `--version`) (D157).
#[must_use]
pub fn tool_older(map: &str, tool: &str) -> ErrorMessage {
    let pre_release = Version::parse(map).is_some_and(|version| version.is_pre_release());
    let exact = if pre_release {
        format!(" --version {map}")
    } else {
        String::new()
    };
    whole(
        "tool-older",
        format!(
            "the map was made by {NAME} {map}, and this is {NAME} {tool}. Install {NAME} {map} or later: cargo install {NAME} --locked{exact}"
        ),
    )
}

/// `version-unreadable` (11c): the key `x-<name>-version` of the README
/// is in a form that the tool cannot read exactly; each line of the key
/// as written, with its number.
#[must_use]
pub fn version_unreadable(readme: &str, lines: &[KeyLine]) -> ErrorMessage {
    let places: Vec<String> = lines
        .iter()
        .map(|line| format!("line {} is {}", line.number, line.line))
        .collect();
    let places = match places.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => places.concat(),
    };
    ErrorMessage::new(
        "version-unreadable",
        &format!("the version in {readme} cannot be read exactly: {places}"),
        &format!(
            "Write it as one line x-{NAME}-version: \"<version>\", with double quotes and nothing else on the line, then run the command again."
        ),
        Vec::new(),
    )
}

/// The note `map-older` of `check` (11c).
#[must_use]
pub fn map_older(map: &str, tool: &str) -> Notice {
    Notice {
        code: "map-older",
        message: format!(
            "the map was made by {NAME} {map}, and this is {NAME} {tool}. Run \"{NAME} map\" and commit to update the map."
        ),
    }
}

/// The warning `map-folder-ignored`: git ignores a map file, the path.
#[must_use]
pub fn map_folder_ignored(path: &str) -> Notice {
    Notice {
        code: "map-folder-ignored",
        message: format!(
            "git ignores {path}, so the map cannot be committed and \"{NAME} check\" does not see it. Remove the rule that \"git check-ignore -v {path}\" shows."
        ),
    }
}

/// The warning `map-file-case`: a file of the tree is a map file with
/// other letter case (10b, step 5).
#[must_use]
pub fn map_file_case(alias: &str, path: &str) -> Notice {
    Notice {
        code: "map-file-case",
        message: format!(
            "{alias} is the map file {path} with other letter case. Run \"git mv -f {alias} {path}\", then commit."
        ),
    }
}

/// The warning `foreign-file` (09a, step 5).
#[must_use]
pub fn foreign_file(path: &str) -> Notice {
    Notice {
        code: "foreign-file",
        message: format!(
            "{path} was not made by {NAME}. Move it out of docs/{NAME}/: {NAME} owns this folder."
        ),
    }
}

mod freshness;

pub use freshness::*;

#[cfg(test)]
mod tests;
