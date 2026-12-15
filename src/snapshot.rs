//! The snapshot (14a, "The snapshot"): the one JSON document that the
//! interactive page draws. `open` makes it and puts it into the page;
//! `share` will make it with the same code (D84, D89).

use serde::Serialize;

use ikarita_core::{
    Change, CoreMap, Level, LevelPlaces, Neighbours, change, home_open, levels, neighbours, places,
};
use ikarita_model::{Map, StableName};

use crate::change_json::ChangeData;
use crate::history::time::utc_time;
use crate::history::{Compared, DescriptionAge};
use crate::levels_json::{LevelData, NeighboursData};
use crate::places_json;

/// The version of the snapshot document: 1 in v0 (14a).
pub const SNAPSHOT: u32 = 1;

/// The mode of a page (12a, "The three modes").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Local,
    File,
}

impl Mode {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Mode::Local => "local",
            Mode::File => "file",
        }
    }
}

/// `Commit { id, date }` (14a).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Commit {
    pub id: String,
    /// In the form of `made`.
    pub date: String,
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
/// point for the views: the change, the levels with their places, the
/// neighbours and home (07b, 07c, 08a).
pub struct Views {
    pub change: Option<Change>,
    /// Sorted by `open`: null first, then byte order (14a).
    pub levels: Vec<Level>,
    /// The places of each level, in the order of `levels`.
    pub places: Vec<LevelPlaces>,
    pub neighbours: Vec<Neighbours>,
    pub home_open: Option<StableName>,
}

impl Views {
    /// The views of the map of now, with the map of the compared point
    /// when there is one and it could be made.
    #[must_use]
    pub fn of(now: &CoreMap, before: Option<&CoreMap>) -> Views {
        let mut all = levels(&now.map, before.map(|before| &before.map));
        all.sort_by(|a, b| a.open.cmp(&b.open));
        let placed = all.iter().map(|level| places(&level.picture())).collect();
        Views {
            change: before.map(|before| change(now, before)),
            levels: all,
            places: placed,
            neighbours: neighbours(&now.map),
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
    pub tool: &'a str,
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
    tool: &'a str,
    made: String,
    mode: &'static str,
    repository: &'a str,
    commit: &'a Option<Commit>,
    uncommitted: bool,
    start: &'a str,
    home_open: Option<&'a StableName>,
    now: &'a Map,
    compared: &'a Compared,
    change: Option<ChangeData<'a>>,
    levels: Vec<SnapshotLevel<'a>>,
    neighbours: Vec<NeighboursData<'a>>,
    ages: &'a [DescriptionAge],
    code_links: &'a CodeLinks,
}

/// `SnapshotLevel { open, places, data }`.
#[derive(Serialize)]
struct SnapshotLevel<'a> {
    open: Option<&'a StableName>,
    places: places_json::LevelData<'a>,
    data: LevelData<'a>,
}

/// The bytes of the snapshot (14a, "The encoding"): two spaces of indent,
/// the keys in the order of 14a, LF line ends and one LF at the end.
#[must_use]
pub fn snapshot_json(header: &Header, now: &Map, views: &Views) -> String {
    let document = Snapshot {
        snapshot: SNAPSHOT,
        tool: header.tool,
        made: utc_time(header.made),
        mode: header.mode.word(),
        repository: header.repository,
        commit: &header.commit,
        uncommitted: header.uncommitted,
        start: &header.start,
        home_open: views.home_open.as_ref(),
        now,
        compared: &header.compared,
        change: views.change.as_ref().map(ChangeData::of),
        levels: views
            .levels
            .iter()
            .zip(&views.places)
            .map(|(level, placed)| SnapshotLevel {
                open: level.open.as_ref(),
                places: places_json::LevelData::of(placed),
                data: LevelData::of(level),
            })
            .collect(),
        neighbours: views.neighbours.iter().map(NeighboursData::of).collect(),
        ages: header.ages,
        code_links: &header.code_links,
    };
    // Only strings, numbers, booleans, lists and objects with fixed keys:
    // serde_json cannot fail on them, so an error is a defect.
    let mut text = serde_json::to_string_pretty(&document).expect("the snapshot always serializes");
    text.push('\n');
    text
}
