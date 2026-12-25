//! The parts of a request that two readers know together (33b): the folder
//! of the templates goes into the folder that another reader made, and a
//! page of another reader gets its line and its station.

use std::collections::HashMap;

use ikarita_model::{
    CONFIG_FOLDER, FactKind, PartFact, ROUTE_FILE, Role, StableName, Station, TEMPLATE_FOLDER,
};

use crate::merge::Use;
use crate::run::ReaderFacts;

fn folder(part: &PartFact) -> Option<&str> {
    part.folder.as_ref().map(|folder| folder.as_str())
}

/// The path below a folder, or `None` when it is not below it.
fn below<'p>(folder: &str, path: &'p str) -> Option<&'p str> {
    if folder == "." {
        return Some(path);
    }
    path.strip_prefix(folder)?.strip_prefix('/')
}

/// The App that holds a part.
fn app_of<'a>(
    parts: &HashMap<&StableName, &'a PartFact>,
    mut part: &'a PartFact,
) -> Option<&'a StableName> {
    for _ in 0..=parts.len() {
        if part.role == Role::App {
            return Some(&part.name);
        }
        part = parts.get(part.parent.as_ref()?)?;
    }
    None
}

/// Moves each folder of templates, settings or routes under the deepest
/// folder part of its App that holds it: `resources/views/` is in
/// `resources/`, whatever reader found `resources/` (33a, rule 1).
pub(crate) fn nest(all: &mut [ReaderFacts]) {
    let moves: Vec<(StableName, StableName, String)> = {
        let parts: HashMap<&StableName, &PartFact> = all
            .iter()
            .flat_map(|facts| &facts.facts.parts)
            .map(|part| (&part.name, part))
            .collect();
        let kinds = [TEMPLATE_FOLDER.value, CONFIG_FOLDER.value, ROUTE_FILE.value];
        let mut moves = Vec::new();
        for part in parts.values() {
            let of_app = |up: &StableName| parts.get(up).is_some_and(|up| up.role == Role::App);
            if !kinds.contains(&part.kind.as_str()) || !part.parent.as_ref().is_some_and(of_app) {
                continue;
            }
            let path = part.name.key();
            let own = part.parent.as_ref();
            // A program in the folder of the App (D440) holds only its own.
            let of_app = own.and_then(|own| folder(parts.get(own)?));
            let up = parts
                .values()
                .filter(|up| up.name != part.name && up.role == Role::Inside)
                .filter(|up| app_of(&parts, up) == own && folder(up) != of_app)
                .filter_map(|up| Some((below(folder(up)?, path)?, &up.name)))
                .min_by_key(|(rest, name)| (rest.len(), *name));
            if let Some((rest, up)) = up {
                moves.push((part.name.clone(), up.clone(), rest.to_owned()));
            }
        }
        moves
    };
    for part in all.iter_mut().flat_map(|facts| &mut facts.facts.parts) {
        if let Some((_, up, label)) = moves.iter().find(|(name, _, _)| *name == part.name) {
            part.parent = Some(up.clone());
            label.clone_into(&mut part.label);
        }
    }
}

/// The lines to the pages and the scripts that another reader has, and the
/// station of their folder.
pub(crate) fn shown(all: &mut [ReaderFacts]) -> Vec<Use> {
    let facts: Vec<_> = all
        .iter_mut()
        .flat_map(|facts| std::mem::take(&mut facts.facts.shown))
        .collect();
    let mut uses = Vec::new();
    for fact in facts {
        let mut deepest: Option<(usize, StableName)> = None;
        for part in all.iter_mut().flat_map(|facts| &mut facts.facts.parts) {
            let Some(own) = folder(part).map(str::to_owned) else {
                continue;
            };
            let station = match fact.fact {
                FactKind::LoadsScript => Station::Browser,
                _ => Station::Page,
            };
            if own == fact.root && !part.stations.contains(&station) {
                part.stations.push(station);
                part.stations.sort_unstable();
            }
            // Only a folder of these files, not the App.
            let in_root = own == fact.root || below(&fact.root, &own).is_some();
            if in_root
                && let Some(rest) = below(&own, &fact.path)
                && deepest
                    .as_ref()
                    .is_none_or(|(least, _)| rest.len() < *least)
            {
                deepest = Some((rest.len(), part.name.clone()));
            }
        }
        uses.extend(deepest.map(|(_, to)| Use {
            from: fact.from,
            to,
            fact: fact.fact,
            place: fact.place,
            name: Some(fact.name),
        }));
    }
    uses
}
