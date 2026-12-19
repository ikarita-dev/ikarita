//! The folders of the map (20a, "Which folders become a box", D250,
//! D251): the folders of the repository that hold two or more Apps or
//! folder boxes, their holders, their items and their names `dir:<path>`.
//! A folder is not a part: the map data does not change.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Map, Part, Role, StableName};

/// The prefix of the name of a folder (20a, "The name of a folder"). No
/// reader declares the kind `dir` (03a), so no part has such a name.
pub const FOLDER_PREFIX: &str = "dir:";

/// One folder box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Folder {
    /// `dir:` and the path.
    pub name: StableName,
    /// The path from the root, with `/` between the names.
    pub path: String,
    /// The path from the folder of its holder, with a final `/`.
    pub label: String,
    /// The holder folder; `None` for the first picture.
    pub holder: Option<StableName>,
    /// The names of its items (Apps and folders), in byte order.
    pub items: Vec<StableName>,
}

/// The folders of one map of now, sorted by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Folders {
    pub list: Vec<Folder>,
}

impl Folders {
    /// The folder with this name.
    #[must_use]
    pub fn get(&self, name: &StableName) -> Option<&Folder> {
        self.list
            .binary_search_by(|folder| folder.name.cmp(name))
            .ok()
            .map(|at| &self.list[at])
    }

    /// The holder of a part of level 1, in this map or in a compared map
    /// (20a, "The change view"): for an App, the deepest folder that holds
    /// its folder and is not its folder; `None` for the first picture and
    /// for each other part of level 1.
    #[must_use]
    pub fn holder_of(&self, part: &Part) -> Option<&Folder> {
        if part.role != Role::App || part.parent.is_some() {
            return None;
        }
        let folder = part_folder(part);
        (1..folder.len())
            .rev()
            .find_map(|depth| self.by_path(&folder[..depth].join("/")))
    }

    fn by_path(&self, path: &str) -> Option<&Folder> {
        self.get(&folder_name(path))
    }

    /// The chain of folders from the first picture down to the holder of
    /// a part of level 1: the highest folder first.
    #[must_use]
    pub fn chain_of(&self, part: &Part) -> Vec<&Folder> {
        let mut chain = Vec::new();
        let mut next = self.holder_of(part);
        while let Some(folder) = next {
            chain.push(folder);
            next = folder.holder.as_ref().and_then(|name| self.get(name));
        }
        chain.reverse();
        chain
    }
}

/// The name of the folder at a path.
#[must_use]
pub fn folder_name(path: &str) -> StableName {
    StableName::from_text(&format!("{FOLDER_PREFIX}{path}"))
}

/// True for the name of a folder.
#[must_use]
pub fn is_folder(name: &StableName) -> bool {
    name.as_str().starts_with(FOLDER_PREFIX)
}

/// The names of the folders of a path of a file.
fn folder_of(file: &str) -> Vec<&str> {
    let mut names: Vec<&str> = file.split('/').collect();
    names.pop();
    names
}

/// The folder of a part (12d, D167): the folder that its stable name
/// gives (a Go module, a package of JavaScript), else the folder above the
/// last `src` of its root file (a crate), else the folder above `config`
/// for the root file `config/application.rb` (a Rails app, D429), else the
/// folder of its root file. Empty for the root folder.
#[must_use]
pub fn part_folder(part: &Part) -> Vec<&str> {
    let folder = folder_of(&part.code.path);
    let joined = folder.join("/");
    let key = part.name.key();
    if key == joined || (folder.is_empty() && key == ".") {
        return folder;
    }
    if part.code.path == "config/application.rb"
        || part.code.path.ends_with("/config/application.rb")
    {
        return folder[..folder.len() - 1].to_vec();
    }
    match folder.iter().rposition(|name| *name == "src") {
        Some(src) => folder[..src].to_vec(),
        None => folder,
    }
}

/// The folders of a map of now (20a, steps 1 to 5).
#[must_use]
pub fn folders(map: &Map) -> Folders {
    let apps: Vec<&Part> = map
        .parts
        .iter()
        .filter(|part| part.parent.is_none() && part.role == Role::App)
        .collect();
    let owned: BTreeSet<String> = apps.iter().map(|app| part_folder(app).join("/")).collect();
    // 1. The candidates.
    let mut candidates: BTreeSet<String> = BTreeSet::new();
    for app in &apps {
        let folder = part_folder(app);
        for depth in 1..folder.len() {
            let path = folder[..depth].join("/");
            if !owned.contains(&path) {
                candidates.insert(path);
            }
        }
    }
    // 2. The holder of each item: the deepest candidate strictly above.
    let deepest = |candidates: &BTreeSet<String>, names: &[&str]| -> Option<String> {
        (1..=names.len())
            .rev()
            .map(|depth| names[..depth].join("/"))
            .find(|path| candidates.contains(path))
    };
    // The holder of each item, by its name: an App or a candidate.
    let mut holder: BTreeMap<StableName, Option<String>> = BTreeMap::new();
    for app in &apps {
        let folder = part_folder(app);
        let above = &folder[..folder.len().saturating_sub(1)];
        holder.insert(app.name.clone(), deepest(&candidates, above));
    }
    for path in &candidates {
        let names: Vec<&str> = path.split('/').collect();
        let above = &names[..names.len() - 1];
        holder.insert(folder_name(path), deepest(&candidates, above));
    }
    // 3. A box needs two items; 4. no useless first step.
    while remove_one(&mut candidates, &mut holder, |candidates, holder| {
        prune_small(candidates, holder)
    }) {}
    while remove_one(&mut candidates, &mut holder, lone_top) {}
    let list = candidates
        .iter()
        .map(|path| {
            let name = folder_name(path);
            let up = holder.get(&name).cloned().flatten();
            let label = match &up {
                Some(up) => format!("{}/", &path[up.len() + 1..]),
                None => format!("{path}/"),
            };
            let items = holder
                .iter()
                .filter(|(_, item_holder)| item_holder.as_deref() == Some(path.as_str()))
                .map(|(item, _)| item.clone())
                .collect();
            Folder {
                name,
                path: path.clone(),
                label,
                holder: up.as_deref().map(folder_name),
                items,
            }
        })
        .collect();
    Folders { list }
}

/// The holders of the items: the path of the holder folder, `None` for the
/// first picture.
type Holders = BTreeMap<StableName, Option<String>>;

/// Finds one candidate to remove with `pick`, removes it and gives its
/// items to its holder. False when `pick` finds none.
fn remove_one(
    candidates: &mut BTreeSet<String>,
    holder: &mut Holders,
    pick: impl Fn(&BTreeSet<String>, &Holders) -> Option<String>,
) -> bool {
    let Some(path) = pick(candidates, holder) else {
        return false;
    };
    let name = folder_name(&path);
    let up = holder.remove(&name).flatten();
    for item_holder in holder.values_mut() {
        if item_holder.as_deref() == Some(path.as_str()) {
            item_holder.clone_from(&up);
        }
    }
    candidates.remove(&path);
    true
}

fn items_of(holder: &Holders, path: Option<&str>) -> usize {
    holder
        .values()
        .filter(|item_holder| item_holder.as_deref() == path)
        .count()
}

/// Step 3: the first candidate with fewer than 2 items, from the deepest
/// to the highest, then in byte order.
fn prune_small(candidates: &BTreeSet<String>, holder: &Holders) -> Option<String> {
    let mut order: Vec<&String> = candidates.iter().collect();
    order.sort_by_key(|path| std::cmp::Reverse(path.matches('/').count()));
    order
        .into_iter()
        .find(|path| items_of(holder, Some(path)) < 2)
        .cloned()
}

/// Step 4: the one folder of the first picture, when the first picture has
/// exactly one box of an App or a folder and it is a folder.
fn lone_top(_: &BTreeSet<String>, holder: &Holders) -> Option<String> {
    let mut top = holder
        .iter()
        .filter(|(_, item_holder)| item_holder.is_none());
    let (only, _) = top.next()?;
    if top.next().is_some() {
        return None;
    }
    only.as_str().strip_prefix(FOLDER_PREFIX).map(str::to_owned)
}

#[cfg(test)]
mod tests;
