use std::collections::{BTreeSet, HashMap};

use crate::composer::Composer;
use crate::paths::at_or_below;
use crate::run::Run;

/// Where an App finds the file of a class or a function by its name (31c,
/// D566, D568).
pub(crate) struct Index<'r> {
    /// The `composer.json` files whose `autoload` counts, in order: the one
    /// of the App, those of the packages of the repository that it names,
    /// then those in the folders above it, the nearest first.
    manifests: Vec<&'r Composer>,
    /// The Apps whose declarations count: the App, then those packages.
    apps: Vec<usize>,
}

/// The file that declares each name, when only one does.
#[derive(Default)]
pub(crate) struct Declared {
    classes: HashMap<String, Option<String>>,
    functions: HashMap<String, Option<String>>,
}

fn declare(table: &mut HashMap<String, Option<String>>, name: &str, path: &str) {
    table
        .entry(name.to_owned())
        .and_modify(|file| {
            if file.as_deref() != Some(path) {
                *file = None;
            }
        })
        .or_insert_with(|| Some(path.to_owned()));
}

impl Declared {
    pub(crate) fn class(&mut self, name: &str, path: &str) {
        declare(&mut self.classes, name, path);
    }

    pub(crate) fn function(&mut self, name: &str, path: &str) {
        declare(&mut self.functions, name, path);
    }
}

impl<'r> Index<'r> {
    /// The index of the App `at`; `deps` are the Apps of the packages that
    /// each App names.
    pub(crate) fn new(run: &'r Run, at: usize, deps: &[Vec<usize>]) -> Self {
        // A package that a package names is installed too.
        let mut apps = vec![at];
        let mut next = 0;
        while let Some(app) = apps.get(next).copied() {
            for dep in &deps[app] {
                if !apps.contains(dep) {
                    apps.push(*dep);
                }
            }
            next += 1;
        }
        let mut manifests: Vec<&Composer> = apps
            .iter()
            .filter_map(|app| run.apps.composer(*app))
            .collect();
        let folder = run.apps.list[at].folder.as_str();
        let mut above: Vec<&Composer> = run
            .apps
            .composers
            .values()
            .filter(|composer| {
                composer.folder() != folder && at_or_below(composer.folder(), folder)
            })
            .collect();
        above.sort_by_key(|composer| std::cmp::Reverse(composer.path.len()));
        let known: BTreeSet<&str> = manifests.iter().map(|c| c.path.as_str()).collect();
        above.retain(|composer| !known.contains(composer.path.as_str()));
        manifests.extend(above);
        Index { manifests, apps }
    }

    /// The file of a class by its full name: the first file of the
    /// repository in the order of Composer, also a file that the map leaves
    /// out; else the one kept file that declares it.
    pub(crate) fn class(
        &self,
        repo: &[String],
        declared: &[Declared],
        name: &str,
    ) -> Option<String> {
        let holds = |path: &str| {
            repo.binary_search_by(|file| file.as_str().cmp(path))
                .is_ok()
        };
        self.manifests
            .iter()
            .find_map(|composer| composer.autoload.file_of(name, holds))
            .or_else(|| {
                self.apps
                    .iter()
                    .find_map(|app| declared[*app].classes.get(name).cloned())
                    .flatten()
            })
    }

    /// The one kept file that declares the first of the names that a
    /// function has.
    pub(crate) fn function(&self, declared: &[Declared], names: &[String]) -> Option<String> {
        names.iter().find_map(|name| {
            self.apps
                .iter()
                .find_map(|app| declared[*app].functions.get(name).cloned())
                .flatten()
        })
    }
}
