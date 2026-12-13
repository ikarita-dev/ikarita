//! The module paths of one crate, each with one number: a path is its
//! parent and one name, so a deeper path costs one step, not the length
//! of the path. The same path in two targets has the same number.

use std::collections::HashMap;

/// The number of the root of a target: the empty module path.
pub(crate) const ROOT: usize = 0;

/// The module paths of one crate.
#[derive(Debug)]
pub(crate) struct ModuleIds {
    parents: Vec<Option<usize>>,
    names: Vec<String>,
    children: Vec<HashMap<String, usize>>,
}

impl Default for ModuleIds {
    fn default() -> Self {
        ModuleIds {
            parents: vec![None],
            names: vec![String::new()],
            children: vec![HashMap::new()],
        }
    }
}

impl ModuleIds {
    /// The number of the path of the parent and one more name; a new
    /// number for a new path.
    pub(crate) fn child(&mut self, parent: usize, name: &str) -> usize {
        if let Some(found) = self.find(parent, name) {
            return found;
        }
        let id = self.names.len();
        self.parents.push(Some(parent));
        self.names.push(name.to_owned());
        self.children.push(HashMap::new());
        if let Some(children) = self.children.get_mut(parent) {
            children.insert(name.to_owned(), id);
        }
        id
    }

    /// The number of the path of the parent and one more name, if it has
    /// one.
    pub(crate) fn find(&self, parent: usize, name: &str) -> Option<usize> {
        self.children.get(parent)?.get(name).copied()
    }

    pub(crate) fn parent(&self, id: usize) -> Option<usize> {
        self.parents.get(id).copied().flatten()
    }

    /// The last name of the path; the empty text for the root.
    pub(crate) fn name(&self, id: usize) -> &str {
        self.names.get(id).map_or("", String::as_str)
    }

    /// The names of the path, from the root.
    pub(crate) fn segments(&self, id: usize) -> Vec<&str> {
        let mut names = Vec::new();
        let mut at = id;
        while let Some(parent) = self.parent(at) {
            names.push(self.name(at));
            at = parent;
        }
        names.reverse();
        names
    }

    /// The number of a path from the root, if it has one.
    #[cfg(test)]
    pub(crate) fn path(&self, names: &[&str]) -> Option<usize> {
        names.iter().try_fold(ROOT, |at, name| self.find(at, name))
    }
}

#[cfg(test)]
mod tests;
