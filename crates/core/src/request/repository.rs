//! The first picture of a repository with several Apps (33j): the programs at
//! the left with the ways into them, the libraries that they use at the right,
//! and below them the tables and the services.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Map, Role, StableName};

use super::changed::{Changed, More};
use super::level::shown_lines;
use super::{Item, LineLook, Request};
use crate::build::CoreMap;
use crate::levels::{Band, Level, MapLevels, PictureBox, first_level, page_home};

mod apps;
mod items;
mod layout;
mod lines;
mod services;
mod tables;

use apps::Apps;
pub(super) use items::LIBRARIES;
pub(super) use layout::{MIDDLES, layout, outside_boxes};
use services::Services;
pub(crate) use services::{is_group, kind_group};

/// What the first picture has besides its boxes and its lines.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Repository {
    /// The kind word of each large box: `crate`.
    pub kinds: BTreeMap<StableName, String>,
    /// How the work comes in: `request`, `command` or `job`.
    pub ways: BTreeMap<StableName, &'static str>,
    /// The Apps that no App uses and that use none: at the far right.
    pub alone: BTreeSet<StableName>,
    /// The programs and the libraries of each folder with no box.
    pub hidden: BTreeMap<StableName, (More, More)>,
    /// The Apps of each folder, also the ones with no box.
    pub folders: BTreeMap<StableName, Vec<StableName>>,
    /// The number of the libraries of each folder that has programs too.
    pub libraries: BTreeMap<StableName, String>,
    /// The services, when they have a frame of their own.
    pub services: Option<Services>,
    /// How many programs and how many libraries use each box below: its place
    /// is near them, and it is the same in each view.
    pub users: BTreeMap<StableName, [usize; 2]>,
    /// The lines from one library to another: only the cards have them.
    pub between: More,
}

impl Repository {
    /// The words of the head for the lines that the picture does not draw.
    pub(crate) fn between_text(&self) -> String {
        let text = match self.between.count {
            0 if self.between.changed == 0 => return String::new(),
            1 => "1 line between libraries is on the cards".to_owned(),
            many => format!("{many} lines between libraries are on the cards"),
        };
        match self.between.changed {
            0 => format!(" · {text}"),
            changed => format!(" · {text}, {changed} changed"),
        }
    }
}

/// The first level of a repository with several Apps gets its picture. The
/// levels stay as they are when the picture of an App in the root folder is
/// the first one, or when no App uses another App, a table or a service.
pub(crate) fn with_repository(
    mut levels: Vec<Level>,
    now: &CoreMap,
    before: Option<&Map>,
    changed: Option<&Changed>,
) -> Vec<Level> {
    let in_root = |app: &StableName| now.tree.folders.get(app).is_none_or(|path| path == ".");
    if page_home(now).is_some_and(|app| in_root(&app)) {
        return levels;
    }
    let Some(level) = levels.iter_mut().find(|level| level.open.is_none()) else {
        return levels;
    };
    let index = MapLevels::new(&now.map, None);
    let old = before.map(|before| MapLevels::new(before, None));
    let first = first_level(&index, old.as_ref());
    let old = old.map(|old| first_level(&old, None));
    let apps = Apps::new(now, before, &first);
    if !apps.has_picture() {
        return levels;
    }
    let make = |changed, all| make(&apps, level, old.as_ref(), changed, all);
    let mut best = make(None, false);
    let request = best.request.as_ref();
    let hidden = request.and_then(|own| own.repository.as_ref());
    if hidden.is_some_and(|own| !own.hidden.is_empty()) {
        best.in_full = Some(Box::new(make(None, true)));
    }
    if changed.is_some() {
        let own = make(changed, false);
        if own.request != best.request {
            best.in_change = Some(Box::new(own));
        }
    }
    *level = best;
    levels
}

fn make(
    apps: &Apps,
    level: &Level,
    old: Option<&Level>,
    changed: Option<&Changed>,
    all: bool,
) -> Level {
    let before: BTreeSet<_> = old
        .iter()
        .flat_map(|old| &old.lines)
        .map(|line| (line.from.clone(), line.to.clone()))
        .collect();
    let (items, mut own) = apps.items(&before, changed, all);
    let found = apps.lines(&items, &before, changed);
    own.between = found.between;
    own.folders = apps.folders();
    own.services = apps.services();
    own.users = apps.users_below();
    let mut boxes: BTreeMap<StableName, PictureBox> = BTreeMap::new();
    for item in super::all_items(&items) {
        boxes.insert(
            item.part.clone(),
            PictureBox {
                part: item.part.clone(),
                band: Band::Code,
                removed: item.removed,
                outside: false,
            },
        );
    }
    for item in apps
        .first
        .boxes
        .iter()
        .filter(|own| !apps.is_app(&own.part))
    {
        let band = match item.outside || item.band == Band::Job {
            true => Band::UsedByLevel,
            false => item.band,
        };
        let own = PictureBox {
            band,
            ..item.clone()
        };
        boxes.insert(item.part.clone(), own);
    }
    let (lines, looks): (Vec<_>, Vec<LineLook>) = found.lines.into_values().unzip();
    let mut facts = apps.first.facts;
    facts.relations = shown_lines(&lines, &looks);
    let (notes, lists) = apps.notes();
    Level {
        parts: apps.first.parts.clone(),
        boxes: boxes.into_values().collect(),
        lines,
        facts,
        request: Some(Request {
            items,
            lines: looks,
            before: found.before,
            notes,
            lists,
            repository: Some(own),
            ..Request::default()
        }),
        ..level.clone()
    }
}

/// True for a store or a service.
fn is_outside(role: Role) -> bool {
    matches!(role, Role::Data | Role::Outside)
}

/// True for the row of a library.
pub(super) fn is_library(item: &Item) -> bool {
    item.look == super::Look::Small
}
