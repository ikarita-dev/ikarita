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

/// The names that a file gives, already followed.
type Memory = HashMap<(String, String), Option<String>>;

/// The search of the names of a run; it keeps what it found, and the files
/// that it needs and that are not parsed yet.
pub(crate) struct Search<'r> {
    pub modules: &'r Modules<'r>,
    pub files: &'r PyFiles,
    memory: RefCell<Memory>,
    pub needed: RefCell<BTreeSet<String>>,
}

impl<'r> Search<'r> {
    pub(crate) fn new(modules: &'r Modules<'r>, files: &'r PyFiles) -> Self {
        Search {
            modules,
            files,
            memory: RefCell::new(Memory::new()),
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
                    .unwrap_or_else(|| path.clone()),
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
    fn name(&self, app: usize, path: &str, name: &str, step: usize) -> Option<String> {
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

    fn defined(&self, app: usize, path: &str, name: &str, step: usize) -> Option<String> {
        let inner = || {
            (file_name(path) == INIT)
                .then(|| self.inner(folder_of(path), name))
                .flatten()
        };
        if self.files.reply(path).is_none() {
            self.needed.borrow_mut().insert(path.to_owned());
        }
        let Some(file) = self.files.code(path) else {
            return inner();
        };
        let module = |at: usize| Some(self.modules.module(app, path, file.imports.get(at)?)?.0);
        match file.binds.get(name) {
            Some(Bind::Own) => return Some(path.to_owned()),
            Some(Bind::Import(at, original)) => {
                let Some(module) = module(*at) else {
                    return Some(path.to_owned());
                };
                if original.is_empty() {
                    return match module {
                        Module::File(path) => Some(path),
                        Module::Folder(_) => Some(path.to_owned()),
                    };
                }
                if step >= STEPS {
                    return Some(path.to_owned());
                }
                let next = match &module {
                    Module::Folder(folder) => self.inner(folder, original),
                    Module::File(to) => Some(
                        self.name(app, to, original, step + 1)
                            .unwrap_or_else(|| to.clone()),
                    ),
                };
                return Some(next.unwrap_or_else(|| path.to_owned()));
            }
            None => {}
        }
        if let Some(path) = inner() {
            return Some(path);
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
}

#[cfg(test)]
mod tests;
