//! The module parts of one crate from the occurrences of its targets
//! (04b, "cfg conditions"; 02d, rules 4 to 7 of "Crates with a library
//! and binaries"): one part for each module path inside a target; across
//! targets, one part for a file in common, else the crate key with `~`.

use std::collections::{BTreeSet, HashMap};

use ikarita_model::{CrateKey, Folder, NameError, PartFact, Place, Span, StableName, Text};

use crate::kinds::MODULE;
use crate::module_ids::ModuleIds;
use crate::walk::Occurrence;

/// The occurrences of one target that counts, in the order of the steps.
pub(crate) struct TargetModules {
    /// The name of the target, for the case with `~`.
    pub name: String,
    pub occurrences: Vec<Occurrence>,
}

/// One module part while it is made.
struct Module {
    /// The number of the module path.
    module: usize,
    /// The name of the target of `~`, or `None`.
    suffix: Option<String>,
    code: Place,
    span: Option<Span>,
    files: BTreeSet<String>,
    /// The files that tell two modules of two targets apart: the own files,
    /// and the file that holds a module written inside a file.
    matching: BTreeSet<String>,
    folder: Option<String>,
    description: Option<Text>,
    parent: Option<usize>,
    /// The index of the target that made the part.
    target: usize,
}

/// The module parts of a crate, and the stable name of each module path
/// of each target, in the order of the targets.
#[derive(Debug, Default)]
pub(crate) struct ModuleParts {
    pub parts: Vec<PartFact>,
    /// For each target, the stable name of each number of a module path.
    pub names: Vec<HashMap<usize, StableName>>,
}

/// The module parts of the crate, with the crate key and the stable name
/// of the crate.
///
/// # Errors
///
/// A `NameError` when a module path cannot be a stable name.
pub(crate) fn module_parts(
    key: &CrateKey,
    crate_name: &StableName,
    ids: &ModuleIds,
    targets: &[TargetModules],
) -> Result<ModuleParts, NameError> {
    let mut modules: Vec<Module> = Vec::new();
    // The module of each module path of each target.
    let mut at_paths: Vec<HashMap<usize, usize>> = Vec::new();
    // The modules of the earlier targets, by module path.
    let mut by_path: HashMap<usize, Vec<usize>> = HashMap::new();
    for (index, target) in targets.iter().enumerate() {
        let mut here: HashMap<usize, usize> = HashMap::new();
        let mut made: Vec<usize> = Vec::new();
        for group in groups(&target.occurrences, index) {
            let parent = ids
                .parent(group.module)
                .and_then(|above| here.get(&above).copied());
            let renamed_parent = parent
                .is_some_and(|at| modules[at].target == index && modules[at].suffix.is_some());
            let earlier = by_path.get(&group.module).map_or(&[][..], Vec::as_slice);
            let common = (!renamed_parent)
                .then(|| {
                    earlier
                        .iter()
                        .copied()
                        .find(|&at| !modules[at].matching.is_disjoint(&group.matching))
                })
                .flatten();
            let path = group.module;
            let at = match common {
                Some(at) => {
                    join(&mut modules[at], group);
                    at
                }
                None => {
                    let renamed = renamed_parent || !earlier.is_empty();
                    let mut module = group;
                    module.suffix = renamed.then(|| target.name.clone());
                    module.parent = parent;
                    modules.push(module);
                    made.push(modules.len() - 1);
                    modules.len() - 1
                }
            };
            here.insert(path, at);
        }
        for at in made {
            by_path.entry(modules[at].module).or_default().push(at);
        }
        at_paths.push(here);
    }
    let names = modules
        .iter()
        .map(|module| {
            let segments = ids.segments(module.module);
            StableName::of_module(key, module.suffix.as_deref(), &segments)
        })
        .collect::<Result<Vec<StableName>, NameError>>()?;
    let paths = at_paths
        .into_iter()
        .map(|here| {
            here.into_iter()
                .filter_map(|(path, at)| names.get(at).map(|name| (path, name.clone())))
                .collect()
        })
        .collect();
    let parts = modules
        .into_iter()
        .zip(names.iter())
        .map(|(module, name)| {
            let label = ids.name(module.module).to_owned();
            let mut part = PartFact::new(name.clone(), &MODULE, &label, module.code);
            part.parent = Some(match module.parent {
                Some(at) => names[at].clone(),
                None => crate_name.clone(),
            });
            part.doc_comment = module.description;
            part.span = module.span;
            part.own_files = module.files.into_iter().collect();
            part.folder = module.folder.map(|folder| folder_of(&folder)).transpose()?;
            part.folder_is_declared = part.folder.is_some();
            Ok(part)
        })
        .collect::<Result<Vec<PartFact>, NameError>>()?;
    Ok(ModuleParts {
        parts,
        names: paths,
    })
}

/// A folder of the walk as a folder of the model: the root is `.`.
pub(crate) fn folder_of(folder: &str) -> Result<Folder, NameError> {
    if folder.is_empty() {
        Ok(Folder::root())
    } else {
        Folder::new(folder)
    }
}

fn matching_files(occurrence: &Occurrence) -> BTreeSet<String> {
    match &occurrence.file {
        Some(file) => BTreeSet::from([file.clone()]),
        None => BTreeSet::from([occurrence.holder.clone()]),
    }
}

/// The modules of one target: one for each module path, in the order of
/// the first item of each path, with the files of all its items (rule 4),
/// and the description of the first item that has one.
fn groups(occurrences: &[Occurrence], target: usize) -> Vec<Module> {
    let mut groups: Vec<Module> = Vec::new();
    let mut at_path: HashMap<usize, usize> = HashMap::new();
    for occurrence in occurrences {
        if let Some(&at) = at_path.get(&occurrence.module) {
            let group = &mut groups[at];
            group.files.extend(occurrence.file.iter().cloned());
            group.matching.extend(matching_files(occurrence));
            if group.description.is_none() {
                group.description.clone_from(&occurrence.description);
            }
            continue;
        }
        at_path.insert(occurrence.module, groups.len());
        groups.push(Module {
            module: occurrence.module,
            suffix: None,
            code: occurrence.code.clone(),
            span: occurrence.span.clone(),
            files: occurrence.file.iter().cloned().collect(),
            matching: matching_files(occurrence),
            folder: occurrence.folder.clone(),
            description: occurrence.description.clone(),
            parent: None,
            target,
        });
    }
    groups
}

/// The module of a later target with a file in common is the same part
/// (rule 5): the part gets its files, and its description when the part
/// has none.
fn join(module: &mut Module, group: Module) {
    module.files.extend(group.files);
    module.matching.extend(group.matching);
    if module.description.is_none() {
        module.description = group.description;
    }
}

#[cfg(test)]
mod tests;
