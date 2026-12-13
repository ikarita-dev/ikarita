//! The files of each part (07a, "The files"; 02b, "The files of a part";
//! D126): the files that are never owned, the own files, the other files
//! by the deepest folder, and the order.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{Kind, NAME, PartFact, StableName};

/// The skipped folders of 03a, besides each name that starts with `.`.
const SKIPPED: &[&str] = &["testdata", "node_modules", "target", "vendor"];

/// The order of the kinds on the same folder (02b, D126).
fn rank(kind: Kind) -> u8 {
    match kind {
        Kind::GoPackage => 0,
        Kind::Module => 1,
        Kind::Crate => 2,
        Kind::GoModule => 3,
        Kind::D1 | Kind::R2 | Kind::Kv | Kind::Queue | Kind::DurableObject => 4,
    }
}

/// The folder of a file: `.` for a file in the root folder.
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// The files of the tree that no part owns (02b, step 1).
struct NeverOwned<'a> {
    not_owned: &'a HashSet<&'a str>,
    module_folders: HashSet<&'a str>,
    map_folder: String,
    ci_file: String,
}

impl NeverOwned<'_> {
    fn contains(&self, path: &str) -> bool {
        let file = path.rsplit('/').next().unwrap_or(path);
        let lower = file.to_ascii_lowercase();
        path.starts_with(&self.map_folder)
            || path == self.ci_file
            || self.not_owned.contains(path)
            || self.skipped(path)
            || file.starts_with('.')
            || lower.ends_with(".md")
            || lower.ends_with(".mdx")
            || file == "Cargo.lock"
            || file == "go.sum"
    }

    /// True when a folder of the path below the deepest module folder that
    /// holds it (or below the root, when none does) has a skipped name
    /// (03a). So a module folder with a skipped name is read normally.
    fn skipped(&self, path: &str) -> bool {
        let mut folder = folder_of(path);
        while folder != "." {
            if self.module_folders.contains(folder) {
                return false;
            }
            let name = folder.rsplit('/').next().unwrap_or(folder);
            if name.starts_with('.') || SKIPPED.contains(&name) {
                return true;
            }
            folder = folder_of(folder);
        }
        false
    }
}

/// The files of each part, in byte order, from the files of the tree,
/// the parts and the union of `notOwned` of all readers. Each part has an
/// item, also with no file.
pub(crate) fn owned_files(
    files: &[String],
    parts: &[&PartFact],
    not_owned: &HashSet<&str>,
) -> BTreeMap<StableName, Vec<String>> {
    let mut parts: Vec<&PartFact> = parts.to_vec();
    parts.sort_by(|a, b| a.name.cmp(&b.name));
    let never = NeverOwned {
        not_owned,
        module_folders: parts
            .iter()
            .filter(|part| part.kind == Kind::Module)
            .filter_map(|part| part.folder.as_ref().map(|folder| folder.as_str()))
            .collect(),
        map_folder: format!("docs/{NAME}/"),
        ci_file: format!(".github/workflows/{NAME}.yml"),
    };
    let ownable: HashSet<&str> = files
        .iter()
        .map(String::as_str)
        .filter(|path| !never.contains(path))
        .collect();
    let mut owner: HashMap<&str, &StableName> = HashMap::new();
    for part in &parts {
        for path in &part.own_files {
            if ownable.contains(path.as_str()) {
                owner.entry(path.as_str()).or_insert(&part.name);
            }
        }
    }
    // The candidate of each folder: the first by kind, then by stable
    // name (the parts are in byte order of stable name).
    let mut by_folder: HashMap<&str, &PartFact> = HashMap::new();
    for part in &parts {
        if let Some(folder) = &part.folder {
            by_folder
                .entry(folder.as_str())
                .and_modify(|best| {
                    if rank(part.kind) < rank(best.kind) {
                        *best = part;
                    }
                })
                .or_insert(part);
        }
    }
    for path in &ownable {
        if owner.contains_key(path) {
            continue;
        }
        if let Some(part) = deepest(path, &by_folder) {
            owner.insert(path, &part.name);
        }
    }
    let mut result: BTreeMap<StableName, Vec<String>> = parts
        .iter()
        .map(|part| (part.name.clone(), Vec::new()))
        .collect();
    for (path, name) in owner {
        if let Some(list) = result.get_mut(name) {
            list.push(path.to_owned());
        }
    }
    for list in result.values_mut() {
        list.sort();
    }
    result
}

/// The candidate with the deepest folder at or above the folder of the
/// file.
fn deepest<'a>(path: &str, by_folder: &HashMap<&str, &'a PartFact>) -> Option<&'a PartFact> {
    let mut folder = folder_of(path);
    loop {
        if let Some(part) = by_folder.get(folder) {
            return Some(part);
        }
        if folder == "." {
            return None;
        }
        folder = folder_of(folder);
    }
}

#[cfg(test)]
mod tests;
