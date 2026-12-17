//! The Cargo dependencies (04c, "Cargo dependencies"): a normal
//! dependency with a `path` that is the folder of a crate B gives one
//! exact fact from A to B, with the lowest line of a key of B in a table
//! of normal dependencies of the `Cargo.toml` of A.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{FactKind, Place, StableName, UsesFact, UsesTarget};
use toml_edit::{Document, TableLike};

use crate::crates::Crate;

/// The facts `cargo-dependency` of the crates. `names` holds the stable
/// name of each crate, in the same order; `read` gives the text of a file
/// of the tree.
pub(crate) fn dependency_facts(
    crates: &[Crate],
    names: &[StableName],
    read: &dyn Fn(&str) -> Option<String>,
) -> Vec<UsesFact> {
    let by_folder = crate_folders(crates);
    let mut facts = Vec::new();
    for (index, item) in crates.iter().enumerate() {
        // The keys of the entries of each crate B: several entries for
        // the same B give one fact (rule 6).
        let mut used: BTreeMap<usize, BTreeSet<&str>> = BTreeMap::new();
        for dependency in &item.path_dependencies {
            if let Some(&to) = by_folder.get(dependency.folder.as_str())
                && to != index
            {
                let key = dependency.rename.as_deref().unwrap_or(&dependency.name);
                used.entry(to).or_default().insert(key);
            }
        }
        if used.is_empty() {
            continue;
        }
        let lines = read(&item.manifest)
            .map(|text| key_lines(&text))
            .unwrap_or_default();
        let Some(from) = names.get(index) else {
            continue;
        };
        for (to, keys) in used {
            let Some(to) = names.get(to) else {
                continue;
            };
            let line = keys.iter().filter_map(|key| lines.get(*key)).min().copied();
            facts.push(UsesFact {
                from: from.clone(),
                target: UsesTarget::Part(to.clone()),
                fact: FactKind::CargoDependency,
                name: None,
                place: Place {
                    path: item.manifest.clone(),
                    line,
                },
            });
        }
    }
    facts
}

/// The index of the crate of each crate folder.
pub(crate) fn crate_folders(crates: &[Crate]) -> HashMap<&str, usize> {
    crates
        .iter()
        .enumerate()
        .map(|(index, item)| (item.folder.as_str(), index))
        .collect()
}

/// The lowest line of each key in a table of normal dependencies:
/// `[dependencies]` (also `[dependencies.x]` and `dependencies.x = …`)
/// and each `[target.*.dependencies]` table (rule 7).
pub(crate) fn key_lines(text: &str) -> HashMap<String, u32> {
    let mut lines: HashMap<String, u32> = HashMap::new();
    let Ok(document) = Document::parse(text) else {
        return lines;
    };
    let root = document.as_table();
    let mut tables: Vec<&dyn TableLike> = Vec::new();
    if let Some(table) = root
        .get("dependencies")
        .and_then(|item| item.as_table_like())
    {
        tables.push(table);
    }
    if let Some(targets) = root.get("target").and_then(|item| item.as_table_like()) {
        for (_, platform) in targets.iter() {
            if let Some(table) = platform
                .as_table_like()
                .and_then(|platform| platform.get("dependencies"))
                .and_then(|item| item.as_table_like())
            {
                tables.push(table);
            }
        }
    }
    for table in tables {
        for (name, _) in table.iter() {
            let Some((key, _)) = table.get_key_value(name) else {
                continue;
            };
            let Some(span) = key.span() else {
                continue;
            };
            let before = text.get(..span.start).unwrap_or(text);
            let line = u32::try_from(before.matches('\n').count() + 1).unwrap_or(u32::MAX);
            lines
                .entry(name.to_owned())
                .and_modify(|lowest| *lowest = (*lowest).min(line))
                .or_insert(line);
        }
    }
    lines
}

#[cfg(test)]
mod tests;
