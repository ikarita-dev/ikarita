//! The committed map (09a–09e, D71, D101, D110, D113): the bytes of each
//! file of the folder `docs/<name>/`, made in memory from the map data.
//! The core writes no file: it gives each file as a path and bytes.

mod index;
mod items;
mod levels;
mod mermaid;
mod names;
mod part_page;
mod readme;
mod relations;
mod request;
pub(crate) mod text;
mod to_check;
mod used_for;
mod words;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

use ikarita_model::{Map, NAME, Part, Relation, StableName};

use crate::levels::{Level, levels};
use crate::neighbours::{Neighbours, of_level};
use crate::reach::{Reach, routes};
use index::LevelIndex;
use items::Items;
use names::PagePaths;

/// The version of the format of the pages, `x-<name>-format` (D113). It
/// goes up by 1 at each change of the format of a page.
pub const PAGE_FORMAT: &str = "1";

/// One file of the committed map: its path from the folder of the map
/// (`README.md`, `crate/shop-api.md`, `.gitattributes`) and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapFile {
    pub path: String,
    pub bytes: Vec<u8>,
}

/// The folder of the committed map, from the root of the repository
/// (D71), with no `/` at the end.
#[must_use]
pub fn map_folder() -> String {
    format!("docs/{NAME}")
}

/// The map files (09a, "The folder"): the README, the page of each part,
/// `.gitattributes` and `.gitignore`, sorted by path. `version` is the version of the
/// tool, for `x-<name>-version` of the README (D154). `reach` has the
/// routes of each file (33b), empty when no reader follows a request.
#[must_use]
pub fn map_files(map: &Map, reach: &Reach, version: &str) -> Vec<MapFile> {
    let all = levels(map, None);
    let pages = Pages::new(map, reach, &all);
    let mut files = Vec::with_capacity(map.parts.len() + 3);
    files.push(MapFile {
        path: ".gitattributes".to_owned(),
        bytes: gitattributes().into_bytes(),
    });
    files.push(MapFile {
        path: "README.md".to_owned(),
        bytes: readme::readme(&pages, version).into_bytes(),
    });
    for part in &map.parts {
        files.push(MapFile {
            path: pages.path(&part.name),
            bytes: part_page::page(&pages, part).into_bytes(),
        });
    }
    files.push(MapFile {
        path: ".gitignore".to_owned(),
        bytes: gitignore(&files).into_bytes(),
    });
    files.sort_by(|a, b| a.path.cmp(&b.path));
    files
}

/// The path of the page of each part, from the folder of the map, by
/// part (09a, "The file of each part").
#[must_use]
pub fn page_paths(map: &Map) -> Vec<(StableName, String)> {
    let parts: HashMap<&StableName, &Part> = map.parts.iter().map(|p| (&p.name, p)).collect();
    let paths = PagePaths::new(&parts);
    map.parts
        .iter()
        .map(|part| (part.name.clone(), paths.page(&part.name)))
        .collect()
}

/// The summary of a part (09a, "The description in the header"): the
/// `description` of the header of its page.
#[must_use]
pub fn part_summary(part: &Part) -> String {
    words::summary(part)
}

/// The bytes of `.gitattributes` (09a).
fn gitattributes() -> String {
    format!(
        "# x-{NAME}-format: \"{PAGE_FORMAT}\"\n# {NAME} writes each file of this folder. Do not edit them by hand.\n* text eol=lf merge={NAME}\n"
    )
}

/// The bytes of `.gitignore` (09a): git takes each page, also when a rule
/// of the repository, such as `lib/`, has the name of a folder of the map.
/// The rules name only what the tool writes, so a rule of the person for the
/// description files (29a) or for a file such as `.DS_Store` still counts.
fn gitignore(files: &[MapFile]) -> String {
    let folders: BTreeSet<&str> = files
        .iter()
        .filter_map(|file| Some(file.path.split_once('/')?.0))
        .collect();
    let mut text = format!(
        "# x-{NAME}-format: \"{PAGE_FORMAT}\"\n# {NAME} writes each file of this folder. Do not edit them by hand.\n# git keeps each page, also when another rule ignores a folder of the same name.\n!/.gitattributes\n!/.gitignore\n!/README.md\n"
    );
    for folder in folders {
        // Writing to a String cannot fail.
        let _ = write!(text, "!/{folder}/\n!/{folder}/**/\n!/{folder}/**/*.md\n");
    }
    text
}

/// What the pages need of the map: the parts by name, the paths of their
/// pages, the parts inside each part, the relations by pair, the levels
/// with no compared map and the neighbours of each part.
pub(crate) struct Pages<'a> {
    pub map: &'a Map,
    reach: &'a Reach,
    /// The label of each route, by its number in `reach`.
    routes: Vec<&'a str>,
    /// The files of `reach` that are in no part, for each App.
    loose: HashMap<&'a StableName, Vec<&'a str>>,
    parts: HashMap<&'a StableName, &'a Part>,
    paths: PagePaths<'a>,
    /// The parts directly inside each part, by stable name.
    children: HashMap<&'a StableName, Vec<&'a Part>>,
    /// The parts with an entry point or a page in them or in a part
    /// inside them: the walk of "Entry points and pages" goes only into
    /// these, so its work grows with what the pages show.
    with_items: HashSet<&'a StableName>,
    relations: HashMap<(&'a StableName, &'a StableName), &'a Relation>,
    pub levels: &'a [Level],
    /// The index of each level, in the order of the levels.
    indexes: Vec<LevelIndex<'a>>,
    /// The number of the level that each part is on.
    level_of: HashMap<StableName, usize>,
    /// The number of the level of each open part.
    inside: HashMap<StableName, usize>,
    neighbours: HashMap<StableName, Neighbours>,
    /// The items of "Entry points and pages", made one time.
    items: Items<'a>,
}

impl<'a> Pages<'a> {
    fn new(map: &'a Map, reach: &'a Reach, levels: &'a [Level]) -> Self {
        let parts: HashMap<&StableName, &Part> = map.parts.iter().map(|p| (&p.name, p)).collect();
        let paths = PagePaths::new(&parts);
        let mut children: HashMap<&StableName, Vec<&Part>> = HashMap::new();
        // The parts of the map are sorted by stable name.
        for part in &map.parts {
            if let Some(parent) = &part.parent {
                children.entry(parent).or_default().push(part);
            }
        }
        let mut with_items = HashSet::new();
        for part in &map.parts {
            if part.entry_points.is_empty() && part.pages.is_empty() {
                continue;
            }
            // Each part is marked one time: the walk up stops at a marked
            // part.
            let mut at = Some(part);
            while let Some(item) = at {
                if !with_items.insert(&item.name) {
                    break;
                }
                at = item
                    .parent
                    .as_ref()
                    .and_then(|name| parts.get(name).copied());
            }
        }
        let relations = map
            .relations
            .iter()
            .map(|relation| ((&relation.from, &relation.to), relation))
            .collect();
        let indexes = levels.iter().map(LevelIndex::new).collect();
        let mut level_of = HashMap::new();
        let mut inside = HashMap::new();
        let mut neighbours = HashMap::new();
        for (at, level) in levels.iter().enumerate() {
            if let Some(open) = &level.open {
                inside.insert(open.clone(), at);
            }
            for part in &level.parts {
                level_of.insert(part.clone(), at);
            }
            for item in of_level(level) {
                neighbours.insert(item.part.clone(), item);
            }
        }
        Pages {
            map,
            reach,
            routes: routes(map).map(|(_, label)| label).collect(),
            loose: to_check::loose(map, reach),
            parts,
            paths,
            children,
            with_items,
            relations,
            levels,
            indexes,
            level_of,
            inside,
            neighbours,
            items: Items::new(map),
        }
    }

    /// The part of a stable name.
    pub(crate) fn part(&self, name: &StableName) -> Option<&'a Part> {
        self.parts.get(name).copied()
    }

    /// The label of a route.
    pub fn route(&self, number: u32) -> Option<&'a str> {
        self.routes.get(usize::try_from(number).ok()?).copied()
    }

    /// The path of the page of a part, from the folder of the map.
    pub(crate) fn path(&self, name: &StableName) -> String {
        self.paths.page(name)
    }

    /// The parts directly inside a part, by stable name.
    pub(crate) fn children(&self, name: &StableName) -> &[&'a Part] {
        self.children.get(name).map_or(&[], Vec::as_slice)
    }

    /// True when the part, or a part inside it, has an entry point or a
    /// page.
    pub(crate) fn has_items(&self, name: &StableName) -> bool {
        self.with_items.contains(name)
    }

    /// The relation of the map data from `from` to `to`.
    pub(crate) fn relation(&self, from: &StableName, to: &StableName) -> Option<&'a Relation> {
        self.relations.get(&(from, to)).copied()
    }

    /// The level that the part is on: the level of its parent, or level 1.
    pub(crate) fn level_of(&self, name: &StableName) -> Option<&LevelIndex<'a>> {
        self.level_of.get(name).map(|at| &self.indexes[*at])
    }

    /// The level of the inside of a part with parts inside.
    pub(crate) fn inside(&self, name: &StableName) -> Option<&'a Level> {
        self.inside.get(name).map(|at| &self.levels[*at])
    }

    /// The neighbours of a part on the level that it is on.
    pub(crate) fn neighbours(&self, name: &StableName) -> Option<&Neighbours> {
        self.neighbours.get(name)
    }

    /// The link to the page of a part, with its title, from a page.
    pub(crate) fn part_link(&self, from: &str, part: &Part) -> String {
        text::page_link(&words::title_span(part), from, &self.path(&part.name))
    }
}

/// A page as its blocks: one empty line between two blocks, and one LF
/// at the end (09b, "The byte rules").
pub(crate) struct Blocks(Vec<String>);

impl Blocks {
    pub(crate) fn new() -> Self {
        Blocks(Vec::new())
    }

    /// Adds one block: one or more lines, with no line end at the end.
    pub(crate) fn push(&mut self, block: impl Into<String>) {
        self.0.push(block.into());
    }

    /// Adds one block of lines.
    pub(crate) fn lines(&mut self, lines: &[String]) {
        self.0.push(lines.join("\n"));
    }

    /// The bytes of the page.
    pub(crate) fn finish(self) -> String {
        let mut text = self.0.join("\n\n");
        text.push('\n');
        text
    }
}

/// The header of a page (09a, "The header").
pub(crate) fn header(kind: &str, title: &str, description: &str, version: Option<&str>) -> String {
    let mut lines = vec![
        "---".to_owned(),
        format!("type: {kind}"),
        format!("title: {}", text::yaml_string(title)),
        format!("description: {}", text::yaml_string(description)),
        format!("x-{NAME}-format: \"{PAGE_FORMAT}\""),
    ];
    if let Some(version) = version {
        lines.push(format!("x-{NAME}-version: {}", text::yaml_string(version)));
    }
    lines.push("---".to_owned());
    lines.join("\n")
}

#[cfg(test)]
mod tests;
