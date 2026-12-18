//! The resolution of one path by its text (04c, "The resolution of one
//! path"): the start (`crate`, `self`, `super`, a leading `::`, an alias,
//! a module inside the module, a crate name, the root in edition 2015),
//! then the deepest module that the text names and that exists (D132).
//! There is no type-check and no macro expansion. Each module path has a
//! number with a map of its children, so each name of a path costs one
//! step, and each alias of a module is resolved one time.

use std::cell::Cell;
use std::collections::{HashMap, HashSet};

use ikarita_model::StableName;

use crate::code::CodePath;
use crate::module_ids::{ModuleIds, ROOT};

/// The module trees of all crates of the tree, and the crate names of
/// each target.
pub(crate) struct Lookup<'a> {
    pub crates: Vec<CrateLookup<'a>>,
    /// The number of steps of the resolutions, for the tests of the time.
    steps: Cell<u64>,
}

/// One crate.
pub(crate) struct CrateLookup<'a> {
    pub name: &'a StableName,
    /// The module paths of the crate.
    pub ids: &'a ModuleIds,
    /// The index of its library target.
    pub library: Option<usize>,
    pub targets: Vec<TargetLookup<'a>>,
}

/// One target that counts.
pub(crate) struct TargetLookup<'a> {
    /// The stable name of each module of the target, by the number of its
    /// path; a test module is not in it.
    pub modules: &'a HashMap<usize, StableName>,
    pub edition_2015: bool,
    /// The crate names of the target, each with the index of its crate,
    /// whose library target it names.
    pub crate_names: HashMap<String, usize>,
}

/// Where a path is: the number of the module M in the target T of the
/// crate A.
#[derive(Clone, Copy, Debug)]
pub(crate) struct At {
    pub krate: usize,
    pub target: usize,
    pub node: usize,
}

/// A place in a module tree during a walk. `complete` is false when the
/// walk stopped at a name that is not a module: the names after it do not
/// go deeper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Pos {
    krate: usize,
    target: usize,
    node: usize,
    complete: bool,
}

/// The aliases of one alias table (04c), each resolved one time. An alias
/// on a cycle, or whose path starts with an alias on a cycle, gives no
/// relation.
pub(crate) struct AliasTable {
    resolved: HashMap<String, Option<Pos>>,
    /// The path of each alias, for a string constant (D363).
    paths: HashMap<String, CodePath>,
}

impl Lookup<'_> {
    pub(crate) fn new(crates: Vec<CrateLookup<'_>>) -> Lookup<'_> {
        Lookup {
            crates,
            steps: Cell::new(0),
        }
    }

    /// The number of steps of all resolutions so far.
    #[cfg(test)]
    pub(crate) fn steps(&self) -> u64 {
        self.steps.get()
    }

    fn step(&self) {
        self.steps.set(self.steps.get() + 1);
    }

    fn target(&self, krate: usize, target: usize) -> Option<&TargetLookup<'_>> {
        self.crates.get(krate)?.targets.get(target)
    }

    /// The module of the target with the path of the node and one name.
    fn child(&self, krate: usize, target: usize, node: usize, name: &str) -> Option<usize> {
        let child = self.crates.get(krate)?.ids.find(node, name)?;
        self.target(krate, target)?
            .modules
            .contains_key(&child)
            .then_some(child)
    }

    /// The part that the path names, as written in M: the deepest module
    /// that exists, or the crate when the walk stays at a root. `None`
    /// for no relation. `in_use` is true for a path of a `use` item.
    pub(crate) fn resolve(
        &self,
        at: At,
        path: &CodePath,
        in_use: bool,
        table: &AliasTable,
    ) -> Option<&StableName> {
        let pos = match head(path, &|name| table.resolved.contains_key(name)) {
            Some((name, from)) => {
                self.step();
                let pos = (*table.resolved.get(name)?)?;
                self.walk(pos, &path.segments[from..])
            }
            None => self.start(at, path, in_use)?,
        };
        self.name(pos)
    }

    /// The alias table of the `use` paths of one scope: each alias of a
    /// path that is not a glob, the first in source order.
    pub(crate) fn alias_table<'p>(
        &self,
        at: At,
        aliases: impl IntoIterator<Item = (&'p str, &'p CodePath)>,
    ) -> AliasTable {
        let mut paths: HashMap<&str, &CodePath> = HashMap::new();
        for (alias, path) in aliases {
            paths.entry(alias).or_insert(path);
        }
        let mut resolved: HashMap<String, Option<Pos>> = HashMap::new();
        for &alias in paths.keys() {
            if resolved.contains_key(alias) {
                continue;
            }
            // Follow the chain of aliases until a path that starts with no
            // alias, an alias that is resolved, or a cycle.
            let mut chain: Vec<(&str, usize)> = Vec::new();
            let mut current = alias;
            let mut on_chain: HashSet<&str> = HashSet::new();
            let mut result = loop {
                self.step();
                if let Some(done) = resolved.get(current) {
                    break *done;
                }
                if !on_chain.insert(current) {
                    break None;
                }
                let Some(path) = paths.get(current) else {
                    break None;
                };
                match head(path, &|name| paths.contains_key(name)) {
                    // `use log::log;`: that path is resolved without the
                    // alias table, so the resolution has no loop.
                    Some((next, from)) if next != current => {
                        chain.push((current, from));
                        current = next;
                    }
                    _ => {
                        let start = self.start(at, path, true);
                        resolved.insert(current.to_owned(), start);
                        break start;
                    }
                }
            };
            for (name, from) in chain.into_iter().rev() {
                result = result.and_then(|pos| {
                    paths
                        .get(name)
                        .map(|path| self.walk(pos, &path.segments[from..]))
                });
                resolved.insert(name.to_owned(), result);
            }
        }
        let paths = paths
            .into_iter()
            .map(|(alias, path)| (alias.to_owned(), path.clone()))
            .collect();
        AliasTable { resolved, paths }
    }

    /// Step 1 of the resolution with no alias, then the walk.
    fn start(&self, at: At, path: &CodePath, in_use: bool) -> Option<Pos> {
        self.step();
        let target = self.target(at.krate, at.target)?;
        let here = |node: usize| Pos {
            krate: at.krate,
            target: at.target,
            node,
            complete: true,
        };
        let segments = &path.segments;
        let (first, rest) = segments.split_first()?;
        if path.leading_colon {
            return if target.edition_2015 {
                Some(self.walk(here(ROOT), segments))
            } else {
                self.crate_root(target, first, rest)
            };
        }
        match first.as_str() {
            "crate" => return Some(self.walk(here(ROOT), rest)),
            "self" => return Some(self.walk(here(at.node), rest)),
            "super" => {
                let mut node = at.node;
                let mut count = 0;
                for _ in segments.iter().take_while(|name| *name == "super") {
                    self.step();
                    node = self.crates.get(at.krate)?.ids.parent(node)?;
                    count += 1;
                }
                return Some(self.walk(here(node), &segments[count..]));
            }
            _ => {}
        }
        if let Some(inside) = self.child(at.krate, at.target, at.node, first) {
            return Some(self.walk(here(inside), rest));
        }
        if let Some(start) = self.crate_root(target, first, rest) {
            return Some(start);
        }
        (target.edition_2015 && in_use).then(|| self.walk(here(ROOT), segments))
    }

    /// The root of the library target of the crate that the crate name
    /// names in the target, and the walk of the names after it.
    fn crate_root(&self, target: &TargetLookup<'_>, name: &str, rest: &[String]) -> Option<Pos> {
        let krate = *target.crate_names.get(name)?;
        let root = Pos {
            krate,
            target: self.crates.get(krate)?.library?,
            node: ROOT,
            complete: true,
        };
        Some(self.walk(root, rest))
    }

    /// Step 2: each next name while it is a module inside the current one.
    fn walk(&self, mut pos: Pos, names: &[String]) -> Pos {
        for name in names {
            if !pos.complete {
                break;
            }
            self.step();
            match self.child(pos.krate, pos.target, pos.node, name) {
                Some(child) => pos.node = child,
                None => pos.complete = false,
            }
        }
        pos
    }

    /// Step 3: the part of the module, or the crate at a root.
    fn name(&self, pos: Pos) -> Option<&StableName> {
        if pos.node == ROOT {
            return self.crates.get(pos.krate).map(|item| item.name);
        }
        self.target(pos.krate, pos.target)?.modules.get(&pos.node)
    }
}

/// The alias that starts the path, and the index of the names after it:
/// the first name, or the name after `self` (`self::a::b`), when it is an
/// alias. A keyword and a leading `::` are never an alias.
fn head<'p>(path: &'p CodePath, is_alias: &dyn Fn(&str) -> bool) -> Option<(&'p str, usize)> {
    if path.leading_colon {
        return None;
    }
    let first = path.segments.first()?;
    if first == "self" {
        let second = path.segments.get(1)?;
        return (!is_keyword(second) && is_alias(second)).then_some((second.as_str(), 2));
    }
    (!is_keyword(first) && is_alias(first)).then_some((first.as_str(), 1))
}

/// The keywords that start a path; they are never an alias.
fn is_keyword(name: &str) -> bool {
    matches!(name, "crate" | "self" | "super")
}

mod constant;
#[cfg(test)]
mod tests;
