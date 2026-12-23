//! The settings file `<name>.toml` at the root of git (23a, D346): the
//! first settings file of the tool. Its one table `[descriptions]` holds
//! the description template (`doc`, `plain`, `custom` or `file`) and, for
//! `custom`, the text of the template (D353). The tool never needs the
//! file; it reads it with the lines of its values, and writes only the
//! keys of `[descriptions]`, so each other line and comment stays.

mod custom;
#[cfg(test)]
mod tests;

use std::fs;
use std::io;
use std::path::Path;

use ikarita_model::{NAME, Tree};
use ikarita_reader_js::Custom;
use serde::Serialize;
use toml_edit::{Document, DocumentMut, Item, Table, Value};

use crate::errors::ErrorMessage;
use crate::messages::{Notice, settings_bad, settings_file, settings_key_unknown};
use crate::output::Output;
use crate::setup::safe_write::replace_in;

pub use custom::custom_rule;

/// The keys of `[descriptions]` that this version knows.
const KEYS: [&str; 2] = ["template", "custom"];

/// A description template (D352), or the description file (29b, D518).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Template {
    Doc,
    Plain,
    Custom,
    File,
}

impl Template {
    /// The template of its name in the file.
    #[must_use]
    pub fn of(name: &str) -> Option<Self> {
        match name {
            "doc" => Some(Template::Doc),
            "plain" => Some(Template::Plain),
            "custom" => Some(Template::Custom),
            "file" => Some(Template::File),
            _ => None,
        }
    }

    /// Its name in the file.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Template::Doc => "doc",
            Template::Plain => "plain",
            Template::Custom => "custom",
            Template::File => "file",
        }
    }

    /// Its name for a person: `Doc comment`, `Plain comment`, `Custom`,
    /// `Description file`.
    #[must_use]
    pub fn title(self) -> &'static str {
        match self {
            Template::Doc => "Doc comment",
            Template::Plain => "Plain comment",
            Template::Custom => "Custom",
            Template::File => "Description file",
        }
    }
}

/// The settings of a repository. With no file, there is no template.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub template: Option<Template>,
    /// The text of the custom template, only with the template `custom`.
    pub custom: Option<String>,
}

impl Settings {
    /// The settings of the file at the root, with a note for each key
    /// that this version does not know. No file: no template.
    ///
    /// # Errors
    ///
    /// `settings-bad` when the file cannot be read or breaks a rule.
    pub fn load(root: &Path) -> Result<(Settings, Vec<Notice>), ErrorMessage> {
        match fs::read(root.join(settings_file())) {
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

    /// The settings of a text, with the notes of the unknown keys.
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
        let Some(item) = document.get("descriptions") else {
            return Ok((Settings::default(), notes));
        };
        let Some(table) = item.as_table_like() else {
            return Err(settings_bad(
                line(item.span()),
                "descriptions must be a table",
            ));
        };
        for (key, item) in table.iter() {
            if !KEYS.contains(&key) {
                notes.push(settings_key_unknown(
                    line(item.span()),
                    &format!("descriptions.{key}"),
                ));
            }
        }
        let text_of = |key: &str| -> Result<Option<(String, Option<usize>)>, ErrorMessage> {
            match table.get(key) {
                None => Ok(None),
                Some(item) => match item.as_str() {
                    Some(value) => Ok(Some((value.to_owned(), line(item.span())))),
                    None => Err(settings_bad(
                        line(item.span()),
                        &format!("{key} must be a text"),
                    )),
                },
            }
        };
        let custom = text_of("custom")?;
        let Some((name, at)) = text_of("template")? else {
            return Ok((Settings::default(), notes));
        };
        let template = Template::of(&name).ok_or_else(|| {
            settings_bad(
                at,
                &format!("template must be doc, plain, custom or file, not '{name}'"),
            )
        })?;
        if template != Template::Custom {
            return Ok((
                Settings {
                    template: Some(template),
                    custom: None,
                },
                notes,
            ));
        }
        let Some((custom, at)) = custom else {
            return Err(settings_bad(
                at,
                "the template custom needs the key custom with its text",
            ));
        };
        let custom = custom.strip_suffix('\n').unwrap_or(&custom).to_owned();
        custom_rule(&custom).map_err(|rule| settings_bad(at, &format!("custom: {rule}")))?;
        Ok((
            Settings {
                template: Some(template),
                custom: Some(custom),
            },
            notes,
        ))
    }

    /// The settings of the working folder, with a note on standard error
    /// for each unknown key.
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

    /// The custom template as the reader of JavaScript and TypeScript
    /// needs it, with the template `custom`.
    #[must_use]
    pub fn reader_custom(&self) -> Option<Custom> {
        self.custom.as_deref().and_then(Custom::new)
    }
}

/// The custom template of the settings file of a tree (the working
/// folder, the index or a commit), for the reader: a tree whose file is
/// missing or bad has none. The command checks the file of the working
/// folder before it makes a map (`Settings::load`).
#[must_use]
pub fn custom_of_tree(tree: &Tree) -> Option<Custom> {
    let name = settings_file();
    tree.files.binary_search(&name).ok()?;
    let text = fs::read_to_string(tree.root.join(&name)).ok()?;
    Settings::parse(&text).ok()?.0.reader_custom()
}

/// The text of the file with the template written: the keys of
/// `[descriptions]` change, each other line stays. A new file gets one
/// comment line.
///
/// # Errors
///
/// `settings-bad` when the old text is not TOML, its `descriptions` is
/// not a table, or the custom text breaks a rule.
pub fn edited(
    old: Option<&str>,
    template: Template,
    custom: Option<&str>,
) -> Result<String, ErrorMessage> {
    let new = format!("# Settings of {NAME} for this repository.\n[descriptions]\n");
    let old = old.unwrap_or(&new);
    let mut document: DocumentMut = old
        .parse()
        .map_err(|_| settings_bad(None, "the file is not TOML"))?;
    let item = document
        .entry("descriptions")
        .or_insert(Item::Table(Table::new()));
    let Some(table) = item.as_table_like_mut() else {
        return Err(settings_bad(None, "descriptions must be a table"));
    };
    set(table, "template", Value::from(template.name()));
    match (template, custom) {
        (Template::Custom, Some(text)) => {
            custom_rule(text).map_err(|rule| settings_bad(None, &format!("custom: {rule}")))?;
            set(table, "custom", multi_line(text));
        }
        (Template::Custom, None) => {
            return Err(settings_bad(None, "the template custom needs its text"));
        }
        _ => {
            table.remove("custom");
        }
    }
    Ok(document.to_string())
}

/// Sets the value of a key; a value that is there keeps its comments.
fn set(table: &mut dyn toml_edit::TableLike, key: &str, mut value: Value) {
    match table.get_mut(key).and_then(Item::as_value_mut) {
        Some(old) => {
            *value.decor_mut() = old.decor().clone();
            *old = value;
        }
        None => {
            table.insert(key, Item::Value(value));
        }
    }
}

/// A TOML multi-line literal string of the text, so that the file shows
/// the template as it is; a basic string when the text cannot be one.
fn multi_line(text: &str) -> Value {
    let literal = !text.contains("'''") && !text.chars().any(|c| c.is_control() && c != '\n');
    literal
        .then(|| format!("'''\n{text}\n'''").parse::<Value>().ok())
        .flatten()
        .unwrap_or_else(|| Value::from(text))
}

/// Writes the template to the file at the root: a temporary file in the
/// root, renamed over the old file (23b, "Safety", rule 6). Gives true
/// when the file changed.
///
/// # Errors
///
/// `settings-bad` (see `edited`), or `write-failed`.
pub fn write(root: &Path, template: Template, custom: Option<&str>) -> Result<bool, ErrorMessage> {
    let path = root.join(settings_file());
    let old = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(settings_bad(None, &format!("cannot read it: {error}"))),
    };
    let new = edited(old.as_deref(), template, custom)?;
    if old.as_deref() == Some(new.as_str()) {
        return Ok(false);
    }
    if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_symlink()) {
        return Err(settings_bad(
            None,
            "it is a symbolic link; the tool does not write through it",
        ));
    }
    replace_in(root, &path, new.as_bytes(), 0o644)
        .map_err(|error| crate::messages::write_failed(&settings_file(), &error))?;
    Ok(true)
}
