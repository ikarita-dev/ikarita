//! The folders of the map of now in the page (20a, "The data").

use ikarita_core::{Folder, part_folder};
use ikarita_model::{Map, Part, Role, StableName};
use serde::Serialize;

/// `{ name, path, label, holder, items, relations }` (20a, "The data"):
/// `relations` is the number of relations between the parts inside.
#[derive(Serialize)]
pub struct FolderData<'a> {
    name: &'a StableName,
    path: &'a str,
    label: &'a str,
    holder: Option<&'a StableName>,
    items: &'a [StableName],
    relations: usize,
}

impl<'a> FolderData<'a> {
    #[must_use]
    pub fn of(folder: &'a Folder, now: &Map) -> Self {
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
