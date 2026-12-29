//! Where a statement makes a table and what its author wrote about it (36b).

use super::Schema;
use super::keys::Keys;
use crate::{Place, TableColumns, TableMade, TableWords};

/// One statement that makes a table.
#[derive(Clone, Debug)]
pub(super) struct Making {
    pub name: String,
    pub place: Place,
    /// The comment directly above it.
    pub above: Option<String>,
}

/// A table of the schema: its name as the code writes it, the statements
/// that can make it, and its comment in the database.
#[derive(Clone, Debug, Default)]
pub(super) struct Own {
    pub name: String,
    pub makings: Vec<Making>,
    pub comment: Option<(String, Place)>,
    /// The docstring of the class that makes it.
    pub in_class: Option<(String, Place)>,
    /// None for a table that no SQL text makes.
    pub columns: Option<TableColumns>,
    pub keys: Keys,
}

impl Own {
    pub(super) fn made(&self) -> TableMade {
        let in_database = self
            .comment
            .as_ref()
            .map(|(text, place)| (text, place, true));
        let above = self.makings.iter().find_map(|own| {
            let text = own.above.as_ref()?;
            Some((text, &own.place, false))
        });
        TableMade {
            table: self.name.clone(),
            columns: self.columns.clone(),
            relations: None,
            places: self.makings.iter().map(|own| own.place.clone()).collect(),
            was: self
                .makings
                .first()
                .map(|own| &own.name)
                .filter(|own| !own.eq_ignore_ascii_case(&self.name))
                .cloned(),
            words: in_database
                .or(above)
                .map(|(text, place, in_database)| TableWords {
                    text: text.clone(),
                    place: place.clone(),
                    in_database,
                    in_class: false,
                })
                .or_else(|| {
                    let (text, place) = self.in_class.clone()?;
                    Some(TableWords {
                        text,
                        place,
                        in_database: false,
                        in_class: true,
                    })
                }),
        }
    }
}

/// The tables that code makes with no text of SQL, for example a migration
/// of a framework.
impl Schema {
    /// A statement makes the table; `above` is the comment above it.
    pub fn make(&mut self, name: &str, place: Place, above: Option<String>) {
        let own = Own {
            makings: vec![Making {
                name: name.to_owned(),
                place,
                above,
            }],
            ..Own::default()
        };
        self.add(Some(name), own);
    }

    pub fn drop(&mut self, name: &str) {
        self.remove(Some(name));
    }

    /// The statement that made it stays.
    pub fn rename(&mut self, name: &str, to: &str) {
        let own = self.remove(Some(name)).unwrap_or_default();
        self.add(Some(to), own);
    }

    /// The comment of the table in the database.
    pub fn comment(&mut self, name: &str, text: &str, place: Place) {
        if let Some(own) = self.tables.get_mut(&name.to_ascii_lowercase()) {
            own.comment = Some((text.to_owned(), place));
        }
    }

    /// The docstring of the class that makes the table: a comment in SQL wins.
    pub fn class_words(&mut self, name: &str, text: &str, place: Place) {
        if let Some(own) = self.tables.get_mut(&name.to_ascii_lowercase()) {
            own.in_class = Some((text.to_owned(), place));
        }
    }

    /// Where the code makes the table; none for a table with no known place.
    #[must_use]
    pub fn made(&self, name: &str) -> Option<TableMade> {
        let own = self.tables.get(&name.to_ascii_lowercase())?;
        (!own.makings.is_empty()).then(|| TableMade {
            relations: self.relations(own),
            ..own.made()
        })
    }

    /// The same for each table.
    #[must_use]
    pub fn all_made(&self) -> Vec<TableMade> {
        self.tables
            .keys()
            .filter_map(|name| self.made(name))
            .collect()
    }
}

/// The lines that a tool writes or reads: they say nothing about the table.
const OF_TOOLS: [&str; 8] = [
    "+goose",
    "+migrate",
    "migrate:",
    "add migration script here",
    "add up migration script here",
    "your sql goes here",
    "name:",
    "sqlfluff",
];

/// The comment directly above the statement at `start`: with no empty line
/// between them. None for code in a comment.
#[must_use]
pub fn comment_above(text: &str, start: usize) -> Option<String> {
    let before = text.get(..start)?;
    let line = before.rfind('\n').map_or(0, |at| at + 1);
    if !before[line..].trim().is_empty() {
        return None;
    }
    let mut found: Vec<&str> = Vec::new();
    let mut in_block = false;
    for line in before[..line].lines().rev() {
        let line = line.trim();
        let own = if in_block || line.ends_with("*/") {
            in_block = !line.starts_with("/*");
            let line = line.trim_end_matches("*/").trim_start_matches("/*");
            line.trim_matches(['*', ' ', '\t'])
        } else if let Some(own) = ["--", "//", "#"]
            .iter()
            .find_map(|own| line.strip_prefix(own))
        {
            own.trim_matches(['-', '/', '#', ' ', '\t'])
        } else {
            break;
        };
        found.push(own);
    }
    found.reverse();
    let is_of_tool = |line: &str| {
        let line = line.to_ascii_lowercase();
        // A tool that joins files writes the name of each one.
        let is_file = line.ends_with(".sql") && !line.contains(' ');
        is_file || OF_TOOLS.iter().any(|own| line.starts_with(own))
    };
    let words = found
        .iter()
        .filter(|line| line.contains(char::is_alphanumeric) && !is_of_tool(line));
    let words: Vec<&str> = words.copied().collect();
    let is_code = words.iter().any(|line| line.ends_with([';', ',', '(']));
    // One word is a label, and says nothing.
    let is_label = !words.iter().any(|line| line.contains(char::is_whitespace));
    (!is_label && !is_code && !in_block).then(|| words.join("\n"))
}

/// The text between the quotes at `start`; two quotes in it are one.
pub(super) fn quoted(text: &str, start: usize) -> Option<String> {
    let mut rest = text.get(start..)?.strip_prefix('\'')?;
    let mut found = String::new();
    loop {
        let (own, after) = rest.split_once('\'')?;
        found.push_str(own);
        rest = match after.strip_prefix('\'') {
            Some(after) => after,
            None => return Some(found.trim().to_owned()).filter(|own| !own.is_empty()),
        };
        found.push('\'');
    }
}
