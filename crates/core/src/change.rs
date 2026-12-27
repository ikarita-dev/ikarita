//! The change between the compared map and now (07c, D44, D50, D51, D53,
//! D99): the change of each part, of its entry points and pages, the
//! marks and lines of each level, and the counts. The tool calculates all
//! of it; the page only shows it (D91).

mod comparable;
mod folders;
mod level;
mod parts;

use std::collections::HashMap;

use ikarita_model::{EntryPoint, Map, Page, Part, StableName};

use crate::build::CoreMap;
use crate::flow::{Flow, with_flows};
use crate::levels::{Folders, Level, folders, levels_with, with_beside};
use crate::request::{Changed, with_data, with_repository};

pub use comparable::comparable;
pub(crate) use comparable::only_unread;
pub use folders::FolderChange;

/// The change of a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PartChangeKind {
    New,
    Changed,
    Removed,
}

impl PartChangeKind {
    /// The machine value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            PartChangeKind::New => "new",
            PartChangeKind::Changed => "changed",
            PartChangeKind::Removed => "removed",
        }
    }
}

/// The change of an entry point, a page or a line: new or removed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NewOrRemoved {
    New,
    Removed,
}

impl NewOrRemoved {
    /// The machine value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            NewOrRemoved::New => "new",
            NewOrRemoved::Removed => "removed",
        }
    }
}

/// The mark of a box in the change view (07c, D44, D51, D99).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mark {
    New,
    Changed,
    Removed,
    MayBeAffected,
}

impl Mark {
    /// The machine value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Mark::New => "new",
            Mark::Changed => "changed",
            Mark::Removed => "removed",
            Mark::MayBeAffected => "may-be-affected",
        }
    }
}

/// The change data that the page and a snapshot get (07c).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// Each part of now or of before with a change, a `changedInside` or
    /// a `descriptionNotUpdated`, by part.
    pub parts: Vec<PartChange>,
    /// The `Part` of before of each removed part, by name.
    pub removed_parts: Vec<Part>,
    /// One item for each level of the page, in the order of the levels.
    pub levels: Vec<LevelChange>,
    /// The inside counts of each folder with a mark, by folder (20a).
    pub folders: Vec<FolderChange>,
}

/// The change of one part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartChange {
    pub part: StableName,
    pub change: Option<PartChangeKind>,
    pub changed_inside: bool,
    pub description_not_updated: bool,
    pub entry_points: Vec<ItemChange<EntryPoint>>,
    pub pages: Vec<ItemChange<Page>>,
    /// The new, changed and removed files of a changed folder part (28a,
    /// D507), in byte order; empty for each other part.
    pub files: Vec<String>,
}

impl PartChange {
    /// The change mark of the part (07c, "The mark of a part").
    #[must_use]
    pub fn mark(&self) -> Option<Mark> {
        match (self.change, self.changed_inside) {
            (Some(PartChangeKind::New), _) => Some(Mark::New),
            (Some(PartChangeKind::Removed), _) => Some(Mark::Removed),
            (Some(PartChangeKind::Changed), _) | (None, true) => Some(Mark::Changed),
            (None, false) => None,
        }
    }
}

/// One new or removed entry point or page, with its fields of now (new)
/// or of before (removed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemChange<T> {
    pub item: T,
    pub change: NewOrRemoved,
}

/// The marks of one level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelChange {
    pub open: Option<StableName>,
    /// Each box of the level with a mark, by part.
    pub boxes: Vec<BoxMark>,
    /// Each line with a change, by `from`, then `to`.
    pub lines: Vec<LineChange>,
    pub counts: Counts,
}

/// The mark of one box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoxMark {
    pub part: StableName,
    pub mark: Mark,
}

/// The change of one line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineChange {
    pub from: StableName,
    pub to: StableName,
    pub change: NewOrRemoved,
}

/// The number of boxes of a level for each mark (07c, D99).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub new: usize,
    pub changed: usize,
    pub removed: usize,
    pub may_be_affected: usize,
}

/// The change data of now against before (07c), for the levels of the
/// map data with no folder.
#[must_use]
pub fn change(now: &CoreMap, before: &CoreMap) -> Change {
    change_with(now, before, None)
}

/// The change data of now against before for the levels of the page, with
/// the folders of now (20a, "The change view", D254).
#[must_use]
pub fn page_change(now: &CoreMap, before: &CoreMap) -> Change {
    let folders = folders(&now.map);
    change_with(now, before, Some(&folders))
}

/// The levels of the page (20a) for all its views: a level whose full
/// frame hides something that changed has its own picture for the view
/// Change (33a). `files` are the paths of the changed files: a file of a
/// frame can be in no part (33c).
#[must_use]
pub fn view_levels(now: &CoreMap, before: Option<&CoreMap>, files: &[&str]) -> Vec<Level> {
    let folders = folders(&now.map);
    let changes = before.map(|before| parts::part_changes(now, before).0);
    let changed = changes
        .as_deref()
        .map(|changes| Changed::with(changes, files));
    let before = before.map(|before| &before.map);
    let levels = levels_with(
        &now.map,
        before,
        Some(&folders),
        changed.as_ref(),
        &now.flows,
        &now.work,
    );
    with_data(
        with_repository(
            with_beside(
                with_flows(levels, now, before, changed.as_ref()),
                now,
                before,
                changed.as_ref(),
            ),
            now,
            before,
            changed.as_ref(),
        ),
        &now.map,
        &now.tables,
    )
}

/// The levels of the page with no view Change: `page_levels`, with the
/// picture of each App whose reader follows its requests (33c).
#[must_use]
pub fn made_levels(now: &CoreMap, compared: Option<&Map>) -> Vec<Level> {
    let folders = folders(&now.map);
    let levels = levels_with(
        &now.map,
        compared,
        Some(&folders),
        None,
        &now.flows,
        &now.work,
    );
    with_data(
        with_repository(
            with_beside(with_flows(levels, now, compared, None), now, compared, None),
            now,
            compared,
            None,
        ),
        &now.map,
        &now.tables,
    )
}

fn change_with(now: &CoreMap, before: &CoreMap, folders: Option<&Folders>) -> Change {
    let (parts, removed_parts) = parts::part_changes(now, before);
    let mut marks: HashMap<&StableName, Mark> = parts
        .iter()
        .filter_map(|part| Some((&part.part, part.mark()?)))
        .collect();
    let folder_marks = folders
        .map(|folders| folders::folder_marks(folders, &now.map, &before.map, &marks))
        .unwrap_or_default();
    for (mark, counts) in &folder_marks {
        marks.insert(&counts.folder, *mark);
    }
    let stores = level::Stores::new(&now.map, &before.map);
    let before_lines = level::lines_by_open(&levels_with(
        &before.map,
        None,
        folders,
        None,
        &[],
        &before.work,
    ));
    let changed = Changed::of(&parts);
    let flows: &[Flow] = if folders.is_some() { &now.flows } else { &[] };
    let mut levels = levels_with(
        &now.map,
        Some(&before.map),
        folders,
        Some(&changed),
        flows,
        &now.work,
    );
    // The committed map keeps one picture for each part (33b).
    if folders.is_some() {
        levels = with_flows(levels, now, Some(&before.map), Some(&changed));
        levels = with_beside(levels, now, Some(&before.map), Some(&changed));
        levels = with_repository(levels, now, Some(&before.map), Some(&changed));
    }
    let levels = levels
        .iter()
        .map(|item| item.in_change.as_deref().unwrap_or(item))
        .map(|item| level::level_change(item, &marks, &stores, &before_lines))
        .collect();
    Change {
        parts,
        removed_parts,
        levels,
        folders: folder_marks.into_iter().map(|(_, counts)| counts).collect(),
    }
}

#[cfg(test)]
mod folder_tests;
#[cfg(test)]
mod tests;
