//! What a page or a share that leaves the computer can name (D757, D780):
//! the files that are in no commit, without the ones that a part of code
//! comes from. The map that leaves is made from the tree without them, so
//! no path, no count and no line can come from such a file.

use std::collections::BTreeSet;

use ikarita_core::CoreMap;
use ikarita_git::StatusEntry;
use ikarita_model::{
    CONFIG_FOLDER, CONTENT_FOLDER, Part, Role, STATIC_FOLDER, StableName, TEMPLATE_FOLDER,
};

use crate::history::links::place_paths;

/// The files by which a reader finds an App. Their names are the same in
/// each repository, so they say nothing, and without them the map that
/// leaves would lose the App.
const MANIFESTS: [&str; 13] = [
    "Cargo.toml",
    "Gemfile",
    "artisan",
    "composer.json",
    "config.ru",
    "go.mod",
    "go.work",
    "manage.py",
    "package.json",
    "pyproject.toml",
    "setup.py",
    "wrangler.jsonc",
    "wrangler.toml",
];

/// True when git has the file in no commit.
#[must_use]
pub fn is_in_no_commit(entry: &StatusEntry) -> bool {
    matches!(entry.index, b'?' | b'A' | b'R' | b'C') || entry.worktree == b'A'
}

/// True for a part whose files the page lists: it comes from its folder.
fn lists_files(part: &Part) -> bool {
    [
        CONFIG_FOLDER,
        CONTENT_FOLDER,
        STATIC_FOLDER,
        TEMPLATE_FOLDER,
    ]
    .iter()
    .any(|kind| part.kind.as_str() == kind.value)
}

/// The files that a page that leaves the computer must not name.
#[must_use]
pub fn hidden(now: &CoreMap, status: &[StatusEntry]) -> BTreeSet<String> {
    let mut hidden: BTreeSet<String> = status
        .iter()
        .filter(|entry| is_in_no_commit(entry))
        .filter_map(|entry| String::from_utf8(entry.path.clone()).ok())
        .filter(|path| {
            let name = path.rsplit('/').next().unwrap_or(path);
            !MANIFESTS.contains(&name) && path != "config/application.rb"
        })
        .collect();
    let new = hidden.clone();
    for part in &now.map.parts {
        let path = &part.code.path;
        // A package with a file in a commit does not come from the new file.
        let is_from_it =
            || part.role == Role::App || own_files(now, &part.name).all(|file| new.contains(file));
        if new.contains(path) && part.role.is_code() && !lists_files(part) && is_from_it() {
            hidden.remove(path);
        }
    }
    hidden
}

fn own_files<'m>(now: &'m CoreMap, part: &StableName) -> impl Iterator<Item = &'m str> {
    let found = now.contents.binary_search_by(|item| item.part.cmp(part));
    found
        .ok()
        .into_iter()
        .flat_map(|at| &now.contents[at].files)
        .map(|file| file.path.as_str())
}

/// True when something in the map comes from a hidden file: a file of a
/// folder part, a place, or a value that names it. Else the map that
/// leaves is the map of now.
#[must_use]
pub fn touches(now: &CoreMap, hidden: &BTreeSet<String>) -> bool {
    let places = place_paths(&now.map);
    let in_place = || hidden.iter().any(|path| places.contains(path.as_str()));
    let in_folder = || {
        let folders = now.map.parts.iter().filter(|part| lists_files(part));
        folders
            .flat_map(|part| own_files(now, &part.name))
            .any(|file| hidden.contains(file))
    };
    let in_value = || {
        let facts = now.map.parts.iter().flat_map(|part| &part.facts);
        facts
            .flat_map(|fact| fact.value.split([' ', ',', '`', ':']))
            .any(|word| hidden.contains(word))
    };
    !hidden.is_empty() && (in_place() || in_folder() || in_value())
}
