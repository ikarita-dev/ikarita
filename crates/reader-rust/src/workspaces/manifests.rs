//! The `Cargo.toml` files of the tree, each one parsed one time (04a, "The
//! manifests"): the reader reads them itself, and never runs `cargo`.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use toml_edit::{Document, Item, TableLike};

use super::join;
use crate::manifest::line_of;

/// A `Cargo.toml` that can be read.
#[derive(Debug)]
pub(crate) struct Manifest {
    text: String,
    document: Document<String>,
}

/// Why a `Cargo.toml` gives no package and no workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Refused {
    /// The file is not in the list of files, or is not UTF-8.
    NoText,
    /// The file is a template of a tool that makes projects.
    Template,
    /// The file is broken: the line, if it is known, and the reason.
    Broken(Option<u32>, String),
}

type Loaded = Result<Rc<Manifest>, Refused>;

/// The manifests of a run.
pub(crate) struct Manifests<'a> {
    read: &'a dyn Fn(&str) -> Option<String>,
    parsed: RefCell<BTreeMap<String, Loaded>>,
}

impl<'a> Manifests<'a> {
    pub(crate) fn new(read: &'a dyn Fn(&str) -> Option<String>) -> Self {
        Manifests {
            read,
            parsed: RefCell::default(),
        }
    }

    /// The `Cargo.toml` of a folder of the tree.
    pub(crate) fn of(&self, folder: &str) -> Loaded {
        if let Some(known) = self.parsed.borrow().get(folder) {
            return known.clone();
        }
        let text = (self.read)(&join(folder, "Cargo.toml"));
        let made = text.ok_or(Refused::NoText).and_then(parse).map(Rc::new);
        self.parsed
            .borrow_mut()
            .insert(folder.to_owned(), made.clone());
        made
    }
}

fn parse(text: String) -> Result<Manifest, Refused> {
    let refused = |line: Option<u32>, reason: &str| {
        // A conflict mark of git is no template, also in a template.
        let conflict = text.lines().any(|line| line.starts_with("<<<<<<< "));
        if text.contains("{{") && !conflict {
            Refused::Template
        } else {
            Refused::Broken(line, reason.to_owned())
        }
    };
    let document = match Document::parse(text.clone()) {
        Ok(document) => document,
        Err(error) => {
            let line = error.span().map(|span| line_of(&text, &span, false));
            let reason = error.message().lines().next().unwrap_or_default();
            return Err(refused(line, reason));
        }
    };
    let table = document.as_table();
    let package = ["package", "project"]
        .iter()
        .find_map(|name| table.get_key_value(name));
    match package {
        None if table.contains_key("workspace") => {}
        None => {
            return Err(refused(
                None,
                "it has no table [package] and no table [workspace]",
            ));
        }
        Some((key, package)) => {
            let line = key.span().map(|span| line_of(&text, &span, false));
            let name = package.as_table_like().and_then(|table| table.get("name"));
            let Some(name) = name else {
                return Err(refused(line, "the package has no name"));
            };
            if !name.as_str().is_some_and(is_package_name) {
                let line = name.span().map(|span| line_of(&text, &span, false));
                return Err(refused(line, "the name of the package is not valid"));
            }
        }
    }
    Ok(Manifest { text, document })
}

/// The letters that `cargo` accepts in the name of a package.
fn is_package_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_alphabetic() || first == '_')
        && name
            .chars()
            .all(|letter| letter.is_alphanumeric() || letter == '-' || letter == '_')
}

impl Manifest {
    /// The table at the path of names.
    pub(crate) fn table(&self, path: &[&str]) -> Option<&dyn TableLike> {
        let mut table: &dyn TableLike = self.document.as_table();
        for name in path {
            table = table.get(name)?.as_table_like()?;
        }
        Some(table)
    }

    /// The table of the package; `[project]` is its first name.
    pub(crate) fn package(&self) -> Option<&dyn TableLike> {
        self.table(&["package"])
            .or_else(|| self.table(&["project"]))
    }

    pub(crate) fn workspace(&self) -> Option<&dyn TableLike> {
        self.table(&["workspace"])
    }

    /// The top of the file, for the tables of targets and dependencies.
    pub(crate) fn top(&self) -> &dyn TableLike {
        self.document.as_table()
    }

    /// The line of a value or a table of this file.
    pub(crate) fn line(&self, span: Option<std::ops::Range<usize>>) -> Option<u32> {
        span.map(|span| line_of(&self.text, &span, false))
    }
}

/// The value of the first key that the table has: many keys have an old
/// name with `_`.
pub(crate) fn either<'t>(table: &'t dyn TableLike, keys: &[&str]) -> Option<&'t Item> {
    keys.iter().find_map(|key| table.get(key))
}

/// The texts of an array, each one with its place in the file.
pub(crate) fn texts(item: Option<&Item>) -> Vec<(String, Option<std::ops::Range<usize>>)> {
    item.and_then(Item::as_array)
        .into_iter()
        .flatten()
        .filter_map(|value| Some((value.as_str()?.to_owned(), value.span())))
        .collect()
}

/// The tables of `[[bin]]`, also in the form `bin = [{ … }]`.
pub(crate) fn tables(item: Option<&Item>) -> Vec<&dyn TableLike> {
    let Some(item) = item else {
        return Vec::new();
    };
    if let Some(list) = item.as_array_of_tables() {
        return list.iter().map(|table| table as &dyn TableLike).collect();
    }
    item.as_array()
        .into_iter()
        .flatten()
        .filter_map(|value| Some(value.as_inline_table()? as &dyn TableLike))
        .collect()
}
