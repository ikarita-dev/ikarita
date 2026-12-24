//! The messages of the errors that stop the core (10d, "The errors of
//! the readers" and `internal`; 10a, "Standard output and standard
//! error"): the code, the line `<reason>. <repair>`, and the detail lines.

use ikarita_core::CoreError;
use ikarita_model::{NAME, Place, Program, ReaderError};

use crate::shown::{shown, shown_detail};

/// At most this many detail lines; then one line says how many more.
const MAX_DETAILS: usize = 20;

/// One error, as standard error and the JSON error object show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ErrorMessage {
    pub code: &'static str,
    /// The first line without the prefix `<name>: `: `<reason>. <repair>`.
    pub message: String,
    /// The reason alone: the text before the repair. The line of a hook
    /// that failed names it (10d, `hook-failed`).
    pub reason: String,
    /// The detail lines, without their two spaces.
    pub details: Vec<String>,
}

impl ErrorMessage {
    /// An error with the line `<reason>. <repair>` and its detail lines,
    /// each with the escapes of the characters that cannot be printed
    /// (10a).
    #[must_use]
    pub fn new(code: &'static str, reason: &str, repair: &str, details: Vec<String>) -> Self {
        let mut error = ErrorMessage::whole(code, &format!("{reason}. {repair}"), details);
        error.reason = shown(reason);
        error
    }

    /// An error whose whole line is given, with the escapes of the
    /// characters that cannot be printed (10a). Its reason is the text up
    /// to the first `. ` (10d, `hook-failed`: "its text up to the first
    /// `.`"; a `.` inside a path or a version is not the end).
    #[must_use]
    pub fn whole(code: &'static str, message: &str, details: Vec<String>) -> Self {
        let message = shown(message);
        let reason = message
            .split_once(". ")
            .map_or_else(|| message.clone(), |(reason, _)| reason.to_owned());
        ErrorMessage {
            code,
            message,
            reason,
            details: details.iter().map(|line| shown_detail(line)).collect(),
        }
    }

    /// The message of an error of the core.
    pub fn of_core(error: &CoreError) -> Self {
        match error {
            CoreError::NothingToMap => ErrorMessage::new(
                "nothing-to-map",
                &format!(
                    "found no Cargo.toml, go.mod or Wrangler file and no TypeScript, JavaScript, Ruby, PHP or Python app in this repository, outside the folders that {NAME} skips (testdata, node_modules, target, vendor, and names that start with \".\")"
                ),
                &format!(
                    "{NAME} v0 maps Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code."
                ),
                Vec::new(),
            ),
            CoreError::Reader { error, .. } => ErrorMessage::of_reader(error),
            CoreError::Internal { message } => internal(message),
            CoreError::ReadFailed { path, message } => read_failed(path, message),
        }
    }

    fn of_reader(error: &ReaderError) -> Self {
        match error {
            ReaderError::MissingCommand {
                command,
                needed_for,
            } => {
                let install = match command {
                    Program::Cargo => "Install Rust from https://rustup.rs",
                    Program::Go => "Install Go from https://go.dev/dl",
                };
                ErrorMessage::new(
                    "missing-command",
                    &format!(
                        "the command \"{command}\" is needed for {needed_for} and was not found"
                    ),
                    &format!("{install}, then run the command again."),
                    Vec::new(),
                )
            }
            ReaderError::BrokenManifest {
                path,
                line,
                message,
            } => broken_manifest(path, *line, message),
            ReaderError::CommandFailed {
                command,
                folder,
                message,
            } => {
                let mut lines = message.lines();
                let first = lines.next().unwrap_or_default();
                let folder = match folder.as_str() {
                    "." => "the root of the repository",
                    other => other,
                };
                if message == ikarita_exec::ROOT_NOT_UTF8 {
                    return ErrorMessage::new(
                        "root-not-utf8",
                        &format!(
                            "the path of the repository is not valid UTF-8, and \"{command}\" takes only UTF-8 paths"
                        ),
                        "Move the repository to a path that is valid UTF-8, then run the command again.",
                        Vec::new(),
                    );
                }
                if let Some(channel) = ikarita_exec::missing_toolchain(message) {
                    return ErrorMessage::new(
                        "toolchain-missing",
                        &format!(
                            "\"{command}\" needs the Rust toolchain {channel} in {folder}, and it is not installed"
                        ),
                        &format!(
                            "Install it with \"rustup toolchain install {channel}\", then run the command again."
                        ),
                        Vec::new(),
                    );
                }
                ErrorMessage::new(
                    "command-failed",
                    &format!("\"{command}\" failed in {folder}: {first}"),
                    &format!(
                        "Run the command again; if it fails again, run \"{command}\" in that folder to see why."
                    ),
                    detail_lines(&lines.collect::<Vec<_>>().join("\n")),
                )
            }
            ReaderError::SameStableName { name, places } => ErrorMessage::new(
                "same-stable-name",
                &format!("two parts have the stable name {name}: {}", joined(places)),
                "Rename the folder or the file of one of them, then run the command again.",
                Vec::new(),
            ),
            ReaderError::ReadFailed { path, message } => read_failed(path, message),
            ReaderError::Internal { message } => internal(message),
        }
    }

    /// The lines on standard error, each with LF: the first line with the
    /// prefix, then each detail line with two spaces, at most 20, then
    /// `  … <n> more lines` when there are more.
    pub fn standard_error(&self) -> String {
        let mut text = format!("{NAME}: {}\n", self.message);
        for line in self.details.iter().take(MAX_DETAILS) {
            text.push_str(&format!("  {line}\n"));
        }
        if self.details.len() > MAX_DETAILS {
            text.push_str(&format!(
                "  … {} more lines\n",
                self.details.len() - MAX_DETAILS
            ));
        }
        text
    }
}

/// `read-failed`: a file of the tree cannot be read, by the core or by a
/// reader; or the record of shares (14c).
#[must_use]
pub fn read_failed(path: &str, message: &str) -> ErrorMessage {
    ErrorMessage::new(
        "read-failed",
        &format!(
            "{path} cannot be read ({})",
            crate::messages::without_number(message)
        ),
        "Check the file and its permissions, then run the command again.",
        Vec::new(),
    )
}

fn internal(message: &str) -> ErrorMessage {
    ErrorMessage::new(
        "internal",
        &format!("internal error: {message}"),
        &format!(
            "Report it at https://github.com/{NAME}-dev/{NAME}/issues with the output of \"{NAME} --version\"."
        ),
        Vec::new(),
    )
}

/// The rows of `broken-manifest`, by the file: a `Cargo.toml`, a `go.mod`
/// or a Wrangler file.
fn broken_manifest(path: &str, line: Option<u32>, message: &str) -> ErrorMessage {
    const REPAIR: &str = "Repair the file, then run the command again.";
    const OUTSIDE: &str = "belongs to a Cargo workspace outside the repository";
    let file = path.rsplit('/').next().unwrap_or(path);
    match file {
        "Cargo.toml" if message == OUTSIDE => ErrorMessage::new(
            "broken-manifest",
            &format!("{path} {OUTSIDE}"),
            "Run the command in the repository of that workspace: one map shows one repository.",
            Vec::new(),
        ),
        "Cargo.toml" => ErrorMessage::new(
            "broken-manifest",
            &format!("{path}: \"cargo metadata\" refused it"),
            REPAIR,
            detail_lines(message),
        ),
        "go.mod" => ErrorMessage::new(
            "broken-manifest",
            &format!("{path}: \"go list -m\" refused it"),
            REPAIR,
            detail_lines(message),
        ),
        _ => {
            let place = match line {
                Some(line) => format!("{path}:{line}"),
                None => path.to_owned(),
            };
            ErrorMessage::new(
                "broken-manifest",
                &format!("{place}: {message}"),
                REPAIR,
                Vec::new(),
            )
        }
    }
}

/// The lines of a text, without the empty lines at its end.
fn detail_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    while lines.last().is_some_and(|line| line.trim().is_empty()) {
        lines.pop();
    }
    lines
}

/// `<place>`, `<place> and <place>`, or `<place>, <place> and <place>`.
fn joined(places: &[Place]) -> String {
    let texts: Vec<String> = places
        .iter()
        .map(|place| match place.line {
            Some(line) => format!("{}:{line}", place.path),
            None => place.path.clone(),
        })
        .collect();
    match texts.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests;
