//! The JSON form of the change data (07c, "The data of the change"): the
//! names of the JSON keys of 07c, in the form of the map data (02c). The
//! tests compare it with `expected/change.json`. A snapshot holds it with
//! the parts and the items in the form of the snapshot (14a, D162).

use std::collections::BTreeSet;

use serde::Serialize;

use ikarita_core::{
    BoxMark, Change, Counts, FolderChange, ItemChange, LevelChange, LineChange, PartChange,
};
use ikarita_model::{EntryPoint, Page, Part, StableName};

use crate::snapshot_map::{EntryData, PageData, PartData as SnapshotPart, People};

/// The change data as JSON, in the form of 02c, with one LF at the end.
#[must_use]
pub fn change_json(change: &Change) -> String {
    let data = ChangeData::of(change);
    // Only strings, integers, booleans, lists and objects with fixed keys:
    // serde_json cannot fail on them, so an error is a defect.
    let mut text = serde_json::to_string_pretty(&data).expect("the change data always serializes");
    text.push('\n');
    text
}

/// The JSON form of the change data: the full form, or the form of a
/// snapshot (14a).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeData<'a> {
    parts: Vec<PartData<'a>>,
    removed_parts: Vec<Form<&'a Part, SnapshotPart<'a>>>,
    levels: Vec<LevelData<'a>>,
    /// The inside counts of each folder with a mark (20a, D254).
    folders: Vec<FolderData<'a>>,
}

/// `{ folder, new, changed, removed }` (20a).
#[derive(Serialize)]
struct FolderData<'a> {
    folder: &'a StableName,
    new: usize,
    changed: usize,
    removed: usize,
}

impl<'a> FolderData<'a> {
    fn of(item: &'a FolderChange) -> Self {
        FolderData {
            folder: &item.folder,
            new: item.new,
            changed: item.changed,
            removed: item.removed,
        }
    }
}

/// A value in the full form of 02c, or in the form of a snapshot.
#[derive(Serialize)]
#[serde(untagged)]
enum Form<F, S> {
    Full(F),
    Snapshot(S),
}

impl<'a> ChangeData<'a> {
    /// The full JSON form of the change data.
    #[must_use]
    pub fn of(change: &'a Change) -> Self {
        Self::with(change, None, &BTreeSet::new())
    }

    /// The form of the change data in a snapshot (14a, D162), with no file
    /// of `hidden` (D757).
    #[must_use]
    pub fn snapshot(change: &'a Change, people: People, hidden: &BTreeSet<String>) -> Self {
        Self::with(change, Some(people), hidden)
    }

    fn with(change: &'a Change, snapshot: Option<People>, hidden: &BTreeSet<String>) -> Self {
        let part = |part: &'a Part| match snapshot {
            Some(people) => Form::Snapshot(SnapshotPart::of(part, people)),
            None => Form::Full(part),
        };
        ChangeData {
            parts: change
                .parts
                .iter()
                .map(|part| PartData::of(part, snapshot.is_some(), hidden))
                .collect(),
            removed_parts: change.removed_parts.iter().map(part).collect(),
            levels: change.levels.iter().map(LevelData::of).collect(),
            folders: change.folders.iter().map(FolderData::of).collect(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PartData<'a> {
    part: &'a StableName,
    change: Option<&'static str>,
    changed_inside: bool,
    description_not_updated: bool,
    entry_points: Vec<ItemData<Form<&'a EntryPoint, EntryData<'a>>>>,
    pages: Vec<ItemData<Form<&'a Page, PageData<'a>>>>,
    /// Only for a changed folder part (28a, D507).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    files: Vec<&'a String>,
}

impl<'a> PartData<'a> {
    fn of(part: &'a PartChange, snapshot: bool, hidden: &BTreeSet<String>) -> Self {
        let entry = |item: &'a EntryPoint| {
            if snapshot {
                Form::Snapshot(EntryData::of(item))
            } else {
                Form::Full(item)
            }
        };
        let page = |item: &'a Page| {
            if snapshot {
                Form::Snapshot(PageData::of(item))
            } else {
                Form::Full(item)
            }
        };
        PartData {
            part: &part.part,
            change: part.change.map(|change| change.as_str()),
            changed_inside: part.changed_inside,
            description_not_updated: part.description_not_updated,
            entry_points: part
                .entry_points
                .iter()
                .map(|item| ItemData::of(item, entry))
                .collect(),
            pages: part
                .pages
                .iter()
                .map(|item| ItemData::of(item, page))
                .collect(),
            files: part
                .files
                .iter()
                .filter(|file| !hidden.contains(*file))
                .collect(),
        }
    }
}

#[derive(Serialize)]
struct ItemData<I> {
    item: I,
    change: &'static str,
}

impl<I> ItemData<I> {
    fn of<'a, T>(item: &'a ItemChange<T>, form: impl Fn(&'a T) -> I) -> Self {
        ItemData {
            item: form(&item.item),
            change: item.change.as_str(),
        }
    }
}

#[derive(Serialize)]
struct LevelData<'a> {
    open: Option<&'a StableName>,
    boxes: Vec<BoxData<'a>>,
    lines: Vec<LineData<'a>>,
    counts: CountsData,
}

impl<'a> LevelData<'a> {
    fn of(level: &'a LevelChange) -> Self {
        LevelData {
            open: level.open.as_ref(),
            boxes: level.boxes.iter().map(BoxData::of).collect(),
            lines: level.lines.iter().map(LineData::of).collect(),
            counts: CountsData::of(level.counts),
        }
    }
}

#[derive(Serialize)]
struct BoxData<'a> {
    part: &'a StableName,
    mark: &'static str,
}

impl<'a> BoxData<'a> {
    fn of(item: &'a BoxMark) -> Self {
        BoxData {
            part: &item.part,
            mark: item.mark.as_str(),
        }
    }
}

#[derive(Serialize)]
struct LineData<'a> {
    from: &'a StableName,
    to: &'a StableName,
    change: &'static str,
}

impl<'a> LineData<'a> {
    fn of(line: &'a LineChange) -> Self {
        LineData {
            from: &line.from,
            to: &line.to,
            change: line.change.as_str(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CountsData {
    new: usize,
    changed: usize,
    removed: usize,
    may_be_affected: usize,
}

impl CountsData {
    fn of(counts: Counts) -> Self {
        CountsData {
            new: counts.new,
            changed: counts.changed,
            removed: counts.removed,
            may_be_affected: counts.may_be_affected,
        }
    }
}
