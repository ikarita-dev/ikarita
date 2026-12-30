use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

use crate::apps::PyFiles;
use crate::parse::{Bind, Import, Named};
use crate::paths::{INIT, file_name, folder_of, in_folder};

mod modules;

pub(crate) use modules::{Module, Modules};

/// The most re-exports that one name goes through (32c, D622).
const STEPS: usize = 8;

/// One file that an import reaches.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Reached {
    pub path: String,
    /// False when the import works only from the folder of a script.
    pub exact: bool,
}

/// What an import reaches, or why it reaches nothing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    pub files: Vec<Reached>,
    /// True when the App has the first package of the name, but not the
    /// module: a tool often writes such a file.
    pub missing: bool,
}

/// The place of an item: its file, and its name there; no name for the
/// module itself.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Spot {
    pub path: String,
    pub name: Option<String>,
}

impl Spot {
    fn module(path: String) -> Self {
        Spot { path, name: None }
    }

    fn item(path: &str, name: &str) -> Self {
        Spot {
            path: path.to_owned(),
            name: Some(name.to_owned()),
        }
    }
}

/// The names that a file gives, already followed.
type Memory = HashMap<(String, String), Option<Spot>>;

/// The search of the names of a run; it keeps what it found, and the files
/// that it needs and that are not parsed yet.
pub(crate) struct Search<'r> {
    pub modules: &'r Modules<'r>,
    pub files: &'r PyFiles,
    memory: RefCell<Memory>,
    /// What `find` said: each step of the reader asks for the same names.
    found: RefCell<Memory>,
    pub needed: RefCell<BTreeSet<String>>,
}

impl<'r> Search<'r> {
    pub(crate) fn new(modules: &'r Modules<'r>, files: &'r PyFiles) -> Self {
        Search {
            modules,
            files,
            memory: RefCell::new(Memory::new()),
            found: RefCell::new(Memory::new()),
            needed: RefCell::new(BTreeSet::new()),
        }
    }

    /// The files that an import of a file reaches (32c).
    pub(crate) fn import(&self, app: usize, from: &str, import: &Import) -> Found {
        let mut found = Found::default();
        let Some((module, exact)) = self.modules.module(app, from, import) else {
            found.missing = self.modules.has_first(app, from, import)
                && !self.modules.has_stub(app, from, import);
            return found;
        };
        let mut add = |path: String| {
            let reached = Reached { path, exact };
            if !found.files.contains(&reached) {
                found.files.push(reached);
            }
        };
        match (&import.named, module) {
            (Named::Module | Named::Star, Module::File(path)) => add(path),
            (Named::Module | Named::Star, Module::Folder(_)) => {}
            (Named::Names(names), module) => {
                for name in names {
                    if let Some(path) = self.of_module(app, &module, name) {
                        add(path);
                    }
                }
            }
        }
        found
    }

    /// The file of a name of a module: where it is defined, else a module
    /// inside it, else the file of the module (D622).
    pub(crate) fn of_module(&self, app: usize, module: &Module, name: &str) -> Option<String> {
        match module {
            Module::Folder(folder) => self.inner(folder, name),
            Module::File(path) => Some(
                self.name(app, path, name, 0)
                    .map_or_else(|| path.clone(), |spot| spot.path),
            ),
        }
    }

    /// The module `name` in a folder.
    fn inner(&self, folder: &str, name: &str) -> Option<String> {
        match self.modules.at(&in_folder(folder, name))? {
            Module::File(path) => Some(path),
            Module::Folder(_) => None,
        }
    }

    /// The file that defines a name of the file `path`; `None` when the
    /// file does not have the name.
    pub(crate) fn name(&self, app: usize, path: &str, name: &str, step: usize) -> Option<Spot> {
        let key = (path.to_owned(), name.to_owned());
        if let Some(found) = self.memory.borrow().get(&key) {
            return found.clone();
        }
        // A cycle of names finds this answer.
        self.memory.borrow_mut().insert(key.clone(), None);
        let found = self.defined(app, path, name, step);
        self.memory.borrow_mut().insert(key, found.clone());
        found
    }

    fn defined(&self, app: usize, path: &str, name: &str, step: usize) -> Option<Spot> {
        let inner = || {
            (file_name(path) == INIT)
                .then(|| self.inner(folder_of(path), name))
                .flatten()
                .map(Spot::module)
        };
        if self.files.reply(path).is_none() {
            self.needed.borrow_mut().insert(path.to_owned());
        }
        let Some(file) = self.files.code(path) else {
            return inner();
        };
        let module = |at: usize| Some(self.modules.module(app, path, file.imports.get(at)?)?.0);
        match file.binds.get(name) {
            Some(Bind::Own) => return Some(Spot::item(path, name)),
            Some(Bind::Import(at, original)) => {
                let Some(module) = module(*at) else {
                    return Some(Spot::item(path, name));
                };
                if original.is_empty() {
                    return match module {
                        Module::File(path) => Some(Spot::module(path)),
                        Module::Folder(_) => Some(Spot::item(path, name)),
                    };
                }
                if step >= STEPS {
                    return Some(Spot::item(path, name));
                }
                let next = match &module {
                    Module::Folder(folder) => self.inner(folder, original).map(Spot::module),
                    Module::File(to) => Some(
                        self.name(app, to, original, step + 1)
                            .unwrap_or_else(|| Spot::item(to, original)),
                    ),
                };
                return Some(next.unwrap_or_else(|| Spot::item(path, name)));
            }
            None => {}
        }
        if let Some(spot) = inner() {
            return Some(spot);
        }
        if step >= STEPS {
            return None;
        }
        let mut seen = HashSet::new();
        file.stars.iter().rev().find_map(|at| {
            let Some(Module::File(to)) = module(*at) else {
                return None;
            };
            if !seen.insert(to.clone()) {
                return None;
            }
            if self.files.reply(&to).is_none() {
                self.needed.borrow_mut().insert(to.clone());
            }
            // A star import takes the names of `__all__`, else each name
            // that does not start with `_`.
            let given = self.files.code(&to).and_then(|file| file.all.as_ref());
            let takes = match given {
                Some(all) => all.iter().any(|given| given == name),
                None => !name.starts_with('_'),
            };
            takes.then(|| self.name(app, &to, name, step + 1)).flatten()
        })
    }

    /// The item that a full name of a file names: `shop.views.index`,
    /// `.views.index`, or a name of the file itself. What stays after an
    /// item is in its name: `app.cli`.
    pub(crate) fn find(&self, app: usize, from: &str, full: &str) -> Option<Spot> {
        let key = (from.to_owned(), full.to_owned());
        if let Some(found) = self.found.borrow().get(&key) {
            return found.clone();
        }
        let found = self.search(app, from, full);
        self.found.borrow_mut().insert(key, found.clone());
        found
    }

    fn search(&self, app: usize, from: &str, full: &str) -> Option<Spot> {
        let rest = full.trim_start_matches('.');
        let level = u32::try_from(full.len() - rest.len()).ok()?;
        let names: Vec<&str> = rest.split('.').filter(|name| !name.is_empty()).collect();
        let mut own = false;
        if level == 0 {
            let first = names.first()?;
            let file = self.files.code(from)?;
            own = !matches!(file.binds.get(*first), Some(Bind::Import(..)));
            // `app.api.main` is the module of an import, also when the file
            // has a value `app`.
            let imported = file.imports.iter().any(|import| {
                let below = |rest: &str| rest.is_empty() || rest.starts_with('.');
                import.level == 0
                    && match full.strip_prefix(import.module.as_str()) {
                        Some("") => file.binds.get(*first) != Some(&Bind::Own),
                        Some(rest) => below(rest),
                        // `import a.b.c` also gives the name `a`.
                        None => {
                            import.module.split('.').next() == Some(first)
                                && file.binds.get(*first) != Some(&Bind::Own)
                        }
                    }
            });
            if own && !imported {
                // A star import can give the name.
                let star = (!file.stars.is_empty() && !file.binds.contains_key(*first))
                    .then(|| self.name(app, from, first, 0))
                    .flatten();
                return Some(match star {
                    Some(Spot { path, name: None }) => {
                        return self.below(app, Module::File(path), &names[1..]);
                    }
                    Some(Spot {
                        path,
                        name: Some(name),
                    }) => {
                        let full = [&[name.as_str()], &names[1..]].concat().join(".");
                        Spot::item(&path, &full)
                    }
                    None => Spot::item(from, rest),
                });
            }
        }
        let found = self.dotted(app, from, level, &names);
        found.or_else(|| own.then(|| Spot::item(from, rest)))
    }

    /// The item that a name in a string names: `"shop.urls"`. No name of the
    /// file itself counts.
    pub(crate) fn absolute(&self, app: usize, from: &str, full: &str) -> Option<Spot> {
        let names: Vec<&str> = full.split('.').collect();
        let valid = names.iter().all(|name| !name.is_empty());
        valid.then(|| self.dotted(app, from, 0, &names)).flatten()
    }

    /// The longest module of the names, and what the rest names in it.
    fn dotted(&self, app: usize, from: &str, level: u32, names: &[&str]) -> Option<Spot> {
        (0..=names.len()).rev().find_map(|count| {
            let import = Import {
                module: names[..count].join("."),
                level,
                named: Named::Module,
                line: 0,
            };
            if count == 0 && level == 0 {
                return None;
            }
            let (module, _) = self.modules.module(app, from, &import)?;
            self.below(app, module, &names[count..])
        })
    }

    /// The item that the names name from a module.
    fn below(&self, app: usize, module: Module, names: &[&str]) -> Option<Spot> {
        let Some((first, rest)) = names.split_first() else {
            return match module {
                Module::File(path) => Some(Spot::module(path)),
                Module::Folder(_) => None,
            };
        };
        let spot = match module {
            Module::Folder(folder) => Spot::module(self.inner(&folder, first)?),
            Module::File(path) => self.name(app, &path, first, 0)?,
        };
        if rest.is_empty() {
            return Some(spot);
        }
        match &spot.name {
            None => self.below(app, Module::File(spot.path), rest),
            Some(name) => Some(Spot::item(
                &spot.path,
                &format!("{name}.{}", rest.join(".")),
            )),
        }
    }
}

#[cfg(test)]
mod tests;
