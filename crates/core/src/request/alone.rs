//! The services and the stores that an App uses with no call that a reader
//! found (33a, D898): each one still has its box in the picture.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactKind, Map, Relation, Role, StableName};

use super::app_of;
use super::data::find;
use crate::levels::Level;

/// A relation of an App, or of a part in it, to an outside service, a
/// database or another store, with its number.
pub(super) type Uses<'m> = Vec<(usize, &'m Relation)>;

pub(super) fn uses<'m>(map: &'m Map, app: &StableName) -> Uses<'m> {
    let is_used = |name: &StableName| {
        find(map, name).is_some_and(|part| {
            // A folder of content is in the repository: it has its own box.
            matches!(part.role, Role::Outside | Role::Data) && !part.is_folder_part()
        })
    };
    let is_ours = |name: &StableName| app_of(map, name).is_some_and(|own| own.name == *app);
    let all = map.relations.iter().enumerate();
    all.filter(|(_, relation)| is_used(&relation.to) && is_ours(&relation.from))
        .collect()
}

/// The file that names each service with no line: `package in Gemfile`.
/// Else a person looks for a line that is not there.
pub(super) fn notes(level: &Level, uses: &Uses) -> BTreeMap<StableName, String> {
    let looks = level.request.iter().flat_map(|request| &request.lines);
    let shown = level.lines.iter().zip(looks);
    let shown = shown.filter(|(line, look)| !line.removed && !look.quiet);
    let ends: BTreeSet<&StableName> = shown.flat_map(|(line, _)| [&line.from, &line.to]).collect();
    let mut notes = BTreeMap::new();
    for (_, relation) in uses {
        // A store says it by itself: `package redis in Gemfile`.
        let mut drawn = level.boxes.iter().filter(|item| item.outside);
        let is_drawn = drawn.any(|item| item.part == relation.to);
        if !is_drawn || ends.contains(&relation.to) || notes.contains_key(&relation.to) {
            continue;
        }
        // The package of the App itself comes before the code of a quiet box.
        let own = uses.iter().filter(|(_, own)| own.to == relation.to);
        let found = own.flat_map(|(_, own)| own.found.iter().map(|found| (&own.from, found)));
        let is_manifest = |from: &StableName, fact: FactKind| {
            fact == FactKind::Package && Some(from) == level.open.as_ref()
        };
        let first = found.min_by_key(|(from, found)| !is_manifest(from, found.fact));
        if let Some((from, found)) = first {
            let path = found.place.path.as_str();
            let file = path.rsplit_once('/').map_or(path, |(_, file)| file);
            let word = if is_manifest(from, found.fact) {
                "package"
            } else {
                "named"
            };
            notes.insert(relation.to.clone(), format!("{word} in {file}"));
        }
    }
    notes
}
