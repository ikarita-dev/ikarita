//! The module parts of one crate from the occurrences of its targets
//! (04b, "cfg conditions"; 02d, rules 4 to 7 of "Crates with a library
//! and binaries"): one part for each module path inside a target; across
//! targets, one part for a file in common, else the crate key with `~`.

use std::collections::{BTreeSet, HashMap};

use ikarita_model::{CrateKey, Folder, Kind, NameError, PartFact, Place, Span, StableName, Text};

use crate::walk::Occurrence;

/// The occurrences of one target that counts, in the order of the steps.
pub(crate) struct TargetModules {
    /// The name of the target, for the case with `~`.
    pub name: String,
    pub occurrences: Vec<Occurrence>,
}

/// One module part while it is made.
struct Module {
    path: Vec<String>,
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

/// The module parts of the crate, with the crate key and the stable name
/// of the crate.
///
/// # Errors
///
/// A `NameError` when a module path cannot be a stable name.
pub(crate) fn module_parts(
    key: &CrateKey,
    crate_name: &StableName,
    targets: &[TargetModules],
) -> Result<Vec<PartFact>, NameError> {
    let mut modules: Vec<Module> = Vec::new();
    for (index, target) in targets.iter().enumerate() {
        let mut here: HashMap<Vec<String>, usize> = HashMap::new();
        for occurrence in &target.occurrences {
            if let Some(&at) = here.get(&occurrence.path)
                && modules[at].target == index
            {
                join(&mut modules[at], occurrence);
                continue;
            }
            let parent = occurrence
                .path
                .split_last()
                .and_then(|(_, above)| here.get(above).copied());
            let renamed_parent = parent
                .is_some_and(|at| modules[at].target == index && modules[at].suffix.is_some());
            let at = if renamed_parent {
                new_module(&mut modules, occurrence, parent, index, Some(&target.name))
            } else {
                let matching = matching_files(occurrence);
                let same_path: Vec<usize> = (0..modules.len())
                    .filter(|&at| modules[at].target < index && modules[at].path == occurrence.path)
                    .collect();
                let common = same_path
                    .iter()
                    .copied()
                    .find(|&at| !modules[at].matching.is_disjoint(&matching));
                match common {
                    Some(at) => {
                        join(&mut modules[at], occurrence);
                        at
                    }
                    None => {
                        let suffix = (!same_path.is_empty()).then_some(target.name.as_str());
                        new_module(&mut modules, occurrence, parent, index, suffix)
                    }
                }
            };
            here.insert(occurrence.path.clone(), at);
        }
    }
    let names = modules
        .iter()
        .map(|module| {
            let segments: Vec<&str> = module.path.iter().map(String::as_str).collect();
            StableName::of_module(key, module.suffix.as_deref(), &segments)
        })
        .collect::<Result<Vec<StableName>, NameError>>()?;
    modules
        .into_iter()
        .zip(names.iter())
        .map(|(module, name)| {
            let label = module.path.last().cloned().unwrap_or_default();
            let mut part = PartFact::new(name.clone(), Kind::Module, &label, module.code);
            part.parent = Some(match module.parent {
                Some(at) => names[at].clone(),
                None => crate_name.clone(),
            });
            part.doc_comment = module.description;
            part.span = module.span;
            part.own_files = module.files.into_iter().collect();
            part.folder = module.folder.map(|folder| folder_of(&folder)).transpose()?;
            Ok(part)
        })
        .collect()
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

fn new_module(
    modules: &mut Vec<Module>,
    occurrence: &Occurrence,
    parent: Option<usize>,
    target: usize,
    suffix: Option<&str>,
) -> usize {
    modules.push(Module {
        path: occurrence.path.clone(),
        suffix: suffix.map(str::to_owned),
        code: occurrence.code.clone(),
        span: occurrence.span.clone(),
        files: occurrence.file.iter().cloned().collect(),
        matching: matching_files(occurrence),
        folder: occurrence.folder.clone(),
        description: occurrence.description.clone(),
        parent,
        target,
    });
    modules.len() - 1
}

/// One more `mod` item of the same module path: inside one target, or of
/// a later target with a file in common. The part gets its files, and the
/// description of the first item that has one.
fn join(module: &mut Module, occurrence: &Occurrence) {
    module.files.extend(occurrence.file.iter().cloned());
    module.matching.extend(matching_files(occurrence));
    if module.description.is_none() {
        module.description.clone_from(&occurrence.description);
    }
}

#[cfg(test)]
mod tests;
