//! How the reader finds its files (06a): the candidates, the skipped
//! folders, and the one Wrangler file of each folder.

use std::collections::BTreeMap;

/// The names of a Wrangler file, in the order of preference of Wrangler
/// (D134).
const NAMES: [&str; 3] = ["wrangler.json", "wrangler.jsonc", "wrangler.toml"];

/// The skipped folders of 03a (besides each name that starts with `.`),
/// and the folders that the Wrangler reader also skips.
const SKIPPED: [&str; 7] = [
    "testdata",
    "node_modules",
    "target",
    "vendor",
    "tests",
    "examples",
    "benches",
];

/// The Wrangler files to read, in byte order of path, and the other
/// candidates of their folders, which the reader does not open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Chosen {
    pub files: Vec<String>,
    pub replaced: Vec<String>,
}

/// The last name of a path.
fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, name)| name)
}

/// The folder of a file: `.` for a file in the root folder.
pub(crate) fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or(".", |(folder, _)| folder)
}

/// True when a folder of the path is skipped. The last name is the file.
fn is_skipped(path: &str) -> bool {
    let mut names: Vec<&str> = path.split('/').collect();
    names.pop();
    names
        .iter()
        .any(|name| name.starts_with('.') || SKIPPED.contains(name))
}

/// The candidates of the list: a Wrangler file name, outside a skipped
/// folder, in the order of the list.
pub(crate) fn candidates(files: &[String]) -> impl Iterator<Item = &str> {
    files
        .iter()
        .map(String::as_str)
        .filter(|path| NAMES.contains(&file_name(path)) && !is_skipped(path))
}

/// The Wrangler file of each folder: `wrangler.json`, then
/// `wrangler.jsonc`, then `wrangler.toml`.
pub(crate) fn choose(files: &[String]) -> Chosen {
    let mut folders: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for path in candidates(files) {
        folders.entry(folder_of(path)).or_default().push(path);
    }
    let mut chosen = Chosen::default();
    for mut paths in folders.into_values() {
        paths.sort_by_key(|path| NAMES.iter().position(|name| *name == file_name(path)));
        let mut paths = paths.into_iter();
        if let Some(first) = paths.next() {
            chosen.files.push(first.to_owned());
        }
        chosen.replaced.extend(paths.map(str::to_owned));
    }
    chosen.files.sort();
    chosen.replaced.sort();
    chosen
}

#[cfg(test)]
mod tests;
