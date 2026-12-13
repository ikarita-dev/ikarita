//! The parts of one crate (04a, "Crates"; 04b): the crate part, its
//! module parts, and the files that no part of it owns.

use std::collections::BTreeSet;

use ikarita_model::{CrateKey, Facts, Kind, NameError, PartFact, Place, StableName};

use crate::candidates::NOT_PARTS;
use crate::crates::Crate;
use crate::docs::inner_description;
use crate::manifest::cargo_description;
use crate::merge::{TargetModules, folder_of, module_parts};
use crate::source::Sources;
use crate::walk::Walker;

/// The folders directly in a crate folder whose files no part owns (04b).
const NOT_OWNED_FOLDERS: [&str; 2] = ["target", "vendor"];

/// The files of the tree, and the reader of their text.
pub(crate) struct TreeFiles<'a> {
    pub list: &'a [String],
    pub set: &'a BTreeSet<String>,
    pub read: &'a dyn Fn(&str) -> Option<String>,
}

/// Adds the parts of the crate, its files of `notOwned` and its entries
/// to the facts.
///
/// # Errors
///
/// A `NameError` when a folder or a module path cannot be in a stable
/// name.
pub(crate) fn add_crate(
    item: &Crate,
    key: &CrateKey,
    files: &TreeFiles,
    sources: &mut Sources,
    facts: &mut Facts,
) -> Result<(), NameError> {
    let name = StableName::of_crate(key);
    let mut walker = Walker::new(files.set, sources);
    let mut targets = Vec::new();
    for target in &item.targets {
        let occurrences = if files.set.contains(&target.root) {
            walker.target(&target.root)
        } else {
            Vec::new()
        };
        targets.push(TargetModules {
            name: target.name.clone(),
            occurrences,
        });
    }
    let test_files = std::mem::take(&mut walker.test_files);
    let entries = std::mem::take(&mut walker.not_looked_for);
    let mut part = crate_part(item, name.clone(), files, sources)?;
    part.own_files.retain(|path| files.set.contains(path));
    facts.parts.push(part);
    facts.parts.extend(module_parts(key, &name, &targets)?);
    facts.not_owned.extend(test_files);
    facts.not_owned.extend(
        item.other_files
            .iter()
            .filter(|path| files.set.contains(*path))
            .cloned(),
    );
    facts
        .not_owned
        .extend(folder_files(&item.folder, files.list));
    facts.not_looked_for.extend(entries);
    Ok(())
}

fn crate_part(
    item: &Crate,
    name: StableName,
    files: &TreeFiles,
    sources: &mut Sources,
) -> Result<PartFact, NameError> {
    let main = item
        .main_target()
        .map(|target| target.root.clone())
        .unwrap_or_default();
    let mut part = PartFact::new(name, Kind::Crate, &item.package, Place::file(&main));
    part.outputs = item.outputs();
    part.tags = item.tags();
    part.own_files = std::iter::once(item.manifest.clone())
        .chain(item.targets.iter().map(|target| target.root.clone()))
        .collect();
    part.folder = Some(folder_of(&item.folder)?);
    if files.set.contains(&main) {
        let source = sources.get(&main);
        part.doc_comment = inner_description(&main, &source.inner_docs);
    }
    let workspace_manifest = if item.workspace_root.is_empty() {
        "Cargo.toml".to_owned()
    } else {
        format!("{}/Cargo.toml", item.workspace_root)
    };
    part.cargo_description = item.description.as_deref().and_then(|description| {
        cargo_description(description, &item.manifest, &workspace_manifest, files.read)
    });
    Ok(part)
}

/// The files in the folders `tests`, `examples`, `benches`, `target` and
/// `vendor` directly in the crate folder (04b).
fn folder_files(folder: &str, files: &[String]) -> Vec<String> {
    let prefixes: Vec<String> = NOT_PARTS
        .iter()
        .chain(NOT_OWNED_FOLDERS.iter())
        .map(|name| {
            if folder.is_empty() {
                format!("{name}/")
            } else {
                format!("{folder}/{name}/")
            }
        })
        .collect();
    files
        .iter()
        .filter(|path| {
            prefixes
                .iter()
                .any(|prefix| path.starts_with(prefix.as_str()))
        })
        .cloned()
        .collect()
}
