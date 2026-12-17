//! The snapshot (14a, "The snapshot"): the one JSON document that the
//! interactive page draws. `open` makes it and puts it into the page;
//! `share` makes it with the same code and locks it (D84, D89).

use serde::Serialize;

use ikarita_core::{Change, CoreMap, Level, LevelPlaces, change, home_open, levels, places};
use ikarita_model::{Map, StableName};

use crate::change_json::ChangeData;
use crate::history::time::utc_time;
use crate::history::{Compared, DescriptionAge};
use crate::levels_json::LevelData;
use crate::places_json::SnapshotPlaces;
use crate::snapshot_map::MapData;

/// The version of the snapshot document (14a): 4 since the path row, the
/// head and the folders of 0.1.0-alpha.6 (20a, D251).
pub const SNAPSHOT: u32 = 4;

/// The mode of a page (12a, "The three modes").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Local,
    File,
    Shared,
}

impl Mode {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Mode::Local => "local",
            Mode::File => "file",
            Mode::Shared => "shared",
        }
    }
}

/// `Commit { id }` (14a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub id: String,
}

/// `CodeLinks { now, before, notCommitted }` (12e).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CodeLinks {
    pub now: Option<String>,
    pub before: Option<String>,
    pub not_committed: Vec<String>,
}

/// What the core makes from the map of now and the map of the compared
/// point for the views: the change, the levels with their places and home
/// (07b, 07c, 08a). The page makes the neighbours of a part from the
/// lines of its level (14a).
pub struct Views {
    pub change: Option<Change>,
    /// Sorted by `open`: null first, then byte order (14a).
    pub levels: Vec<Level>,
    /// The places of each level, in the order of `levels`.
    pub places: Vec<LevelPlaces>,
    pub home_open: Option<StableName>,
}

impl Views {
    /// The views of the map of now, with the map of the compared point
    /// when there is one and it could be made. `repository` is the name of
    /// the repository, the first box of the path row (20b).
    #[must_use]
    pub fn of(now: &CoreMap, before: Option<&CoreMap>, repository: &str) -> Views {
        let mut all = levels(&now.map, before.map(|before| &before.map));
        all.sort_by(|a, b| a.open.cmp(&b.open));
        let placed = all
            .iter()
            .map(|level| places(&level.page_picture(&now.map, repository)))
            .collect();
        Views {
            change: before.map(|before| change(now, before)),
            levels: all,
            places: placed,
            home_open: home_open(&now.map),
        }
    }

    /// True when the name is a part of the map of now or a part that the
    /// change data shows as removed (10a, "The position text", step 4).
    #[must_use]
    pub fn knows(&self, map: &Map, name: &str) -> bool {
        map.parts.iter().any(|part| part.name.as_str() == name)
            || self.change.as_ref().is_some_and(|change| {
                change
                    .removed_parts
                    .iter()
                    .any(|part| part.name.as_str() == name)
            })
    }
}

/// The values of the top level of a snapshot that are not the map.
pub struct Header<'a> {
    /// Seconds since 1970.
    pub made: i64,
    pub mode: Mode,
    pub repository: &'a str,
    pub commit: Option<Commit>,
    pub uncommitted: bool,
    pub start: String,
    pub compared: Compared,
    pub ages: &'a [DescriptionAge],
    pub code_links: CodeLinks,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot<'a> {
    snapshot: u32,
    made: String,
    mode: &'static str,
    repository: &'a str,
    commit: &'a Option<Commit>,
    uncommitted: bool,
    start: &'a str,
    home_open: Option<&'a StableName>,
    now: MapData<'a>,
    compared: &'a Compared,
    change: Option<ChangeData<'a>>,
    levels: Vec<SnapshotLevel<'a>>,
    ages: &'a [DescriptionAge],
    code_links: &'a CodeLinks,
}

/// `SnapshotLevel { open, places, data }`.
#[derive(Serialize)]
struct SnapshotLevel<'a> {
    open: Option<&'a StableName>,
    places: SnapshotPlaces<'a>,
    data: LevelData<'a>,
}

/// The bytes of the snapshot (14a, "The encoding"): no space and no line
/// end between the tokens, the keys in the order of 14a, and one LF at the
/// end.
#[must_use]
pub fn snapshot_json(header: &Header, now: &Map, views: &Views) -> String {
    let document = Snapshot {
        snapshot: SNAPSHOT,
        made: utc_time(header.made),
        mode: header.mode.word(),
        repository: header.repository,
        commit: &header.commit,
        uncommitted: header.uncommitted,
        start: &header.start,
        home_open: views.home_open.as_ref(),
        now: MapData::of(now),
        compared: &header.compared,
        change: views.change.as_ref().map(ChangeData::snapshot),
        levels: views
            .levels
            .iter()
            .zip(&views.places)
            .map(|(level, placed)| SnapshotLevel {
                open: level.open.as_ref(),
                places: SnapshotPlaces::of(placed),
                data: LevelData::of(level, now),
            })
            .collect(),
        ages: header.ages,
        code_links: &header.code_links,
    };
    // Only strings, numbers, booleans, lists and objects with fixed keys:
    // serde_json cannot fail on them, so an error is a defect.
    let mut text = serde_json::to_string(&document).expect("the snapshot always serializes");
    text.push('\n');
    text
}
