//! The relations of the code (04c, "use lines and paths in Rust code" and
//! "Binding names"): the crate names of each target, the alias table of
//! each module, the resolution of each path, the binding names, and one
//! fact for each from, to, fact and file, with the lowest line.

use std::collections::{BTreeMap, HashMap};

use ikarita_model::{
    FactKind, NotLookedFor, PartFact, Place, SharedName, SharedNameType, StableName, UsesFact,
    UsesTarget,
};

use crate::code::CodePath;
use crate::crates::Crate;
use crate::dependencies::crate_folders;
use crate::lookup::{At, CrateLookup, Lookup, TargetLookup};
use crate::parts::CrateCode;
use crate::walk::Scope;

/// The entry for a binding method whose argument is not a string literal
/// (04c, 04d).
pub(crate) const NOT_LITERAL: &str = "binding names that are not a string literal";

/// The facts of the code of the crates, and the entries of the binding
/// calls that are not a string literal. `codes` is in the order of
/// `crates`; `parts` are the parts of the reader, for the rule of
/// containment.
pub(crate) fn code_facts(
    crates: &[Crate],
    codes: &[CrateCode],
    parts: &[PartFact],
) -> (Vec<UsesFact>, Vec<NotLookedFor>) {
    let lookup = lookup(crates, codes);
    let parents: HashMap<&StableName, Option<&StableName>> = parts
        .iter()
        .map(|part| (&part.name, part.parent.as_ref()))
        .collect();
    let mut found = Found::default();
    let mut entries = Vec::new();
    for (krate, (item, code)) in crates.iter().zip(codes).enumerate() {
        let bindings = item.normal.contains("worker");
        for (target, target_code) in code.targets.iter().enumerate() {
            for (module, scopes) in modules_of(&target_code.scopes) {
                let from = if module.is_empty() {
                    Some(&code.name)
                } else {
                    target_code.modules.get(module)
                };
                let Some(from) = from else {
                    continue;
                };
                let at = At {
                    krate,
                    target,
                    module,
                };
                let aliases = alias_table(&scopes);
                for scope in &scopes {
                    let code = scope.code();
                    let paths = code
                        .uses
                        .iter()
                        .map(|used| (&used.path, true))
                        .chain(code.paths.iter().map(|path| (path, false)));
                    for (path, in_use) in paths {
                        let Some(to) = lookup.resolve(at, path, in_use, &aliases) else {
                            continue;
                        };
                        if to == from
                            || contains(to, from, &parents)
                            || contains(from, to, &parents)
                        {
                            continue;
                        }
                        let fact = if in_use {
                            FactKind::UseLine
                        } else {
                            FactKind::Path
                        };
                        found.add(
                            from,
                            UsesTarget::Part(to.clone()),
                            fact,
                            &scope.file,
                            path.line,
                        );
                    }
                    if !bindings {
                        continue;
                    }
                    for call in &code.bindings {
                        match &call.name {
                            Some(name) => {
                                let shared = SharedName {
                                    name_type: SharedNameType::Binding,
                                    kind: call.kind,
                                    name: name.clone(),
                                };
                                let target = UsesTarget::Shared(shared);
                                found.add(from, target, FactKind::Binding, &scope.file, call.line);
                            }
                            None => entries.push(NotLookedFor {
                                text: NOT_LITERAL.to_owned(),
                                place: Some(Place::line(&scope.file, call.line)),
                            }),
                        }
                    }
                }
            }
        }
    }
    (found.facts(), entries)
}

/// The lowest line of each from, to, fact and file.
#[derive(Default)]
struct Found {
    lowest: BTreeMap<(StableName, UsesTarget, FactKind, String), u32>,
}

impl Found {
    fn add(&mut self, from: &StableName, to: UsesTarget, fact: FactKind, path: &str, line: u32) {
        self.lowest
            .entry((from.clone(), to, fact, path.to_owned()))
            .and_modify(|lowest| *lowest = (*lowest).min(line))
            .or_insert(line);
    }

    fn facts(self) -> Vec<UsesFact> {
        self.lowest
            .into_iter()
            .map(|((from, target, fact, path), line)| UsesFact {
                from,
                target,
                fact,
                place: Place::line(&path, line),
            })
            .collect()
    }
}

/// The scopes of each module path, in the order of the first scope of
/// each path, each list in the order of the walk.
fn modules_of(scopes: &[Scope]) -> Vec<(&[String], Vec<&Scope>)> {
    let mut modules: Vec<(&[String], Vec<&Scope>)> = Vec::new();
    let mut at: HashMap<&[String], usize> = HashMap::new();
    for scope in scopes {
        match at.get(scope.path.as_slice()) {
            Some(&index) => modules[index].1.push(scope),
            None => {
                at.insert(&scope.path, modules.len());
                modules.push((&scope.path, vec![scope]));
            }
        }
    }
    modules
}

/// The alias table of a module (04c): each `use` path that is not a glob
/// gives its last name, or the name after `as`, as an alias for the path
/// as written; the first in source order counts.
fn alias_table(scopes: &[&Scope]) -> HashMap<String, CodePath> {
    let mut aliases = HashMap::new();
    for scope in scopes {
        for used in &scope.code().uses {
            if let Some(alias) = &used.alias {
                aliases
                    .entry(alias.clone())
                    .or_insert_with(|| used.path.clone());
            }
        }
    }
    aliases
}

/// True when `outer` contains `inner`. Stops after as many steps as there
/// are parts, so that a cycle cannot loop.
fn contains(
    outer: &StableName,
    inner: &StableName,
    parents: &HashMap<&StableName, Option<&StableName>>,
) -> bool {
    let mut next = parents.get(inner).copied().flatten();
    for _ in 0..=parents.len() {
        match next {
            None => return false,
            Some(parent) if parent == outer => return true,
            Some(parent) => next = parents.get(parent).copied().flatten(),
        }
    }
    false
}

/// The module trees and the crate names of each target (04c, "The names
/// of the crates in the code").
fn lookup<'a>(crates: &[Crate], codes: &'a [CrateCode]) -> Lookup<'a> {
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
                .find(|scope| scope.path.is_empty() && scope.file == target.root);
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
            library: library(item),
            targets,
        });
    }
    Lookup { crates: lookups }
}

#[cfg(test)]
mod tests;
