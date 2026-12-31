//! The top folders of a picture (33a, D759): each folder at the top of the
//! App, or of the repository, has a box; one with no part gets a quiet box.

use std::collections::BTreeSet;

use ikarita_model::{Map, Part, Role, StableName, Station};

use super::numbers::count;
use super::{Item, Look};
use crate::flow::FlowPicture;
use crate::levels::{Band, FOLDER_PREFIX, Holder, LevelPicture, home_open};
use crate::places::{BESIDE, PART_OF};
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
        let is_repository = {
            let own = self.request.as_ref();
            own.is_some_and(|own| own.repository.is_some())
        };
        let own = self.request.as_mut().filter(|_| !is_repository);
        if let Some(request) = own {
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
        let own = self.request.as_mut().filter(|_| !is_repository);
        if let Some(request) = own {
            for item in &mut request.items {
                add_urls_in(facts, item);
                find_arrivals(facts, item);
            }
        }
        // The picture of a module says itself which folders it shows (33e).
        let is_module = self.flow.as_ref().is_some_and(FlowPicture::is_module);
        let carried = |folder: &TopFolder| {
            let part = folder.part.and_then(|at| map.parts.get(at));
            part.map(|part| &part.name)
        };
        let is_beside = |name: &StableName| {
            let mut boxes = self.boxes.iter();
            boxes.any(|item| item.band == Band::Beside && item.part == *name)
        };
        // A folder of code with no box of its own: a box of its data does not
        // stand for it (33k).
        let is_code = |folder: &TopFolder| {
            let part = folder.part.and_then(|at| map.parts.get(at));
            self.flow.is_some()
                && part.is_some_and(|part| {
                    part.role == Role::Inside && !drawn.iter().any(|(own, _)| own.name == part.name)
                })
        };
        self.quiet = top
            .folders
            .iter()
            .filter(|folder| {
                !is_repository || !drawn.iter().any(|(_, path)| is_below(folder, path))
            })
            .filter(|folder| {
                let is_folder = |name: &str| {
                    let path = name.strip_prefix(FOLDER_PREFIX);
                    path.is_some_and(|path| rows_of(folder).any(|row| row == path))
                };
                !self.boxes.iter().any(|item| is_folder(item.part.as_str()))
                    // The row of `src/` is the crate of the root folder (D839).
                    && (is_module
                        || is_code(folder)
                        || !drawn.iter().any(|(part, path)| {
                            has_box(folder, part, path) || carried(folder) == Some(&part.name)
                        }))
                    && !drawn
                        .iter()
                        .any(|(part, path)| is_beside(&part.name) && has_box(folder, part, path))
            })
            .cloned()
            .collect();
        // The rows of an open crate are the files of its `src/`.
        let inside = self.request.as_ref().and_then(|own| own.inside.as_ref());
        if let Some(app) = self
            .open
            .as_ref()
            .and_then(find)
            .filter(|_| inside.is_some())
        {
            self.quiet
                .retain(|folder| !is_below(folder, &app.code.path));
        }
        if let Some(flow) = &self.flow {
            flow.name_tops(folder, &mut self.quiet);
        } else if self.request.is_none() {
            self.holder = self.holder_of(&drawn, &top.folders);
            let holder = self.holder.as_ref().map(|holder| &holder.folder);
            self.quiet.retain(|folder| Some(folder) != holder);
        }
        // The name of the open App is above the picture (D874).
        if let Some(app) = self.open.as_ref().and_then(find) {
            let long = format!("part of {} {}", app.word, app.label);
            for folder in self.quiet.iter_mut().filter(|own| own.text == long) {
                folder.text = format!("{PART_OF}{}", app.word);
                folder.is_counted = true;
            }
        }
        if self.request.is_some() {
            for folder in &mut self.quiet {
                if let Some(urls) = urls_in(facts, &folder.path) {
                    add_urls_to(folder, &urls);
                }
            }
        }
        if (self.request.is_some() || self.flow.is_some())
            && !is_repository
            && self.request.as_ref().is_none_or(|own| own.inside.is_none())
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

    /// The quiet folder that holds the parts of the picture: `src/` of a
    /// crate, whose modules have no `src/` in their names. It is open around
    /// them, not a box beside them (33c, D839). Two such folders stay quiet.
    fn holder_of(&self, drawn: &[(&Part, &str)], top: &[TopFolder]) -> Option<Holder> {
        let mut code = self.boxes.iter().filter(|item| item.band == Band::Code);
        let is_in = |folder: &TopFolder, name: &StableName| {
            let found = drawn.iter().find(|(part, _)| &part.name == name);
            found.is_some_and(|(_, path)| is_below(folder, path))
        };
        let mut holders = self.quiet.iter().filter(|folder| {
            let mut code = code.clone();
            code.any(|item| is_in(folder, &item.part))
        });
        let folder = holders.next().filter(|_| holders.next().is_none())?;
        // The map of now has no path of a removed part: only the name of a
        // folder says that it is somewhere else.
        let is_beside = |name: &StableName| {
            let others = top.iter().filter(|other| *other != folder);
            others.flat_map(rows_of).any(|row| {
                let rest = name.key().strip_prefix(row);
                rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
            })
        };
        let parts = code
            .by_ref()
            .filter(|item| is_in(folder, &item.part) || (item.removed && !is_beside(&item.part)))
            .map(|item| item.part.clone())
            .collect();
        Some(Holder {
            folder: folder.clone(),
            parts,
        })
    }
}

/// `345 URLs`: the ones that the files of a folder declare, for example the
/// plugins of an App. The way in has only the number of its own.
pub(super) fn urls_in(facts: &TreeFacts, folder: &str) -> Option<String> {
    let is_below = |path: &str| {
        let rest = path.strip_prefix(folder);
        rest.is_some_and(|rest| rest.starts_with('/'))
    };
    let files = facts.urls.iter().filter(|(path, _)| is_below(path));
    let urls: BTreeSet<&String> = files.flat_map(|(_, urls)| urls).collect();
    (!urls.is_empty()).then(|| count(urls.len(), "URL", "URLs"))
}

/// Adds the number to the reason of a quiet folder: `part of the Laravel app
/// · 1 URL`. It replaces another number, such as `214 parts inside`.
pub(super) fn add_urls_to(folder: &mut TopFolder, urls: &str) {
    let has_reason = !folder.is_counted || folder.text.starts_with(PART_OF);
    folder.text = match has_reason && !folder.text.is_empty() {
        true => format!("{}{BESIDE}{urls}", folder.text),
        false => urls.to_owned(),
    };
    folder.is_counted = true;
}

/// Gives the number to each closed box with a folder that declares URLs. The
/// way in and the code that answers have numbers of their own.
fn add_urls_in(facts: &TreeFacts, item: &mut Item) {
    if item.whole {
        return;
    }
    for item in &mut item.items {
        add_urls_in(facts, item);
    }
    let is_said = [Station::WayIn, Station::Answer];
    if item.look == Look::Frame || is_said.iter().any(|own| item.stations.contains(own)) {
        return;
    }
    let folder = facts.folders.get(&item.part);
    let Some(urls) = folder.and_then(|folder| urls_in(facts, folder)) else {
        return;
    };
    item.text = Some(match item.text.as_deref().filter(|_| item.is_big()) {
        // The names of the tables have no room beside it.
        Some(text) => format!("{urls} · {}", text.split(": ").next().unwrap_or(text)),
        None => urls,
    });
}

/// Finds the outermost large boxes and open folders whose files declare URLs,
/// and that hold neither the way in nor the code that answers: a request
/// comes to them too (33a, D1074).
fn find_arrivals(facts: &TreeFacts, item: &mut Item) {
    if item.whole || !item.is_big() {
        return;
    }
    let is_said = [Station::WayIn, Station::Answer];
    if is_said.iter().any(|own| item.stations.contains(own)) {
        for item in &mut item.items {
            find_arrivals(facts, item);
        }
        return;
    }
    let folder = facts.folders.get(&item.part);
    item.declares = folder.is_some_and(|folder| urls_in(facts, folder).is_some());
}

fn is_below(folder: &TopFolder, path: &str) -> bool {
    let rest = path.strip_prefix(folder.path.as_str());
    rest.is_some_and(|rest| rest.starts_with('/'))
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
