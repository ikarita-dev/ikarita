//! The relations of the code (04c, "use lines and paths in Rust code" and
//! "Binding names"): the crate names of each target, the alias table of
//! each module, the resolution of each path, the binding names, and one
//! fact for each from, to, fact and file, with the lowest line.

use std::collections::{BTreeMap, HashMap};

use ikarita_model::{
    FactKind, NotLookedFor, PartFact, Place, SharedName, SharedNameType, StableName, UsesFact,
    UsesTarget,
};

use crate::code::{BindingName, CodePath, ScopeCode};
use crate::crates::Crate;
use crate::lookup::{AliasTable, At, Lookup};
use crate::module_ids::ROOT;
use crate::packages::Extra;
use crate::parts::CrateCode;
use crate::walk::Scope;

pub(crate) use crate_names::lookup;
pub(crate) use handlers::handler_owners;

/// The entry for a binding method whose argument is not a string literal
/// or a string constant (04c, 04d, D363).
pub(crate) const NOT_LITERAL: &str =
    "binding names that are not a string literal or a string constant";

/// The facts of the code of the crates, and the entries of the binding
/// calls that are not a string literal. `codes` is in the order of
/// `crates`; `parts` are the parts of the reader, for the rule of
/// containment.
pub(crate) fn code_facts(
    crates: &[Crate],
    codes: &[CrateCode],
    parts: &[PartFact],
) -> (Vec<UsesFact>, Vec<NotLookedFor>, Extra) {
    let lookup = crate_names::lookup(crates, codes);
    let (found, entries, extra) = collect(&lookup, crates, codes);
    (found.facts(parts), entries, extra)
}

/// The facts of each module of each target, before the rule of
/// containment.
fn collect(
    lookup: &Lookup,
    crates: &[Crate],
    codes: &[CrateCode],
) -> (Found, Vec<NotLookedFor>, Extra) {
    let strings = constants::Strings::of(codes);
    let mut found = Found::default();
    let mut entries = Vec::new();
    let mut extra = Extra::default();
    for (krate, (item, code)) in crates.iter().zip(codes).enumerate() {
        let bindings = item.normal.contains("worker");
        for (target, target_code) in code.targets.iter().enumerate() {
            for (module, scopes) in modules_of(&target_code.scopes) {
                let from = if module == ROOT {
                    Some(target_code.root.as_ref().unwrap_or(&code.name))
                } else {
                    target_code.modules.get(&module)
                };
                let Some(from) = from else {
                    continue;
                };
                let at = At {
                    krate,
                    target,
                    node: module,
                };
                let table =
                    lookup.alias_table(at, aliases(scopes.iter().map(|scope| scope.code())));
                let mut module_facts = ModuleFacts {
                    lookup,
                    at,
                    from,
                    krate: item,
                    bindings,
                    strings: &strings,
                    found: &mut found,
                    entries: &mut entries,
                    extra: &mut extra,
                };
                for scope in &scopes {
                    module_facts.scope(scope.code(), &table, &scope.file);
                }
            }
        }
    }
    (found, entries, extra)
}

/// The aliases of the `use` paths of some code, in source order.
fn aliases<'c>(
    codes: impl Iterator<Item = &'c ScopeCode>,
) -> impl Iterator<Item = (&'c str, &'c CodePath)> {
    codes.flat_map(|code| {
        code.uses
            .iter()
            .filter_map(|used| used.alias.as_deref().map(|alias| (alias, &used.path)))
    })
}

/// The facts of the code of one module M.
struct ModuleFacts<'l, 'a> {
    lookup: &'l Lookup<'a>,
    at: At,
    from: &'l StableName,
    krate: &'l Crate,
    bindings: bool,
    strings: &'l constants::Strings,
    found: &'l mut Found,
    entries: &'l mut Vec<NotLookedFor>,
    extra: &'l mut Extra,
}

impl ModuleFacts<'_, '_> {
    /// The facts of one scope of M, and of the modules inside its bodies:
    /// their code is code of M, with the alias table of their own `use`
    /// items.
    fn scope(&mut self, code: &ScopeCode, table: &AliasTable, file: &str) {
        let mut tables: Vec<AliasTable> = Vec::new();
        let mut stack: Vec<(&ScopeCode, Option<usize>)> = vec![(code, None)];
        while let Some((code, own)) = stack.pop() {
            let table = own.and_then(|at| tables.get(at)).unwrap_or(table);
            self.code(code, table, file);
            for inner in &code.inner {
                let aliases = aliases(std::iter::once(inner));
                tables.push(self.lookup.alias_table(self.at, aliases));
                stack.push((inner, Some(tables.len() - 1)));
            }
        }
    }

    fn code(&mut self, code: &ScopeCode, table: &AliasTable, file: &str) {
        let paths = code
            .uses
            .iter()
            .map(|used| (&used.path, true))
            .chain(code.paths.iter().map(|path| (path, false)));
        for (path, in_use) in paths {
            let Some(to) = self.lookup.resolve(self.at, path, in_use, table) else {
                let krate = (self.at.krate, self.krate);
                let first = path.segments.first().filter(|_| !in_use);
                let alias = first.and_then(|first| {
                    let mut uses = code.uses.iter();
                    uses.find(|used| used.alias.as_ref() == Some(first))
                });
                let alias = alias.map(|used| &used.path);
                self.extra.path(self.from, krate, (path, alias), file);
                continue;
            };
            if to == self.from {
                continue;
            }
            let fact = if in_use {
                FactKind::UseLine
            } else {
                FactKind::Path
            };
            let to = UsesTarget::Part(to.clone());
            self.found.add(self.from, to, fact, file, path.line);
        }
        self.extra.variables(self.from, code, self.bindings, file);
        self.extra.addresses(self.from, code, file);
        self.extra.folders(self.from, self.krate, code, file);
        if !self.bindings {
            return;
        }
        for call in &code.bindings {
            let name = match &call.name {
                BindingName::Literal(name) => Some((name.as_str(), call.line)),
                BindingName::Path(path) => self
                    .strings
                    .text(self.lookup, self.at, path, table)
                    .map(|name| (name, path.line)),
                BindingName::Other => None,
            };
            match name {
                Some((name, line)) => {
                    let shared = SharedName {
                        name_type: SharedNameType::Binding,
                        kind: call.kind.into(),
                        name: name.to_owned(),
                    };
                    let to = UsesTarget::Shared(shared);
                    self.found.add(self.from, to, FactKind::Binding, file, line);
                }
                None => self.entries.push(NotLookedFor {
                    text: NOT_LITERAL.to_owned(),
                    place: Some(Place::line(file, call.line)),
                }),
            }
        }
    }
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

    /// The facts, without a fact between a part and a part that contains
    /// it. Each pair is checked one time, after the duplicates are gone.
    fn facts(self, parts: &[PartFact]) -> Vec<UsesFact> {
        let parents: HashMap<&StableName, Option<&StableName>> = parts
            .iter()
            .map(|part| (&part.name, part.parent.as_ref()))
            .collect();
        let mut kept: HashMap<(StableName, StableName), bool> = HashMap::new();
        self.lowest
            .into_iter()
            .filter(|((from, target, _, _), _)| match target {
                UsesTarget::Part(to) => {
                    *kept.entry((from.clone(), to.clone())).or_insert_with(|| {
                        !contains(to, from, &parents) && !contains(from, to, &parents)
                    })
                }
                UsesTarget::Shared(_) => true,
            })
            .map(|((from, target, fact, path), line)| UsesFact {
                from,
                target,
                fact,
                name: None,
                place: Place::line(&path, line),
            })
            .collect()
    }
}

/// The scopes of each module path, in the order of the first scope of
/// each path, each list in the order of the walk.
fn modules_of(scopes: &[Scope]) -> Vec<(usize, Vec<&Scope>)> {
    let mut modules: Vec<(usize, Vec<&Scope>)> = Vec::new();
    let mut at: HashMap<usize, usize> = HashMap::new();
    for scope in scopes {
        match at.get(&scope.module) {
            Some(&index) => modules[index].1.push(scope),
            None => {
                at.insert(scope.module, modules.len());
                modules.push((scope.module, vec![scope]));
            }
        }
    }
    modules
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

#[cfg(test)]
mod binary_tests;
mod constants;
mod crate_names;
mod handlers;

#[cfg(test)]
pub(crate) mod tests;
