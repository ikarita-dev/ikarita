//! The parts of one crate (04a, "Crates"; 04b): the crate part, its
//! module parts, and the files that no part of it owns.

use std::collections::{BTreeSet, HashMap};

use ikarita_model::{
    CrateKey, Facts, LeftOutReason, NameError, NotLookedFor, PartFact, Place, StableName,
};

use crate::code::OVER_PATHS;
use crate::crates::Crate;
use crate::docs::inner_description;
use crate::kinds::{BINARY, CRATE};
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
const NOT_OWNED_FOLDERS: [(&str, LeftOutReason); 5] = [
    ("tests", LeftOutReason::Tests),
    ("examples", LeftOutReason::Examples),
    ("benches", LeftOutReason::Benchmarks),
    ("target", LeftOutReason::Built),
    ("vendor", LeftOutReason::ThirdParty),
];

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
    /// The part of the root file: the binary part of a `bin` target of a
    /// crate with a library (D366, D367); `None` for the crate.
    pub root: Option<StableName>,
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
    let binaries = binary_parts(item, &name, files, sources)?;
    part.own_files.retain(|path| {
        files.set.contains(path) && !binaries.iter().any(|binary| binary.code.path == *path)
    });
    facts.parts.push(part);
    let roots: Vec<Option<StableName>> = item
        .targets
        .iter()
        .map(|target| {
            binaries
                .iter()
                .find(|binary| binary.code.path == target.root)
                .map(|binary| binary.name.clone())
        })
        .collect();
    facts.parts.extend(binaries);
    let modules = module_parts(key, &name, &ids, &targets)?;
    facts.parts.extend(modules.parts);
    let left: Vec<(String, LeftOutReason)> = test_files
        .into_iter()
        .map(|path| (path, LeftOutReason::Tests))
        .chain(folder_files(&item.folder, files.set))
        .collect();
    facts
        .not_owned
        .extend(left.iter().map(|(path, _)| path.clone()));
    facts.left.extend(left);
    for path in item.other_files.iter().filter(|p| files.set.contains(*p)) {
        facts.not_owned.push(path.clone());
        if path == &item.build_script() {
            facts.left.push((path.clone(), LeftOutReason::Scripts));
        }
    }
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
        .zip(roots)
        .map(|((scopes, modules), root)| TargetCode {
            root,
            scopes,
            modules,
        })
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

/// The binary part of each `bin` target whose root file is in the tree,
/// when the crate also has a library target (D366): its label the target
/// name, its parent the crate, its own file and place the root file, its
/// description the `//!` of the root file. A crate with no library is
/// the binary itself.
fn binary_parts(
    item: &Crate,
    krate: &StableName,
    files: &TreeFiles,
    sources: &mut Sources,
) -> Result<Vec<PartFact>, NameError> {
    let Some(library) = item.targets.iter().find(|target| target.library) else {
        return Ok(Vec::new());
    };
    let mut parts: Vec<PartFact> = Vec::new();
    for target in &item.targets {
        // Cargo only warns when two targets have one root file: that file
        // gives one part, of the first target in the order of 02d.
        let taken =
            target.root == library.root || parts.iter().any(|part| part.code.path == target.root);
        if target.library || taken || !files.set.contains(&target.root) {
            continue;
        }
        let name = StableName::of_path(&BINARY, &target.root)?;
        let mut part = PartFact::new(name, &BINARY, &target.name, Place::file(&target.root));
        part.parent = Some(krate.clone());
        part.own_files = vec![target.root.clone()];
        let source = sources.get(&target.root);
        part.doc_comment = inner_description(&target.root, &source.inner_docs);
        parts.push(part);
    }
    Ok(parts)
}

/// The files in the folders `tests`, `examples`, `benches`, `target` and
/// `vendor` directly in the crate folder (04b): a range of the sorted set
/// for each folder.
fn folder_files(folder: &str, files: &BTreeSet<String>) -> Vec<(String, LeftOutReason)> {
    let mut found = Vec::new();
    for (name, reason) in NOT_OWNED_FOLDERS {
        let prefix = if folder.is_empty() {
            format!("{name}/")
        } else {
            format!("{folder}/{name}/")
        };
        found.extend(
            files
                .range(prefix.clone()..)
                .take_while(|path| path.starts_with(prefix.as_str()))
                .map(|path| (path.clone(), reason)),
        );
    }
    found
}
