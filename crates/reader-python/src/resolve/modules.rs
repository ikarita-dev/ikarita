use std::collections::HashMap;

use crate::apps::Apps;
use crate::manifest::normal;
use crate::parse::Import;
use crate::paths::{INIT, Repo, at_or_below, below, file_name, folder_of, in_folder, join};

/// What a dotted name finds in the repository.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Module {
    File(String),
    /// A folder with no `__init__.py`: a namespace.
    Folder(String),
}

/// Where the modules of the Apps are (32c, "The roots").
pub(crate) struct Modules<'r> {
    repo: &'r Repo<'r>,
    /// The roots of each App, in the order of the search.
    roots: Vec<Vec<String>>,
    /// For each App, a package below a folder that is no package, by its
    /// name: its root, when only one folder has it.
    below: Vec<HashMap<String, Option<String>>>,
    /// For each App, the Apps of the repository that it names.
    deps: Vec<Vec<usize>>,
    /// The App of each package name, in the form of an import: a name that
    /// two Apps have is no name.
    named: HashMap<String, Option<usize>>,
}

impl<'r> Modules<'r> {
    pub(crate) fn new(repo: &'r Repo<'r>, apps: &Apps, deps: Vec<Vec<usize>>) -> Self {
        let mut roots = Vec::new();
        let mut below_folders = Vec::new();
        for (at, app) in apps.list.iter().enumerate() {
            let mut list: Vec<String> = Vec::new();
            let mut add = |root: String| {
                if !list.contains(&root) {
                    list.push(root);
                }
            };
            for root in apps.manifest(at).map_or(&[][..], |m| &m.roots) {
                add(root.clone());
            }
            let src = in_folder(&app.folder, "src");
            if repo.has_python(&src) && !repo.is_package(&src) {
                add(src);
            }
            for manage in &app.manage {
                add(folder_of(manage).to_owned());
            }
            add(app.folder.clone());
            let mut found: HashMap<String, Option<String>> = HashMap::new();
            for path in repo.files.iter().filter(|path| path.ends_with(".py")) {
                if !at_or_below(&app.folder, path) || apps.owner(path) != Some(at) {
                    continue;
                }
                let names: Vec<&str> = below(&app.folder, path).split('/').collect();
                let [first, second, ..] = names.as_slice() else {
                    continue;
                };
                let folder = in_folder(&app.folder, first);
                if repo.is_package(&folder) || list.contains(&folder) {
                    continue;
                }
                let name = second.strip_suffix(".py").unwrap_or(second);
                found
                    .entry(name.to_owned())
                    .and_modify(|root| {
                        if root.as_ref() != Some(&folder) {
                            *root = None;
                        }
                    })
                    .or_insert(Some(folder));
            }
            roots.push(list);
            below_folders.push(found);
        }
        let mut named: HashMap<String, Option<usize>> = HashMap::new();
        for at in 0..apps.list.len() {
            if let Some(name) = apps.manifest(at).and_then(|m| m.name.as_deref()) {
                named
                    .entry(normal(name).replace('-', "_"))
                    .and_modify(|app| *app = None)
                    .or_insert(Some(at));
            }
        }
        Modules {
            repo,
            roots,
            below: below_folders,
            deps,
            named,
        }
    }

    /// The folders where the module names of an App start.
    pub(crate) fn roots(&self, app: usize) -> &[String] {
        &self.roots[app]
    }

    /// The module of a path in a root: a package, a file, then a namespace,
    /// in the order of Python.
    pub(super) fn at(&self, path: &str) -> Option<Module> {
        let init = in_folder(path, INIT);
        if self.repo.has(&init) {
            return Some(Module::File(init));
        }
        let file = format!("{path}.py");
        if path != "." && self.repo.has(&file) {
            return Some(Module::File(file));
        }
        self.repo
            .has_python(path)
            .then(|| Module::Folder(path.to_owned()))
    }

    fn in_root(&self, root: &str, dotted: &str) -> Option<Module> {
        self.at(&in_folder(root, &dotted.replace('.', "/")))
    }

    /// The module of an absolute name, from a file of the App; and if it is
    /// exact.
    pub(crate) fn absolute(&self, app: usize, from: &str, dotted: &str) -> Option<(Module, bool)> {
        let first = dotted.split('.').next().unwrap_or(dotted);
        let own = |app: usize| {
            let roots = self.roots[app].iter();
            let extra = self.below[app].get(first).into_iter().flatten();
            // A namespace is the last answer: a package of another root
            // with the same name wins.
            let found: Vec<Module> = roots
                .chain(extra)
                .filter_map(|root| self.in_root(root, dotted))
                .collect();
            let file = found
                .iter()
                .find(|module| matches!(module, Module::File(_)))
                .cloned();
            file.or_else(|| found.into_iter().next())
        };
        if let Some(module) = own(app) {
            return Some((module, true));
        }
        let folder = folder_of(from);
        if !self.repo.is_package(folder)
            && let Some(module @ Module::File(_)) = self.in_root(folder, dotted)
        {
            return Some((module, false));
        }
        // A package of the repository that the manifest does not name, for
        // example an optional one: the import itself names it.
        let other = self.named.get(first).copied().flatten();
        self.deps[app]
            .iter()
            .copied()
            .chain(other)
            .find_map(own)
            .map(|module| (module, true))
    }

    /// The module of a relative name.
    fn relative(&self, from: &str, level: u32, dotted: &str) -> Option<Module> {
        let up = "../".repeat(usize::try_from(level).ok()?.checked_sub(1)?.min(64));
        let folder = join(folder_of(from), &up)?;
        if dotted.is_empty() {
            return self.at(&folder);
        }
        self.in_root(&folder, dotted)
    }

    pub(crate) fn module(&self, app: usize, from: &str, import: &Import) -> Option<(Module, bool)> {
        if import.level > 0 {
            return self
                .relative(from, import.level, &import.module)
                .map(|module| (module, true));
        }
        self.absolute(app, from, &import.module)
    }

    /// True when the App has the first name of a module.
    pub(super) fn has_first(&self, app: usize, from: &str, import: &Import) -> bool {
        if import.level > 0 {
            return true;
        }
        let first = import.module.split('.').next().unwrap_or_default();
        import.module != first
            && matches!(
                self.absolute(app, from, first),
                Some((Module::File(path), true)) if file_name(&path) == INIT
            )
    }

    /// True for a compiled module that the repository describes with a stub.
    pub(super) fn has_stub(&self, app: usize, from: &str, import: &Import) -> bool {
        let path = import.module.replace('.', "/");
        let stub = |root: &str| self.repo.has(&format!("{}.pyi", in_folder(root, &path)));
        if import.level > 0 {
            let up = "../".repeat(usize::try_from(import.level - 1).unwrap_or(0).min(64));
            return join(folder_of(from), &up).is_some_and(|folder| stub(&folder));
        }
        self.roots[app].iter().any(|root| stub(root))
    }
}
