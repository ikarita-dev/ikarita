//! The files of each part (07a, "The files"; 02b, "The files of a part";
//! D126): the files that are never owned, the own files, the other files
//! by the deepest folder, and the order.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{NAME, PartFact, Role, StableName};

use crate::folder_parts::{is_content, is_static};

/// The skipped folders of 03a, besides each name that starts with `.`.
const SKIPPED: &[&str] = &["testdata", "node_modules", "target", "vendor"];

/// The order of the roles on the same folder (02b, D126): the inner part
/// first. Two parts with the same role are in byte order of stable name.
fn rank(role: Role) -> u8 {
    match role {
        Role::Inside => 0,
        Role::App => 1,
        Role::Data | Role::Outside | Role::Job => 2,
    }
}

/// The folder of a file: `.` for a file in the root folder.
fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// The files of the tree that no part owns (02b, step 1).
struct NeverOwned<'a> {
    not_owned: &'a HashSet<&'a str>,
    declared_folders: HashSet<&'a str>,
    map_folder: String,
    ci_file: String,
}

impl NeverOwned<'_> {
    fn contains(&self, path: &str) -> bool {
        let file = path.rsplit('/').next().unwrap_or(path);
        path.starts_with(&self.map_folder)
            || path == self.ci_file
            || self.not_owned.contains(path)
            || self.skipped(path)
            || file.starts_with('.')
            || file == "Cargo.lock"
            || file == "go.sum"
    }

    /// True when a folder of the path below the deepest declared folder
    /// that holds it (or below the root, when none does) has a skipped name
    /// (03a). So a declared folder with a skipped name is read normally.
    fn skipped(&self, path: &str) -> bool {
        let mut folder = folder_of(path);
        while folder != "." {
            if self.declared_folders.contains(folder) {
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

/// True for a Markdown file: a document of the project, which no part owns
/// (D126), but in a folder part it is content (28a, D507).
fn is_document(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".mdx")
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
        declared_folders: parts
            .iter()
            .filter(|part| part.folder_is_declared)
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
            if ownable.contains(path.as_str()) && !is_document(path) {
                owner.entry(path.as_str()).or_insert(&part.name);
            }
        }
    }
    // The candidate of each folder: the first by role, then by stable
    // name (the parts are in byte order of stable name).
    let mut by_folder: HashMap<&str, &PartFact> = HashMap::new();
    for part in &parts {
        if let Some(folder) = &part.folder {
            by_folder
                .entry(folder.as_str())
                .and_modify(|best| {
                    if rank(part.role) < rank(best.role) {
                        *best = part;
                    }
                })
                .or_insert(part);
        }
    }
    let folder_parts: HashMap<&str, &PartFact> = by_folder
        .iter()
        .filter(|(_, part)| is_content(part) || is_static(part))
        .map(|(folder, part)| (*folder, *part))
        .collect();
    for path in &ownable {
        if owner.contains_key(path) {
            continue;
        }
        let candidates = if is_document(path) {
            &folder_parts
        } else {
            &by_folder
        };
        if let Some(part) = deepest(path, candidates) {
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
