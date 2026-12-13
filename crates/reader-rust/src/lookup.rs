//! The resolution of one path by its text (04c, "The resolution of one
//! path"): the start (`crate`, `self`, `super`, a leading `::`, an alias,
//! a module inside the module, a crate name, the root in edition 2015),
//! then the deepest module that the text names and that exists (D132).
//! There is no type-check and no macro expansion.

use std::collections::{HashMap, HashSet};

use ikarita_model::StableName;

use crate::code::CodePath;

/// The module trees of all crates of the tree, and the crate names of
/// each target.
pub(crate) struct Lookup<'a> {
    pub crates: Vec<CrateLookup<'a>>,
}

/// One crate.
pub(crate) struct CrateLookup<'a> {
    pub name: &'a StableName,
    /// The index of its library target.
    pub library: Option<usize>,
    pub targets: Vec<TargetLookup<'a>>,
}

/// One target that counts.
pub(crate) struct TargetLookup<'a> {
    /// The stable name of each module path of the target; a test module
    /// is not in it.
    pub modules: &'a HashMap<Vec<String>, StableName>,
    pub edition_2015: bool,
    /// The crate names of the target, each with the index of its crate,
    /// whose library target it names.
    pub crate_names: HashMap<String, usize>,
}

/// Where a path is: the module M of the target T of the crate A.
#[derive(Clone, Copy, Debug)]
pub(crate) struct At<'p> {
    pub krate: usize,
    pub target: usize,
    pub module: &'p [String],
}

/// A start of the resolution: a module of a target, and the names that
/// remain.
struct Start {
    krate: usize,
    target: usize,
    module: Vec<String>,
    rest: Vec<String>,
}

impl Lookup<'_> {
    /// The part that the path names, as written in M: the deepest module
    /// that exists, or the crate when the walk stays at a root. `None`
    /// for no relation. `in_use` is true for a path of a `use` item. The
    /// aliases are the alias table of M.
    pub(crate) fn resolve(
        &self,
        at: At,
        path: &CodePath,
        in_use: bool,
        aliases: &HashMap<String, CodePath>,
    ) -> Option<&StableName> {
        // The names in reverse order, so that an alias replaces the first
        // name in the time of its own path, also in a long chain.
        let mut reversed: Vec<String> = path.segments.iter().rev().cloned().collect();
        let mut leading = path.leading_colon;
        let mut in_use = in_use;
        let mut used: HashSet<&str> = HashSet::new();
        let mut table = true;
        // Each alias is used at most one time, so the loop ends.
        let start = loop {
            let first = reversed.last()?.clone();
            let alias = (table && !leading && !used.contains(first.as_str()))
                .then(|| aliases.get_key_value(&first))
                .flatten()
                .filter(|_| !is_keyword(&first));
            if let Some((name, alias)) = alias {
                used.insert(name.as_str());
                if !alias.leading_colon && alias.segments.first() == Some(&first) {
                    // `use log::log;`: that path is resolved without the
                    // alias table, so the resolution has no loop.
                    table = false;
                }
                reversed.pop();
                reversed.extend(alias.segments.iter().rev().cloned());
                leading = alias.leading_colon;
                // The path of an alias is the path of a `use` item.
                in_use = true;
                continue;
            }
            let segments: Vec<String> = reversed.iter().rev().cloned().collect();
            break self.start(at, &segments, leading, in_use)?;
        };
        let target = self.crates.get(start.krate)?.targets.get(start.target)?;
        let mut module = start.module;
        for name in start.rest {
            module.push(name);
            if !target.modules.contains_key(&module) {
                module.pop();
                break;
            }
        }
        if module.is_empty() {
            self.crates.get(start.krate).map(|item| item.name)
        } else {
            target.modules.get(&module)
        }
    }

    /// Step 1 of the resolution, after the aliases.
    fn start(&self, at: At, segments: &[String], leading: bool, in_use: bool) -> Option<Start> {
        let target = self.crates.get(at.krate)?.targets.get(at.target)?;
        let here = |module: Vec<String>, rest: &[String]| Start {
            krate: at.krate,
            target: at.target,
            module,
            rest: rest.to_vec(),
        };
        let (first, rest) = segments.split_first()?;
        if leading {
            return if target.edition_2015 {
                Some(here(Vec::new(), segments))
            } else {
                self.crate_root(target, first, rest)
            };
        }
        match first.as_str() {
            "crate" => return Some(here(Vec::new(), rest)),
            "self" => return Some(here(at.module.to_vec(), rest)),
            "super" => {
                let count = segments.iter().take_while(|name| *name == "super").count();
                let kept = at.module.len().checked_sub(count)?;
                return Some(here(at.module[..kept].to_vec(), &segments[count..]));
            }
            _ => {}
        }
        let mut inside = at.module.to_vec();
        inside.push(first.clone());
        if target.modules.contains_key(&inside) {
            return Some(here(inside, rest));
        }
        if let Some(start) = self.crate_root(target, first, rest) {
            return Some(start);
        }
        (target.edition_2015 && in_use).then(|| here(Vec::new(), segments))
    }

    /// The root of the library target of the crate that the crate name
    /// names in the target.
    fn crate_root(&self, target: &TargetLookup, name: &str, rest: &[String]) -> Option<Start> {
        let krate = *target.crate_names.get(name)?;
        Some(Start {
            krate,
            target: self.crates.get(krate)?.library?,
            module: Vec::new(),
            rest: rest.to_vec(),
        })
    }
}

/// The keywords that start a path; they are never an alias.
fn is_keyword(name: &str) -> bool {
    matches!(name, "crate" | "self" | "super")
}

#[cfg(test)]
mod tests;
