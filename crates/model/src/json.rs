//! The JSON form of the map data, byte by byte (02c): the writer and the
//! reader.
//!
//! The pretty form of `serde_json` (an indent of two spaces) is the
//! form of 02c: one key or one item on each line, `[]` for an empty
//! list, one space after `:`, LF at the end of each line, and only `"`,
//! `\` and U+0000 to U+001F escaped, the short forms where they exist and
//! else `\u00XX` with lowercase digits. The tests of this module hold
//! each of these rules, so a new version of the library cannot change
//! them without notice.

use std::fmt;

use serde::Deserialize;

use crate::check::MapProblem;
use crate::map::{FORMAT, Map};

/// Why a text is not map data that this version can read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The value of `format` is not the format of this version (02c).
    UnknownFormat(u64),
    /// The text is not JSON in the shape of the map data.
    Json(String),
    /// The JSON has the shape of the map data, but breaks a rule of the
    /// model.
    Invalid(MapProblem),
}

impl fmt::Display for ReadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::UnknownFormat(found) => write!(
                formatter,
                "the map data has the format {found}, and this version reads only the format {FORMAT}"
            ),
            ReadError::Json(message) => write!(formatter, "the map data is not valid: {message}"),
            ReadError::Invalid(problem) => {
                write!(formatter, "the map data breaks a rule: {problem}")
            }
        }
    }
}

impl std::error::Error for ReadError {}

/// Only the field `format`, read before the rest, so that a later format
/// with a different shape gets the clear message of `UnknownFormat`.
#[derive(Deserialize)]
struct FormatOnly {
    format: u64,
}

impl Map {
    /// The map data as JSON, in the exact form of 02c, with one LF at the
    /// end.
    #[must_use]
    pub fn to_json(&self) -> String {
        // The types of the map data have only strings, integers, booleans,
        // lists and objects with fixed keys: serde_json cannot fail on
        // them, so an error here is a defect of this crate.
        let mut text = serde_json::to_string_pretty(self).expect("the map data always serializes");
        text.push('\n');
        text
    }

    /// Reads map data, and checks the rules of the model on it.
    ///
    /// # Errors
    ///
    /// `UnknownFormat` for a value of `format` that this version does not
    /// read, `Json` for a text that is not JSON in the shape of the map
    /// data (also a missing or an unknown key, or a number with a sign or
    /// a fraction), and `Invalid` for data that breaks a rule of the model
    /// (see `Map::check`).
    pub fn from_json(text: &str) -> Result<Map, ReadError> {
        let json_error = |error: serde_json::Error| ReadError::Json(error.to_string());
        let format = serde_json::from_str::<FormatOnly>(text)
            .map_err(json_error)?
            .format;
        if format != u64::from(FORMAT) {
            return Err(ReadError::UnknownFormat(format));
        }
        let map: Map = serde_json::from_str(text).map_err(json_error)?;
        map.check().map_err(ReadError::Invalid)?;
        Ok(map)
    }
}

#[cfg(test)]
mod tests;
