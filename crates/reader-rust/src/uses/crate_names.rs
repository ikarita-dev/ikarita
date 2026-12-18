//! The crate names of each target (04c, "The names of the crates in the
//! code"), and the module trees of all crates, for the lookup.

use std::collections::HashMap;

use crate::crates::Crate;
use crate::dependencies::crate_folders;
use crate::lookup::{CrateLookup, Lookup, TargetLookup};
use crate::module_ids::ROOT;
use crate::parts::CrateCode;

/// The module trees and the crate names of each target (04c, "The names
/// of the crates in the code").
pub(super) fn lookup<'a>(crates: &[Crate], codes: &'a [CrateCode]) -> Lookup<'a> {
    let by_folder = crate_folders(crates);
    let library = |item: &Crate| item.targets.iter().position(|target| target.library);
    let library_name = |index: usize| {
        let item = crates.get(index)?;
        Some(item.targets.get(library(item)?)?.name.clone())
    };
    let mut lookups = Vec::new();
    for (index, (item, code)) in crates.iter().zip(codes).enumerate() {
        let mut targets = Vec::new();
        for (target, target_code) in item.targets.iter().zip(&code.targets) {
            let mut names: HashMap<String, usize> = HashMap::new();
            for dependency in &item.path_dependencies {
                let Some(&used) = by_folder.get(dependency.folder.as_str()) else {
                    continue;
                };
                let name = match &dependency.rename {
                    Some(rename) if library_name(used).is_some() => Some(rename.replace('-', "_")),
                    Some(_) => None,
                    None => library_name(used),
                };
                if let Some(name) = name {
                    names.entry(name).or_insert(used);
                }
            }
            if !target.library
                && let Some(name) = library_name(index)
            {
                names.entry(name).or_insert(index);
            }
            let root = target_code
                .scopes
                .iter()
                .find(|scope| scope.module == ROOT && scope.file == target.root);
            for (crate_name, alias) in root
                .map(|scope| &scope.code().externs)
                .into_iter()
                .flatten()
            {
                if let Some(&used) = names.get(crate_name) {
                    names.entry(alias.clone()).or_insert(used);
                }
            }
            targets.push(TargetLookup {
                modules: &target_code.modules,
                edition_2015: target.edition_2015,
                crate_names: names,
            });
        }
        lookups.push(CrateLookup {
            name: &code.name,
            ids: &code.ids,
            library: library(item),
            targets,
        });
    }
    Lookup::new(lookups)
}
