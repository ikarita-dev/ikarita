//! The row of each part (12d, "The row of a part"; D753): the row of its
//! folder, or the row of its file. A part with no row is outside the
//! folder: a database, a service or a job.

use std::collections::{BTreeMap, HashSet};

use ikarita_model::{Map, Part, Role, StableName};

/// The parts of the rows, by the path of the row; the root folder is `.`.
#[derive(Debug, Default)]
pub(super) struct Homes<'m> {
    pub folders: BTreeMap<String, Vec<&'m Part>>,
    pub files: BTreeMap<String, Vec<&'m Part>>,
}

fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// The rows of the parts of a map, with the folders of its parts. A Rust
/// module can have the folder of its modules, which is not always on the
/// disk (`here`): then its row is its file.
pub(super) fn homes<'m>(
    map: &'m Map,
    folders: &BTreeMap<StableName, String>,
    here: &HashSet<&str>,
) -> Homes<'m> {
    let mut homes = Homes::default();
    for part in &map.parts {
        let folder = folders
            .get(&part.name)
            .filter(|folder| here.contains(folder.as_str()));
        match folder {
            Some(folder) => homes.folders.entry(folder.clone()).or_default().push(part),
            // A database, a service and a job have no folder.
            None if !part.role.is_code() => {}
            // The folder of a `mod.rs` is the module.
            None if part.span.is_none() && part.code.path.ends_with("/mod.rs") => homes
                .folders
                .entry(folder_of(&part.code.path).to_owned())
                .or_default()
                .push(part),
            None => homes
                .files
                .entry(part.code.path.clone())
                .or_default()
                .push(part),
        }
    }
    move_root_crate(map, &mut homes);
    homes
}

/// The code of a root crate is in `src/`: with modules, this folder is its
/// row (D167), because a click on the row of the repository shows level 1.
fn move_root_crate(map: &Map, homes: &mut Homes) {
    if homes.folders.contains_key("src") {
        return;
    }
    let Some(root) = homes.folders.get_mut(".") else {
        return;
    };
    let inside = |part: &Part| {
        map.parts
            .iter()
            .any(|p| p.parent.as_ref() == Some(&part.name))
    };
    let at = root.iter().position(|part| {
        part.role == Role::App && part.code.path.starts_with("src/") && inside(part)
    });
    if let Some(at) = at {
        let part = root.remove(at);
        homes.folders.insert("src".to_owned(), vec![part]);
    }
}

/// Puts the part of the row first. Two Apps of one folder are both rows
/// under it, so that none hides the other: then the row has no part.
pub(super) fn carrier<'m>(parts: &[&'m Part], file: bool) -> (Option<&'m Part>, Vec<&'m Part>) {
    let mut rest: Vec<&Part> = parts.to_vec();
    rest.sort_by(|a, b| (a.code.line, &a.name).cmp(&(b.code.line, &b.name)));
    let at = if file {
        // A module written inside a file is not the file.
        rest.iter().position(|part| part.span.is_none())
    } else {
        let apps = rest.iter().filter(|part| part.role == Role::App).count();
        match apps {
            0 => (!rest.is_empty()).then_some(0),
            1 => rest.iter().position(|part| part.role == Role::App),
            _ => None,
        }
    };
    let first = at.map(|at| rest.remove(at));
    (first, rest)
}
