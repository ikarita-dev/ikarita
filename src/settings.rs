//! The settings file `<name>.toml` at the root of git (D346, D594): its
//! one table `[descriptions]` holds `required`. The tool never needs the
//! file, and never writes it.

#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;

use toml_edit::Document;

use crate::errors::ErrorMessage;
use crate::guarded::read_inside;
use crate::messages::{
    Notice, settings_bad, settings_file, settings_key_old, settings_key_unknown,
};
use crate::output::Output;

/// The keys of the choice of 0.1.0-alpha.10 to 0.1.0-alpha.18 (D590).
const OLD: [&str; 2] = ["template", "custom"];

/// The settings of a repository. With no file, each has its default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// `[descriptions] required`: `check` fails on a changed part with no
    /// description (D594).
    pub required: bool,
}

impl Settings {
    /// The settings of the file at the root, with a note for each key
    /// that this version does not know or that does nothing now.
    ///
    /// # Errors
    ///
    /// `settings-bad` when the file cannot be read or breaks a rule.
    pub fn load(root: &Path) -> Result<(Settings, Vec<Notice>), ErrorMessage> {
        match read_inside(root, &settings_file()) {
            Ok(bytes) => match String::from_utf8(bytes) {
                Ok(text) => Settings::parse(&text),
                Err(_) => Err(settings_bad(None, "the file is not UTF-8 text")),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Ok((Settings::default(), Vec::new()))
            }
            Err(error) => Err(settings_bad(None, &format!("cannot read it: {error}"))),
        }
    }

    /// The settings of a text, with the notes.
    ///
    /// # Errors
    ///
    /// `settings-bad` for a text that is not TOML, or a value that breaks
    /// a rule.
    pub fn parse(text: &str) -> Result<(Settings, Vec<Notice>), ErrorMessage> {
        let line = |span: Option<std::ops::Range<usize>>| {
            span.map(|span| text[..span.start.min(text.len())].matches('\n').count() + 1)
        };
        let document = Document::parse(text)
            .map_err(|error| settings_bad(line(error.span()), "the file is not TOML"))?;
        let mut notes = Vec::new();
        for (key, item) in document.iter() {
            if key != "descriptions" {
                notes.push(settings_key_unknown(line(item.span()), key));
            }
        }
        let mut settings = Settings::default();
        let Some(item) = document.get("descriptions") else {
            return Ok((settings, notes));
        };
        let Some(table) = item.as_table_like() else {
            return Err(settings_bad(
                line(item.span()),
                "descriptions must be a table",
            ));
        };
        let mut old = false;
        for (key, item) in table.iter() {
            let at = line(item.span());
            if key == "required" {
                settings.required = item
                    .as_bool()
                    .ok_or_else(|| settings_bad(at, "required must be true or false"))?;
            } else if !OLD.contains(&key) {
                notes.push(settings_key_unknown(at, &format!("descriptions.{key}")));
            } else if !old {
                // One note for the two keys.
                old = true;
                notes.push(settings_key_old(at, key));
            }
        }
        Ok((settings, notes))
    }

    /// The settings of the working folder, with a note on standard error
    /// for each key of `load`.
    ///
    /// # Errors
    ///
    /// `settings-bad`.
    pub fn load_noted(root: &Path, output: &mut Output) -> Result<Settings, ErrorMessage> {
        let (settings, notes) = Settings::load(root)?;
        for note in notes {
            output.note(note);
        }
        Ok(settings)
    }
}
