//! The snapshot (14a, "The snapshot"): the one JSON document that the
//! interactive page draws. `open` makes it and puts it into the page;
//! `share` makes it with the same code and locks it (D84, D89).

use serde::Serialize;
use serde_json::Value;

use ikarita_core::{
    Change, CoreMap, Folder, Folders, Level, LevelPlaces, PartTree, folders, home_open,
    page_change, page_levels, part_folder,
};
use ikarita_model::{Map, Part, Role, StableName};

use crate::change_json::ChangeData;
use crate::history::time::utc_time;
use crate::history::{Compared, DescriptionAge};
use crate::levels_json::LevelData;
use crate::places_json::SnapshotPlaces;
use crate::reach_json::{ReachData, reach_data};
use crate::snapshot_map::{MapData, People};
use crate::tree_json::TreeData;

/// The version of the snapshot document (14a): 13 since it holds the routes
/// that reach each file (33b, D786).
pub const SNAPSHOT: u32 = 13;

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

/// Gives each App in the root folder with the label `.` the name of the
/// repository, for the page only (D427): the map data never holds the name
/// of the repository (02a, "Sameness").
pub fn name_root_apps(map: &mut Map, repository: &str) {
    for part in &mut map.parts {
        if part.role == Role::App && part.label == "." {
            repository.clone_into(&mut part.label);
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
    pub home_open: Option<StableName>,
    /// The folders of the map of now (20a).
    pub folders: Folders,
}

impl Views {
    /// The views of the map of now, with the map of the compared point
    /// when there is one and it could be made.
    #[must_use]
    pub fn of(now: &CoreMap, before: Option<&CoreMap>) -> Views {
        let mut all = page_levels(&now.map, before.map(|before| &before.map));
        all.sort_by(|a, b| a.open.cmp(&b.open));
        Views {
            change: before.map(|before| page_change(now, before)),
            levels: all,
            home_open: home_open(&now.map),
            folders: folders(&now.map),
        }
    }

    /// The places of each level, in the order of `levels`. `repository` is
    /// the name of the repository, the first box of the path row (20b).
    /// `tree` are the rows of the list of the same page: the quiet boxes are
    /// its top folders (33a), so a page that leaves the computer names no
    /// folder that its list does not name.
    #[must_use]
    pub fn places(&self, now: &CoreMap, repository: &str, tree: &PartTree) -> Vec<LevelPlaces> {
        let placed = |level: &Level| level.page_places(&now.map, &now.tree, repository, tree);
        self.levels.iter().map(placed).collect()
    }

    /// True when the name is a part of the map of now, a folder of now
    /// (20a, D256) or a part that the change data shows as removed (10a,
    /// "The position text", step 4).
    #[must_use]
    pub fn knows(&self, map: &Map, name: &str) -> bool {
        map.parts.iter().any(|part| part.name.as_str() == name)
            || self
                .folders
                .list
                .iter()
                .any(|folder| folder.name.as_str() == name)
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
    /// Only for the page of the local server (29c).
    pub description_files: Option<DescriptionFiles>,
    /// True when the local server serves the page (23b, D347).
    pub served: bool,
}

/// The path and the revision of each description file, and whether git
/// ignores it, by the stable name of its App; the empty name is the file of
/// the parts with no App (29c). Only a page of the local server has it.
pub type DescriptionFiles = std::collections::BTreeMap<String, (String, String, bool)>;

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
    folders: Vec<FolderData<'a>>,
    tree: TreeData<'a>,
    now: MapData<'a>,
    /// The routes that reach each file; not there for an app whose requests
    /// the map does not follow (33b, D786).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    reach: ReachData<'a>,
    compared: &'a Compared,
    change: Option<ChangeData<'a>>,
    levels: Vec<SnapshotLevel<'a>>,
    ages: &'a [DescriptionAge],
    code_links: &'a CodeLinks,
    description_files: &'a Option<DescriptionFiles>,
    served: bool,
    /// Only in a local page with a file that is in no commit: the edits that
    /// make the map that its button `Share` sends (D780).
    #[serde(skip_serializing_if = "<[Value]>::is_empty")]
    leaving: &'a [Value],
}

/// `{ name, path, label, holder, items, relations }` (20a, "The data"):
/// `relations` is the number of relations between the parts inside.
#[derive(Serialize)]
struct FolderData<'a> {
    name: &'a StableName,
    path: &'a str,
    label: &'a str,
    holder: Option<&'a StableName>,
    items: &'a [StableName],
    relations: usize,
}

impl<'a> FolderData<'a> {
    fn of(folder: &'a Folder, now: &Map) -> Self {
        let inside = |name: &StableName| {
            let top = top_of(now, name);
            let path = top.map(part_folder).unwrap_or_default().join("/");
            top.is_some_and(|part| part.role == Role::App)
                && path.starts_with(&folder.path)
                && path[folder.path.len()..].starts_with('/')
        };
        FolderData {
            name: &folder.name,
            path: &folder.path,
            label: &folder.label,
            holder: folder.holder.as_ref(),
            items: &folder.items,
            relations: now
                .relations
                .iter()
                .filter(|relation| inside(&relation.from) && inside(&relation.to))
                .count(),
        }
    }
}

/// The part of level 1 that contains a part, or the part itself.
fn top_of<'m>(map: &'m Map, name: &StableName) -> Option<&'m Part> {
    let find = |name: &StableName| {
        map.parts
            .binary_search_by(|part| part.name.cmp(name))
            .ok()
            .map(|at| &map.parts[at])
    };
    let mut part = find(name)?;
    for _ in 0..map.parts.len() {
        match &part.parent {
            Some(parent) => part = find(parent)?,
            None => return Some(part),
        }
    }
    None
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
pub fn snapshot_json(
    header: &Header,
    now: &CoreMap,
    views: &Views,
    tree: &PartTree,
    leaving: &[Value],
) -> String {
    let places = views.places(now, header.repository, tree);
    let (now, reach) = (&now.map, &now.reach);
    // A share and a page in a file leave the computer (D596).
    let people = match header.mode {
        Mode::Local => People::Shown,
        Mode::File | Mode::Shared => People::Hidden,
    };
    let document = Snapshot {
        snapshot: SNAPSHOT,
        made: utc_time(header.made),
        mode: header.mode.word(),
        repository: header.repository,
        commit: &header.commit,
        uncommitted: header.uncommitted,
        start: &header.start,
        home_open: views.home_open.as_ref(),
        folders: views
            .folders
            .list
            .iter()
            .map(|folder| FolderData::of(folder, now))
            .collect(),
        tree: TreeData::of(tree),
        now: MapData::of(now, people, &tree.in_files),
        reach: reach_data(reach),
        compared: &header.compared,
        change: views
            .change
            .as_ref()
            .map(|change| ChangeData::snapshot(change, people)),
        levels: views
            .levels
            .iter()
            .zip(&places)
            .map(|(level, placed)| SnapshotLevel {
                open: level.open.as_ref(),
                places: SnapshotPlaces::of(placed),
                data: LevelData::of(level, now),
            })
            .collect(),
        ages: header.ages,
        code_links: &header.code_links,
        description_files: &header.description_files,
        served: header.served,
        leaving,
    };
    // Only strings, numbers, booleans, lists and objects with fixed keys:
    // serde_json cannot fail on them, so an error is a defect.
    let mut text = serde_json::to_string(&document).expect("the snapshot always serializes");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use ikarita_model::Map;

    use super::name_root_apps;

    #[test]
    fn the_page_shows_the_name_of_the_repository_for_an_app_in_the_root_folder() {
        let text = include_str!("../testdata/examples/ruby-rails-esbuild/expected/map.json");
        let mut map = Map::from_json(text).expect("a map");
        name_root_apps(&mut map, "phone-desk");
        let label = |name: &str| {
            map.parts
                .iter()
                .find(|part| part.name.as_str() == name)
                .map(|part| part.label.clone())
        };
        assert_eq!(label("ruby-app:.").as_deref(), Some("phone-desk"));
        // A folder keeps its label.
        assert_eq!(label("ruby-folder:app").as_deref(), Some("app"));
    }
}
