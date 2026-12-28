//! The pictures below an App with a request (33a, "One level deeper"): a
//! folder outside the picture shows its complete path, and the lines to the
//! settings show only with their box.

use std::collections::BTreeSet;

use ikarita_model::{FactKind, Map, Part, Role, StableName, Station};

use crate::levels::{Level, LevelPicture};
use crate::places::{LevelPlaces, places};
use crate::tree::{PartTree, TreeFacts};

fn find<'a>(map: &'a Map, name: &StableName) -> Option<&'a Part> {
    let at = map.parts.binary_search_by(|part| part.name.cmp(name));
    at.ok().map(|at| &map.parts[at])
}

/// The App that holds a part, or the part itself.
pub(crate) fn app_of<'a>(map: &'a Map, name: &StableName) -> Option<&'a Part> {
    let mut part = find(map, name)?;
    for _ in 0..map.parts.len() {
        if part.role == Role::App {
            return Some(part);
        }
        part = find(map, part.parent.as_ref()?)?;
    }
    None
}

/// The Apps with a way in and with the code that answers.
pub(crate) fn apps_that_answer(map: &Map) -> Vec<&StableName> {
    let with = |station: Station| -> BTreeSet<&StableName> {
        let own = map.parts.iter();
        own.filter(|part| part.stations.contains(&station))
            .filter_map(|part| Some(&app_of(map, &part.name)?.name))
            .collect()
    };
    let answers = with(Station::Answer);
    with(Station::WayIn)
        .into_iter()
        .filter(|app| answers.contains(app))
        .collect()
}

/// The Apps with a station.
fn apps_with_request(map: &Map) -> BTreeSet<&StableName> {
    map.parts
        .iter()
        .filter(|part| !part.stations.is_empty())
        .filter_map(|part| Some(&app_of(map, &part.name)?.name))
        .collect()
}

/// Gives each folder outside the picture its path from the App.
fn name_folders(picture: &mut LevelPicture, facts: &TreeFacts, app: &StableName) {
    let above = facts.folders.get(app).filter(|folder| *folder != ".");
    for (part, label, _) in &mut picture.outside {
        let Some(path) = facts.folders.get(part) else {
            continue;
        };
        let own = above.and_then(|above| path.strip_prefix(above.as_str())?.strip_prefix('/'));
        *label = format!("{}/", own.unwrap_or(path));
    }
}

impl Level {
    /// The places of the level on the page (20b, 33a). `tree` are the rows
    /// of the list of the same page.
    #[must_use]
    pub fn page_places(
        &self,
        map: &Map,
        facts: &TreeFacts,
        repository: &str,
        tree: &PartTree,
    ) -> LevelPlaces {
        let mut picture = self.page_picture(map, repository);
        let app = self.open.as_ref().and_then(|open| app_of(map, open));
        let app = app.filter(|_| self.request.is_none());
        let Some(app) = app.filter(|app| apps_with_request(map).contains(&app.name)) else {
            let mut picture = picture.with_top(map, facts, tree);
            let more = self.more_outside;
            if let (1.., Some(head)) = (more.count + more.changed, &mut picture.head) {
                head.push_str(&format!(" · {} more outside, in the list", more.count));
                if more.changed > 0 {
                    head.push_str(&format!(", {} changed", more.changed));
                }
            }
            return places(&picture);
        };
        name_folders(&mut picture, facts, &app.name);
        let picture = picture.with_top(map, facts, tree);
        let mut placed = places(&picture);
        for (part, label, _) in &picture.outside {
            if facts.folders.contains_key(part)
                && let Some(place) = placed.boxes.iter_mut().find(|place| &place.part == part)
            {
                place.name = Some(label.clone());
            }
        }
        let only_settings = |from: &StableName, to: &StableName| {
            let at = map
                .relations
                .binary_search_by(|relation| (&relation.from, &relation.to).cmp(&(from, to)));
            at.is_ok_and(|at| {
                let found = &map.relations[at].found;
                found
                    .iter()
                    .all(|found| found.fact == FactKind::UsesSetting)
            })
        };
        for (line, place) in self.lines.iter().zip(&mut placed.lines) {
            place.quiet = line
                .behind
                .iter()
                .all(|key| only_settings(&key.from, &key.to));
        }
        placed
    }
}
