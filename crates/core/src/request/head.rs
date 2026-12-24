//! The top folders of a picture (33a, D759): each folder at the top of the
//! App, or of the repository, has a box; one with no part gets a quiet box.

use ikarita_model::{Map, Part, Role, StableName};

use super::Item;
use crate::levels::{FOLDER_PREFIX, LevelPicture, home_open};
use crate::tree::{PartTree, TopFolder, TreeFacts};

impl LevelPicture {
    /// The picture of an App or of the repository with its quiet boxes from
    /// the rows of the list, and with the number of its files in the head of
    /// an App with a request. The other pictures do not change.
    #[must_use]
    pub fn with_top(mut self, map: &Map, facts: &TreeFacts, tree: &PartTree) -> Self {
        let find = |name| {
            let at = map.parts.binary_search_by(|part| part.name.cmp(name));
            at.ok().map(|at| &map.parts[at])
        };
        let is_root = |app: &StableName| facts.folders.get(app).is_none_or(|folder| folder == ".");
        let folder = match &self.open {
            // The page opens the only App: when it is the root folder, its
            // picture has the same folders (D774).
            None if home_open(map).is_some_and(|app| is_root(&app)) => return self,
            None => ".",
            Some(open) => {
                let is_app = find(open).is_some_and(|part| part.role == Role::App);
                match facts.folders.get(open).filter(|_| is_app) {
                    Some(folder) => folder.as_str(),
                    None => return self,
                }
            }
        };
        let top = tree.top(folder);
        let drawn: Vec<(&Part, &str)> = self
            .boxes
            .iter()
            .filter_map(|item| Some((find(&item.part)?, item.band.is_outside())))
            .filter_map(|(part, outside)| {
                let folder = facts.folders.get(&part.name).map(String::as_str);
                // The path of another box outside the level is no folder of it.
                Some((
                    part,
                    folder.or((!outside).then_some(part.code.path.as_str()))?,
                ))
            })
            .collect();
        // A top folder with a part has the name of its row too.
        if let Some(request) = &mut self.request {
            for item in &mut request.items {
                let path = facts.folders.get(&item.part);
                let row =
                    |row: &&TopFolder| path.is_some_and(|path| rows_of(row).any(|r| r == path));
                if let (false, Some(folder)) = (item.is_big(), top.folders.iter().find(row)) {
                    item.name.clone_from(&folder.name);
                    item.text = Some(folder.text.clone());
                }
            }
        }
        if let Some(request) = &mut self.request {
            only_listed(&mut request.items, facts, tree);
        }
        self.quiet = top
            .folders
            .into_iter()
            .filter(|folder| {
                let is_folder = |name: &str| {
                    let path = name.strip_prefix(FOLDER_PREFIX);
                    path.is_some_and(|path| rows_of(folder).any(|row| row == path))
                };
                !self.boxes.iter().any(|item| is_folder(item.part.as_str()))
                    && !drawn.iter().any(|(part, path)| has_box(folder, part, path))
            })
            .collect();
        if self.request.is_some()
            && !top.files.is_empty()
            && let Some(head) = &mut self.head
            && let Some(at) = head.rfind(" · ")
        {
            let count = top.files.len();
            let files = if count == 1 { "file" } else { "files" };
            head.truncate(at);
            head.push_str(&format!(" · {count} {files} at the top"));
        }
        self
    }
}

/// A row of a frame that the list does not name goes away: a page that leaves
/// the computer names no file that is in no commit (D757).
fn only_listed(items: &mut [Item], facts: &TreeFacts, tree: &PartTree) {
    for item in items {
        if let Some(folder) = facts.folders.get(&item.part)
            && !item.rows.is_empty()
        {
            let top = tree.top(folder);
            let is_listed = |name: &str| match name.strip_suffix('/') {
                Some(_) => top.folders.iter().any(|f| f.name.starts_with(name)),
                None => top.files.iter().any(|file| file == name),
            };
            item.rows.retain(|row| is_listed(&row.name));
        }
        only_listed(&mut item.items, facts, tree);
    }
}

/// True when the box of a part is the box of the top folder: the part is a
/// folder of the row, or its label starts with the name of the folder.
fn has_box(folder: &TopFolder, part: &Part, path: &str) -> bool {
    let above = folder.path.len() + 1 - folder.name.len();
    let first = folder.name.split('/').next().unwrap_or_default();
    let is_below = path
        .get(above..)
        .and_then(|rest| rest.strip_prefix(first))
        .is_some_and(|rest| rest.starts_with('/'));
    rows_of(folder).any(|row| row == path)
        || (is_below
            && path.starts_with(&folder.path[..above])
            && part.label.starts_with(&format!("{first}/")))
}

/// The paths of the folders in one row: `.github`, `.github/workflows`.
fn rows_of(folder: &TopFolder) -> impl Iterator<Item = &str> {
    let above = folder.path.len() + 1 - folder.name.len();
    let steps = folder.name.match_indices('/');
    steps.map(move |(at, _)| &folder.path[..above + at])
}
