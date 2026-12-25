//! The levels of the map (07b, D31, D41, D50): the parts of each level,
//! its boxes and lines, the picture that the places need (08a), its
//! counts, and where the page starts.

mod folders;
mod index;
mod lines;
mod one_map;
mod texts;

use std::collections::{BTreeSet, HashSet};

use ikarita_model::{Map, Output, Relation, StableName};

use crate::build::CoreMap;
use crate::flow::{Flow, FlowPicture};
use crate::request::{Changed, Request, with_request};
use crate::tree::TopFolder;

pub use folders::{FOLDER_PREFIX, Folder, Folders, folder_name, folders, is_folder, part_folder};
pub(crate) use index::Index;
pub(crate) use one_map::MapLevels;

/// The band of a box (07b, 08a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Band {
    Code,
    Store,
    /// A job: above the code that it runs (21d, D284).
    Job,
    UsesLevel,
    UsedByLevel,
}

impl Band {
    /// The machine value of the band.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Band::Code => "code",
            Band::Store => "store",
            Band::Job => "job",
            Band::UsesLevel => "uses-level",
            Band::UsedByLevel => "used-by-level",
        }
    }

    /// True for a box outside the level.
    #[must_use]
    pub const fn is_outside(self) -> bool {
        matches!(self, Band::UsesLevel | Band::UsedByLevel)
    }
}

/// The picture of one level, as the places get it (07b, 08a, 20b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelPicture {
    pub open: Option<StableName>,
    pub boxes: Vec<PictureBox>,
    pub lines: Vec<PictureLine>,
    /// The boxes of the path, from the repository to the open part (20b,
    /// "The path row"); empty for a picture with no path row.
    pub path: Vec<PathBox>,
    /// The text of the head of the frame (20b, "The frame and its head");
    /// `None` for a picture with the box of the open part of 08a.
    pub head: Option<String>,
    /// The label and the kind word of each outside box, by part (20b,
    /// D266, D435): an outside box is as wide as its label needs, and as
    /// its kind word with the chip `outside`. Empty for a picture with no
    /// path row.
    pub outside: Vec<(StableName, String, String)>,
    /// The frames and the words of an App with a request (33a).
    pub request: Option<Request>,
    /// The columns of an App with no fixed folder names (33c).
    pub flow: Option<FlowPicture>,
    /// The folders at the top with no part of the picture in their box, in
    /// the order of the list "Parts" (33a, D759).
    pub quiet: Vec<TopFolder>,
    /// The folder at the top that holds the parts of the picture: it is
    /// there one time, open around them (33c, D839).
    pub holder: Option<Holder>,
}

/// An open folder at the top, and the parts in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Holder {
    pub folder: TopFolder,
    pub parts: BTreeSet<StableName>,
}

/// One box of the path row: the name of a folder or a part, `None` for the
/// repository, and its text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathBox {
    pub name: Option<StableName>,
    pub text: String,
}

/// One box of a picture: `Box` of 07b and 08a.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureBox {
    pub part: StableName,
    pub band: Band,
    pub removed: bool,
    /// A part with the role `outside`: in the band `store`, its group is
    /// after the data (21d, "Where the boxes are").
    pub outside: bool,
}

/// One line of a picture: `Line` of 07b and 08a. "from uses to".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureLine {
    pub from: StableName,
    pub to: StableName,
    pub removed: bool,
}

/// The key of a relation: its pair (from, to).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelationKey {
    pub from: StableName,
    pub to: StableName,
}

/// One line of a level, with the relations behind it (07b, D48, D50).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LevelLine {
    pub from: StableName,
    pub to: StableName,
    pub removed: bool,
    /// True when at least one relation behind the line is exact.
    pub exact: bool,
    /// The relation (from, to) of the map data itself, when it exists.
    pub direct: Option<Relation>,
    /// The keys of all relations behind the line, by `from`, then `to`.
    pub behind: Vec<RelationKey>,
    /// The relations behind the line, minus the direct one.
    pub inside_count: usize,
}

/// The counts of a level for the line at the bottom of the page (07b,
/// D46). Removed boxes and lines are not counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LevelFacts {
    pub parts: usize,
    pub relations: usize,
    pub outside: usize,
    pub no_description: usize,
}

/// One level: its parts of now, the boxes and the lines of its picture,
/// and its counts (07b, "The data of a level for the views").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    /// The open part; `None` for level 1.
    pub open: Option<StableName>,
    /// The parts of the level (now), by stable name.
    pub parts: Vec<StableName>,
    /// The boxes of the picture, by part.
    pub boxes: Vec<PictureBox>,
    /// The lines of the picture, by `from`, then `to`.
    pub lines: Vec<LevelLine>,
    pub facts: LevelFacts,
    /// The folders and the parts that contain the open part, from the
    /// highest, then the open part: the path of the picture (20b).
    pub path: Vec<StableName>,
    /// The frames and the words of an App with a request (33a); `None` for
    /// each other level, which keeps the picture of 08a.
    pub request: Option<Request>,
    /// The columns of an App with no fixed folder names (33c).
    pub flow: Option<FlowPicture>,
    /// The picture of the view Change, when it has other boxes: a full
    /// frame of this one hides something that changed (33a).
    pub in_change: Option<Box<Level>>,
    /// The picture with each helper, when `+N more` hides some (33c): the
    /// page draws it after a click on this row, and in the view Impact when
    /// the selected part or a direct neighbour of it is hidden.
    pub in_full: Option<Box<Level>>,
}

impl Level {
    /// The picture of the level that the places get (08a), with the box
    /// of the open part and no path row: the form of the committed map
    /// and of the tests of 08a.
    #[must_use]
    pub fn picture(&self) -> LevelPicture {
        LevelPicture {
            open: self.open.clone(),
            boxes: self.boxes.clone(),
            lines: self
                .lines
                .iter()
                .map(|line| PictureLine {
                    from: line.from.clone(),
                    to: line.to.clone(),
                    removed: line.removed,
                })
                .collect(),
            path: Vec::new(),
            head: None,
            outside: Vec::new(),
            request: self.request.clone(),
            flow: self.flow.clone(),
            quiet: Vec::new(),
            holder: None,
        }
    }

    /// The picture of the level on the page (20b): the path row from the
    /// repository to the open part, and the head of the frame.
    #[must_use]
    pub fn page_picture(&self, map: &Map, repository: &str) -> LevelPicture {
        let texts = texts::PictureTexts { map, repository };
        LevelPicture {
            path: texts.path(&self.path),
            head: Some(texts.head(self)),
            outside: texts.outside(self),
            ..self.picture()
        }
    }

    /// The lines of now: the lines that are not removed.
    pub fn lines_of_now(&self) -> impl Iterator<Item = &LevelLine> {
        self.lines.iter().filter(|line| !line.removed)
    }

    /// The boxes of now (08a): the boxes that are not removed and that
    /// have the band `code` or `store`, or at least one line of now. Each
    /// other box is a box of the change view only.
    pub fn boxes_of_now(&self) -> impl Iterator<Item = &PictureBox> {
        let ends: HashSet<&StableName> = self
            .lines_of_now()
            .flat_map(|line| [&line.from, &line.to])
            .collect();
        self.boxes.iter().filter(move |item| {
            !item.removed && (!item.band.is_outside() || ends.contains(&item.part))
        })
    }
}

/// The levels of now (07b), in their order: level 1, then by `open`.
/// With a compared map, the boxes and lines that only the compared map has
/// are in the pictures with `removed`, and a part of now also has a level
/// when only the compared map has parts inside it.
/// These are the levels of the map data, with no folder: the committed map
/// and the neighbours use them (20a, "The committed map").
#[must_use]
pub fn levels(now: &Map, compared: Option<&Map>) -> Vec<Level> {
    levels_with(now, compared, None, None, &[])
}

/// The levels of the page (20a, D252): the levels of the map data, with
/// the folders of the map of now. Level 1 is the first picture with its
/// folder boxes, and each folder has a level, in the order of its name.
#[must_use]
pub fn page_levels(now: &Map, compared: Option<&Map>) -> Vec<Level> {
    let folders = folders(now);
    levels_with(now, compared, Some(&folders), None, &[])
}

/// The levels of `levels` with the folders of now, or with no folder. Each
/// App of `flows` has one, also with no part inside: its files are the boxes.
pub(crate) fn levels_with(
    now: &Map,
    compared: Option<&Map>,
    folders: Option<&Folders>,
    changed: Option<&Changed>,
    flows: &[Flow],
) -> Vec<Level> {
    let now = MapLevels::new(now, folders);
    let before = compared.map(|compared| MapLevels::new(compared, folders));
    now.opens(before.as_ref(), flows)
        .into_iter()
        .map(|open| {
            let level = one_map::level(&now, before.as_ref(), open);
            // The committed map keeps one picture for each part (33b).
            if folders.is_some() {
                with_request(&now, before.as_ref(), changed, level)
            } else {
                level
            }
        })
        .collect()
}

/// The part that home has open (07b, D42, D109): the one code part of
/// level 1 when it has a level, else `None`. The other roles do not count.
#[must_use]
pub fn home_open(map: &Map) -> Option<StableName> {
    let mut code = map
        .parts
        .iter()
        .filter(|part| part.parent.is_none() && part.role.is_code());
    let only = code.next()?;
    if code.next().is_some() {
        return None;
    }
    let has_level = map
        .parts
        .iter()
        .any(|part| part.parent.as_ref() == Some(&only.name));
    has_level.then(|| only.name.clone())
}

/// The part that the page has open at home: the only App of level 1, else the
/// only App whose picture follows a request (33a, 33c) when it is in the root
/// folder, or when it has the columns of 33c and each other part is a library
/// or a folder. Else level 1 shows them all first.
#[must_use]
pub fn page_home(now: &CoreMap) -> Option<StableName> {
    if let Some(only) = home_open(&now.map) {
        return Some(only);
    }
    let answers = crate::request::apps_that_answer(&now.map);
    let flows = now.flows.iter().map(|flow| &flow.app);
    let all: BTreeSet<&StableName> = flows.chain(answers).collect();
    let app = all.first().filter(|_| all.len() == 1)?;
    let folder = now.tree.folders.get(*app);
    let is_root = folder.is_some_and(|folder| folder == ".");
    let is_flow = now.flows.iter().any(|flow| &flow.app == *app);
    let others = now.map.parts.iter().all(|part| {
        part.parent.is_some()
            || !part.role.is_code()
            || part.name == **app
            || part.is_folder_part()
            || part.outputs == [Output::Library]
    });
    (is_root || (is_flow && others)).then(|| (*app).clone())
}

#[cfg(test)]
pub(crate) mod folder_tests;
#[cfg(test)]
mod root_tests;
#[cfg(test)]
mod tests;
