//! The parts of one crate (04a, "Crates"; 04b): the crate part, its
//! module parts, and the files that no part of it owns.

use std::collections::{BTreeSet, HashMap};

use ikarita_model::{CrateKey, Facts, NameError, NotLookedFor, PartFact, Place, StableName};

use crate::candidates::NOT_PARTS;
use crate::code::OVER_PATHS;
use crate::crates::Crate;
use crate::docs::inner_description;
use crate::kinds::CRATE;
use crate::manifest::manifest_description;
use crate::merge::{TargetModules, folder_of, module_parts};
use crate::module_ids::ModuleIds;
use crate::source::Sources;
use crate::walk::{Scope, Walker};

/// The entry for each Rust file that `syn` cannot parse (03a, 04b).
pub(crate) const SYNTAX_ERROR: &str = "files with a syntax error";

/// The entry of a file that a limit refused (04b, 05a): the same text in
/// each reader.
pub(crate) const OVER_A_LIMIT: &str = "files too large or too deeply nested to read";

/// The folders directly in a crate folder whose files no part owns (04b).
const NOT_OWNED_FOLDERS: [&str; 2] = ["target", "vendor"];

/// The files of the tree, and the reader of their text.
pub(crate) struct TreeFiles<'a> {
    pub set: &'a BTreeSet<String>,
    pub read: &'a (dyn Fn(&str) -> Option<String> + Sync),
}

/// The code of one crate that the relations need (04c): its stable name,
/// and for each target that counts, in the order of the crate, its scopes
/// and the stable name of each of its module paths.
pub(crate) struct CrateCode {
    pub name: StableName,
    /// The module paths of the crate.
    pub ids: ModuleIds,
    pub targets: Vec<TargetCode>,
}

/// The scopes and the modules of one target.
pub(crate) struct TargetCode {
    pub scopes: Vec<Scope>,
    /// The stable name of each number of a module path of the target.
    pub modules: HashMap<usize, StableName>,
}

/// Adds the parts of the crate, its files of `notOwned` and its entries
/// to the facts, and gives its code for the relations.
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
) -> Result<CrateCode, NameError> {
    let name = StableName::of_crate(key);
    let mut walker = Walker::new(files.set, sources);
    let mut targets = Vec::new();
    let mut scopes = Vec::new();
    for target in &item.targets {
        let occurrences = if files.set.contains(&target.root) {
            walker.target(&target.root)
        } else {
            Vec::new()
        };
        scopes.push(std::mem::take(&mut walker.scopes));
        targets.push(TargetModules {
            name: target.name.clone(),
            occurrences,
        });
    }
    let test_files = std::mem::take(&mut walker.test_files);
    let entries = std::mem::take(&mut walker.not_looked_for);
    let syntax_errors = std::mem::take(&mut walker.syntax_errors);
    let refused = std::mem::take(&mut walker.refused);
    let over_paths = std::mem::take(&mut walker.over_paths);
    let ids = std::mem::take(&mut walker.ids);
    let mut part = crate_part(item, name.clone(), files, sources)?;
    part.own_files.retain(|path| files.set.contains(path));
    facts.parts.push(part);
    let modules = module_parts(key, &name, &ids, &targets)?;
    facts.parts.extend(modules.parts);
    facts.not_owned.extend(test_files);
    facts.not_owned.extend(
        item.other_files
            .iter()
            .filter(|path| files.set.contains(*path))
            .cloned(),
    );
    facts
        .not_owned
        .extend(folder_files(&item.folder, files.set));
    facts.not_looked_for.extend(entries);
    facts
        .not_looked_for
        .extend(syntax_errors.iter().map(|path| NotLookedFor {
            text: SYNTAX_ERROR.to_owned(),
            place: Some(Place::file(path)),
        }));
    facts
        .not_looked_for
        .extend(refused.iter().map(|path| NotLookedFor {
            text: OVER_A_LIMIT.to_owned(),
            place: Some(Place::file(path)),
        }));
    facts
        .not_looked_for
        .extend(over_paths.iter().map(|path| NotLookedFor {
            text: OVER_PATHS.to_owned(),
            place: Some(Place::file(path)),
        }));
    let targets = scopes
        .into_iter()
        .zip(modules.names)
        .map(|(scopes, modules)| TargetCode { scopes, modules })
        .collect();
    Ok(CrateCode { name, ids, targets })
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
    let mut part = PartFact::new(name, &CRATE, &item.package, Place::file(&main));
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
    part.manifest_description = item.description.as_deref().map(|description| {
        manifest_description(description, &item.manifest, &workspace_manifest, files.read)
    });
    Ok(part)
}

/// The files in the folders `tests`, `examples`, `benches`, `target` and
/// `vendor` directly in the crate folder (04b): a range of the sorted set
/// for each folder.
fn folder_files(folder: &str, files: &BTreeSet<String>) -> Vec<String> {
    let mut found = Vec::new();
    for name in NOT_PARTS.iter().chain(NOT_OWNED_FOLDERS.iter()) {
        let prefix = if folder.is_empty() {
            format!("{name}/")
        } else {
            format!("{folder}/{name}/")
        };
        found.extend(
            files
                .range(prefix.clone()..)
                .take_while(|path| path.starts_with(prefix.as_str()))
                .cloned(),
        );
    }
    found
}
