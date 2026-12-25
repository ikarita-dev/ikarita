//! Which items of a full frame the view Change shows (33a): a changed folder or file that `+N more` hides takes the place of one with no change.

use std::collections::HashSet;

use ikarita_model::StableName;

use super::Row;
use crate::change::PartChange;

/// What `+N more` stands for: the items of a frame that the picture does
/// not draw, and in the view Change how many of them have a change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct More {
    pub count: usize,
    pub changed: usize,
}

impl More {
    /// The text of the last row of the frame.
    pub(crate) fn text(self) -> String {
        match self.changed {
            0 => format!("+{} more", self.count),
            changed => format!("+{} more, {changed} changed", self.count),
        }
    }
}

/// The parts with a mark of the change view, and the changed files of the
/// folders of files.
pub(crate) struct Changed<'a> {
    parts: HashSet<&'a StableName>,
    files: HashSet<&'a str>,
}

impl<'a> Changed<'a> {
    pub(crate) fn of(changes: &'a [PartChange]) -> Self {
        Self::with(changes, &[])
    }

    /// The same with the changed files that can be in no part.
    pub(crate) fn with(changes: &'a [PartChange], other: &[&'a str]) -> Self {
        let marked = changes.iter().filter(|part| part.mark().is_some());
        let files = changes.iter().flat_map(|part| &part.files);
        Changed {
            parts: marked.map(|part| &part.part).collect(),
            files: files
                .map(String::as_str)
                .chain(other.iter().copied())
                .collect(),
        }
    }

    pub(crate) fn part(&self, name: &StableName) -> bool {
        self.parts.contains(name)
    }

    /// The same for a row: a file, or a folder with a final `/`.
    pub(crate) fn path(&self, path: &str) -> bool {
        self.files.contains(path)
            || (path.ends_with('/') && self.files.iter().any(|file| file.starts_with(path)))
    }
}

/// One item or one row that can be under `+N more`.
#[derive(Clone, Copy)]
pub(crate) struct Choice {
    /// True when it stays before the others: it calls a service, or it has
    /// a note.
    pub first: bool,
    pub changed: bool,
}

/// Which ones the frame shows, with room for `room`, and how many changed
/// ones it hides. `order` is the order in which they get the room. A hidden
/// changed one takes the place of the last shown one with no change, so no
/// other box moves.
pub(crate) fn choose(all: &[Choice], order: &[usize], room: usize) -> (HashSet<usize>, usize) {
    let (shown, hidden) = order.split_at(room.min(order.len()));
    let mut shown: HashSet<usize> = shown.iter().copied().collect();
    let mut leaves: Vec<usize> = order
        .iter()
        .rev()
        .copied()
        .filter(|at| shown.contains(at) && !all[*at].changed)
        .collect();
    leaves.sort_by_key(|at| all[*at].first);
    let mut leaves = leaves.into_iter();
    let mut left = 0;
    for at in hidden.iter().filter(|at| all[**at].changed) {
        if let Some(leaves) = leaves.next() {
            shown.remove(&leaves);
            shown.insert(*at);
        } else {
            left += 1;
        }
    }
    (shown, left)
}

/// Keeps the rows of a folder that the picture has room for.
pub(crate) fn choose_rows(rows: &mut Vec<Row>, folder: &str, changed: Option<&Changed>) -> More {
    const MOST: usize = 12;
    if rows.len() <= MOST {
        return More::default();
    }
    let choices: Vec<Choice> = rows
        .iter()
        .map(|row| Choice {
            first: false,
            changed: changed.is_some_and(|all| all.path(&format!("{folder}/{}", row.name))),
        })
        .collect();
    let order: Vec<usize> = (0..rows.len()).collect();
    let (shown, left) = choose(&choices, &order, MOST - 1);
    let count = rows.len() - shown.len();
    let mut at = 0..;
    rows.retain(|_| at.next().is_some_and(|at| shown.contains(&at)));
    More {
        count,
        changed: left,
    }
}
