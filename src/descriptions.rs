//! The rule of the descriptions (10b, 11a, D341 to D343): the parts that
//! a change touches and that have no description in the code. The hook
//! and `map` print them, and `check --base` fails on them.
//!
//! A part counts only when it can carry a description in the code: a
//! code part (an App or a part inside an App) that is not a folder. The
//! rule of "a part that the change touches" is in `touches`.
//!
//! Before a description template (D354), the hook and `check` only count
//! the parts and name `<name> template`; after it, each line names the
//! file of a part.

mod rules;
#[cfg(test)]
mod tests;

use std::path::Path;

use ikarita_git::{Git, GitError, Side};
use ikarita_model::{Map, NAME, Part};
use ikarita_reader_js::JS_FOLDER;
use serde::Serialize;

use crate::history::ages::hunks::{Mapped, map_range, parse_hunks};
use crate::messages::Notice;
use crate::output::Output;
use crate::repository::Repository;
use crate::settings::Template;
use crate::shown::shown;

pub use rules::{component_top, file_rule, rule_of};

/// The most parts that the hook and `map` print one by one; a last line
/// counts the others.
pub const SHOWN: usize = 20;

/// One part that the change touches and that has no description.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Missing {
    /// The word of the part, for example `module`.
    pub word: String,
    pub label: String,
    /// The place of the part in the code.
    pub path: String,
    pub line: Option<u32>,
    /// Where and how to write its description, in one short sentence.
    pub rule: String,
}

impl Missing {
    /// The text of the part on one line: its place and its rule.
    #[must_use]
    pub fn line_text(&self) -> String {
        let place = match self.line {
            Some(line) => format!("{}:{line}", self.path),
            None => self.path.clone(),
        };
        shown(&format!("{place}. {}", self.rule))
    }
}

/// A change: from the commit `base` (none before the first commit) to
/// the working folder or to the index, and the paths that it touches.
pub struct Change<'g> {
    git: &'g Git,
    top: &'g Path,
    base: Option<String>,
    side: Side,
    paths: Vec<String>,
}

impl<'g> Change<'g> {
    /// The change from the commit `base` to the side.
    ///
    /// # Errors
    ///
    /// The error of a call of git.
    pub fn new(
        git: &'g Git,
        top: &'g Path,
        base: Option<String>,
        side: Side,
    ) -> Result<Self, GitError> {
        let paths = git.changed_paths(top, base.as_deref(), side)?;
        Ok(Change {
            git,
            top,
            base,
            side,
            paths,
        })
    }

    /// The change since `HEAD` (no commit yet: each file is new).
    ///
    /// # Errors
    ///
    /// The error of a call of git.
    pub fn since_head(git: &'g Git, top: &'g Path, side: Side) -> Result<Self, GitError> {
        let head = git.commit_of(top, "HEAD")?;
        Change::new(git, top, head, side)
    }

    fn has(&self, path: &str) -> bool {
        self.paths
            .binary_search_by(|known| known.as_str().cmp(path))
            .is_ok()
    }

    /// True when the change touches the lines of a module written inside
    /// a file: its file is new, or a hunk changes a line of its span.
    fn touches_lines(&self, path: &str, first: u32, last: u32) -> Result<bool, GitError> {
        if !self.has(path) {
            return Ok(false);
        }
        let Some(base) = &self.base else {
            return Ok(true);
        };
        if self
            .git
            .revision(self.top, &format!("{base}:{path}"))?
            .is_none()
        {
            return Ok(true);
        }
        let diff = self.git.file_hunks(self.top, base, self.side, path)?;
        Ok(map_range(&parse_hunks(&diff), first, last) == Some(Mapped::Changed))
    }

    /// True when the change touches the part (D342): the file of its
    /// place changed or is new; for a crate, also its `Cargo.toml`; for a
    /// Go package, any of its Go files; for a module written inside a
    /// file, only a change of its lines.
    fn touches(&self, part: &Part) -> Result<bool, GitError> {
        if let Some(span) = &part.span {
            return self.touches_lines(&span.path, span.first_line, span.last_line);
        }
        let named = |name: &str| {
            part.files
                .iter()
                .any(|file| file.rsplit('/').next() == Some(name) && self.has(file))
        };
        Ok(match part.kind.as_str() {
            "crate" => self.has(&part.code.path) || named("Cargo.toml"),
            "go-package" => part
                .files
                .iter()
                .any(|file| file.ends_with(".go") && self.has(file)),
            _ => self.has(&part.code.path),
        })
    }
}

/// True when a part can carry a description in the code: a code part
/// that is not a folder (D342, D503). The other parts (outside services,
/// databases, jobs, web addresses) are described by their facts.
#[must_use]
pub fn can_have_description(part: &Part) -> bool {
    part.needs_description() && part.kind.as_str() != JS_FOLDER.value
}

/// The parts of the map that the change touches and that have no
/// description, in the order of the map.
///
/// # Errors
///
/// The error of a call of git.
pub fn missing(
    map: &Map,
    change: &Change,
    template: Option<Template>,
) -> Result<Vec<Missing>, GitError> {
    let mut found = Vec::new();
    for part in &map.parts {
        if part.description.is_some() || !can_have_description(part) {
            continue;
        }
        if change.touches(part)? {
            found.push(Missing {
                word: part.word.clone(),
                label: part.label.clone(),
                path: part.code.path.clone(),
                line: part.code.line,
                rule: if template == Some(Template::File) {
                    file_rule(map, part)
                } else {
                    rule_of(part, component_top(change.top, part))
                },
            });
        }
    }
    Ok(found)
}

/// The notes of the parts that the change since `HEAD` touches and that
/// have no description: for `map` (the working folder) and the hook
/// `pre-commit` (the index of the commit). This is only a help: when git
/// fails, nothing is printed.
pub fn note_since_head(
    repository: &Repository,
    map: &Map,
    (side, template): (Side, Option<Template>),
    output: &mut Output,
) {
    let found = Change::since_head(repository.git(), &repository.root, side)
        .and_then(|change| missing(map, &change, template));
    if let Ok(found) = found {
        print_notes(output, &found, template);
    }
}

/// The notes of the hook and of `map` (D341, D354). Before a template:
/// one line that counts the parts and names `<name> template`. After
/// it: one line for each part, at most `SHOWN`, then one line for the
/// others.
pub fn print_notes(output: &mut Output, missing: &[Missing], template: Option<Template>) {
    if missing.is_empty() {
        return;
    }
    if template.is_none() {
        output.note(Notice {
            code: "no-description-total",
            message: count_and_command(missing.len()),
        });
        return;
    }
    for part in missing.iter().take(SHOWN) {
        output.note(Notice {
            code: "no-description",
            message: format!("no description: {}", part.line_text()),
        });
    }
    if missing.len() > SHOWN {
        output.note(Notice {
            code: "no-description",
            message: more_parts(missing.len() - SHOWN),
        });
    }
}

/// The last line of the notes after a template, for the parts after
/// the first `SHOWN`: `1 more part` or `<n> more parts`.
#[must_use]
pub fn more_parts(count: usize) -> String {
    let parts = if count == 1 { "part" } else { "parts" };
    format!("no description: {count} more {parts}; see \"Descriptions\" in docs/{NAME}/README.md.")
}

/// The line before a template (D354): `1 changed part has no
/// description. To let agents write it, run: <name> template`.
#[must_use]
pub fn count_and_command(count: usize) -> String {
    let them = if count == 1 { "it" } else { "them" };
    format!(
        "{} no description. To let agents write {them}, run: {NAME} template",
        parts_have(count)
    )
}

/// `1 changed part has` or `<n> changed parts have`: the start of a
/// sentence.
#[must_use]
pub fn parts_have(count: usize) -> String {
    if count == 1 {
        "1 changed part has".to_owned()
    } else {
        format!("{count} changed parts have")
    }
}
