//! The boxes at the two ends of a relation: a relation of a part inside a
//! folder is a relation of the box of this folder (33c, 33d).

use std::collections::BTreeMap;

use ikarita_model::{Map, Part, Relation, Role, StableName};

use super::level::{Maker, Pair};
use super::source::inside;
use super::{Column, FlowBox};
use crate::request::app_of;

/// An end of a relation in the picture.
enum End {
    Box(StableName),
    /// The App itself: its manifest.
    App,
    Outside(StableName),
}

pub(super) fn find<'m>(map: &'m Map, name: &StableName) -> Option<&'m Part> {
    let at = map.parts.binary_search_by(|part| part.name.cmp(name));
    at.ok().map(|at| &map.parts[at])
}

impl Maker<'_> {
    /// The boxes that only the compared map has.
    pub(super) fn removed(&self) -> Vec<FlowBox> {
        let parts = self.before.iter().flat_map(|before| &before.parts);
        let gone = parts.filter(|part| {
            part.parent.as_ref() == Some(&self.flow.app)
                && part.role == Role::Inside
                && !part.is_folder_part()
                && find(&self.now.map, &part.name).is_none()
        });
        gone.map(|part| {
            let path = part.code.path.as_str();
            let folder = path.rsplit_once('/').map(|(folder, _)| folder);
            let module = folder
                .filter(|folder| path.ends_with("/mod.rs") || *folder == part.name.key())
                .map(|folder| format!("{folder}/"));
            let path = module.unwrap_or_else(|| path.to_owned());
            // As the other boxes of a module: `internal/stock/`.
            let is_module = !self.flow.name.ends_with('/');
            let own = is_module.then(|| inside(&self.flow.source, &path));
            let last = path.trim_end_matches('/').rfind('/').map_or(0, |at| at + 1);
            FlowBox {
                part: part.name.clone(),
                name: own.flatten().unwrap_or(&path[last..]).to_owned(),
                column: Column::Helper,
                urls: 0,
                kind: String::new(),
                aside: None,
                lines: Vec::new(),
                small: String::new(),
                calls: false,
                removed: true,
            }
        })
        .collect()
    }

    /// The box of a part of a map, or of the file of the App with the fact.
    fn end(&self, map: &Map, relation: &Relation, name: &StableName) -> Option<End> {
        // The files of a found line are the ones of its start.
        let is_split = self.flow.split.as_ref() == Some(name) && relation.from == *name;
        if *name == self.flow.app || is_split {
            let mut files = relation
                .found
                .iter()
                .map(|found| format!("file:{}", found.place.path));
            let homes = &self.flow.homes;
            let home = files.find_map(|file| homes.get(&StableName::from_text(&file)));
            return Some(home.map_or(End::App, |home| End::Box(home.clone())));
        }
        if self
            .flow
            .browser
            .as_ref()
            .is_some_and(|browser| browser.part == *name)
        {
            return Some(End::Box(name.clone()));
        }
        let mut at = find(map, name)?;
        for _ in 0..map.parts.len() {
            if let Some(home) = self.flow.homes.get(&at.name) {
                return Some(End::Box(home.clone()));
            }
            match &at.parent {
                Some(parent) if *parent == self.flow.app => {
                    let is_gone = find(&self.now.map, &at.name).is_none();
                    return is_gone.then(|| End::Box(at.name.clone()));
                }
                Some(parent) => at = find(map, parent)?,
                None => break,
            }
        }
        let top = app_of(map, name).map_or(name, |app| &app.name);
        (*top != self.flow.app && !self.is_at_top(top)).then(|| End::Outside(top.clone()))
    }

    /// True for a part in a folder at the top of the App: this folder has
    /// its own box, so the part is there one time (33a, rule 1).
    fn is_at_top(&self, name: &StableName) -> bool {
        let folders = &self.now.tree.folders;
        let home = folders.get(&self.flow.app).map_or(".", String::as_str);
        let path = folders.get(name);
        path.is_some_and(|path| {
            path != "." && (home == "." || path.starts_with(&format!("{home}/")))
        })
    }

    pub(super) fn pairs<'m>(
        &self,
        map: &'m Map,
        source: &StableName,
    ) -> BTreeMap<Pair, Vec<&'m Relation>> {
        let mut pairs: BTreeMap<Pair, Vec<&Relation>> = BTreeMap::new();
        for relation in &map.relations {
            let ends =
                self.end(map, relation, &relation.from)
                    .zip(self.end(map, relation, &relation.to));
            let pair = match ends {
                Some((End::Box(a) | End::Outside(a), End::Box(b)))
                | Some((End::Box(a), End::Outside(b))) => (a, b),
                Some((End::App, End::Outside(b))) => (source.clone(), b),
                Some((End::Outside(a), End::App)) => (a, source.clone()),
                _ => continue,
            };
            if pair.0 != pair.1 {
                pairs.entry(pair).or_default().push(relation);
            }
        }
        pairs
    }
}
