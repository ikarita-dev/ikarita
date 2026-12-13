//! Standard output and standard error (10a): the result on standard
//! output, each error, warning and note on standard error with the prefix
//! `<name>: `, colour only where it is allowed, and the items of
//! `warnings` of the JSON result.

use std::ffi::OsString;
use std::io::Write;

use ikarita_model::NAME;
use serde::Serialize;

use crate::errors::ErrorMessage;
use crate::messages::Notice;
use crate::shown::shown;

const RED: &str = "\x1b[31m";
const YELLOW: &str = "\x1b[33m";
const RESET: &str = "\x1b[0m";

/// True when a stream gets colour (10a): it is a terminal, `NO_COLOR` is
/// not set or is empty, and `TERM` is not `dumb`.
#[must_use]
pub fn colour(terminal: bool, env: &[(OsString, OsString)]) -> bool {
    let value = |name: &str| {
        env.iter()
            .rev()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    };
    terminal
        && value("NO_COLOR").is_none_or(|value| value.is_empty())
        && value("TERM").is_none_or(|value| value != "dumb")
}

/// One item of `warnings` (10a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Warning {
    pub code: &'static str,
    pub message: String,
}

/// The two streams of a run.
pub struct Output<'a> {
    out: &'a mut dyn Write,
    err: &'a mut dyn Write,
    out_colour: bool,
    err_colour: bool,
    warnings: Vec<Warning>,
    /// True after a write to standard output failed (it is closed).
    out_failed: bool,
}

impl<'a> Output<'a> {
    #[must_use]
    pub fn new(
        out: &'a mut dyn Write,
        err: &'a mut dyn Write,
        out_colour: bool,
        err_colour: bool,
    ) -> Self {
        Output {
            out,
            err,
            out_colour,
            err_colour,
            warnings: Vec::new(),
            out_failed: false,
        }
    }

    /// Writes text to standard output. After a failure, nothing more is
    /// written there.
    pub fn result(&mut self, text: &str) {
        if self.out_failed {
            return;
        }
        if self.out.write_all(text.as_bytes()).is_err() || self.out.flush().is_err() {
            self.out_failed = true;
        }
    }

    /// True when standard output is closed: the command then exits 2.
    #[must_use]
    pub fn out_failed(&self) -> bool {
        self.out_failed
    }

    /// The word in red when standard output gets colour (the group word of
    /// a line of `check`), padded to the field of 9 characters.
    #[must_use]
    pub fn group_word(&self, word: &str) -> String {
        let padding = " ".repeat(9usize.saturating_sub(word.chars().count()));
        if self.out_colour {
            format!("{RED}{word}{RESET}{padding}")
        } else {
            format!("{word}{padding}")
        }
    }

    fn line(&mut self, colour: Option<&str>, message: &str) {
        let prefix = match colour {
            Some(colour) if self.err_colour => format!("{colour}{NAME}:{RESET}"),
            _ => format!("{NAME}:"),
        };
        // Standard error that cannot be written changes nothing.
        let _ = writeln!(self.err, "{prefix} {message}");
    }

    /// An error and its detail lines.
    pub fn error(&mut self, error: &ErrorMessage) {
        let text = error.standard_error();
        let mut lines = text.lines();
        if let Some(first) = lines.next() {
            let message = first.strip_prefix(&format!("{NAME}: ")).unwrap_or(first);
            self.line(Some(RED), message);
        }
        for detail in lines {
            let _ = writeln!(self.err, "{detail}");
        }
    }

    /// A warning: one line, and one item of `warnings`.
    pub fn warning(&mut self, notice: Notice) {
        self.notice(Some(YELLOW), &notice);
    }

    /// A note: one line with no colour, and one item of `warnings`.
    pub fn note(&mut self, notice: Notice) {
        self.notice(None, &notice);
    }

    /// The line of a warning or a note and its item of `warnings`, with
    /// the escapes of the characters that cannot be printed (10a).
    fn notice(&mut self, colour: Option<&str>, notice: &Notice) {
        let message = shown(&notice.message);
        self.line(colour, &message);
        self.warnings.push(Warning {
            code: notice.code,
            message,
        });
    }

    /// The items of `warnings`, in the order of their lines.
    #[must_use]
    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }
}

/// The JSON document of a result or of an error (10a): one object with
/// one key, in the form of the map data, with one LF at the end.
#[must_use]
pub fn json_document<T: Serialize>(key: &str, value: &T) -> String {
    // A value of the tool has only strings, numbers, booleans, lists and
    // objects with fixed keys, in the order of their fields, so it always
    // serializes.
    let mut text = serde_json::to_string_pretty(&Keyed { key, value }).unwrap_or_default();
    text.push('\n');
    text
}

/// An object with one key, whose value keeps the order of its fields.
struct Keyed<'a, T> {
    key: &'a str,
    value: &'a T,
}

impl<T: Serialize> Serialize for Keyed<'_, T> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let mut map = serializer.serialize_map(Some(1))?;
        map.serialize_entry(self.key, self.value)?;
        map.end()
    }
}

/// The error object (10a).
#[derive(Serialize)]
pub struct ErrorObject<'a> {
    pub code: &'a str,
    pub message: &'a str,
    pub details: &'a [String],
}

impl<'a> ErrorObject<'a> {
    #[must_use]
    pub fn of(error: &'a ErrorMessage) -> Self {
        ErrorObject {
            code: error.code,
            message: &error.message,
            details: &error.details,
        }
    }
}
