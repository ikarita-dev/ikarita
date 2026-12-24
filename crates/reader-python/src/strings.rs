use std::collections::{BTreeMap, HashMap};

use crate::parse::{PyFile, RefKind};
use crate::parts::Parts;
use crate::paths::{INIT, at_or_below, file_name, folder_of, in_folder};
use crate::resolve::{Module, Search};
use crate::run::Run;
use crate::words::has_tables;

/// One name in a string that finds a file (32c, D623).
pub(crate) struct FoundString {
    pub path: String,
    pub line: u32,
    /// The call and the name, as the code writes them.
    pub written: String,
}

/// The settings that name classes and modules, and how each name counts.
const SETTINGS: [(&str, RefKind); 4] = [
    ("MIDDLEWARE", RefKind::Path),
    ("AUTHENTICATION_BACKENDS", RefKind::Path),
    ("REST_FRAMEWORK", RefKind::Path),
    ("ROOT_URLCONF", RefKind::Module),
];

/// What the names in the strings of an App find.
pub(crate) struct Strings<'r> {
    at: usize,
    search: &'r Search<'r>,
    /// The kept files of the App.
    kept: &'r [&'r str],
    /// The folder of each Django app, by its label.
    labels: BTreeMap<String, String>,
    /// The file of each class of the database models; none for a class that
    /// two files have.
    tables: HashMap<String, Option<String>>,
    /// `AUTH_USER_MODEL` of the settings.
    user: Option<String>,
}

impl<'r> Strings<'r> {
    pub(crate) fn new(
        run: &Run,
        at: usize,
        kept: &'r [&'r str],
        parts: &Parts,
        search: &'r Search<'r>,
    ) -> Self {
        let mut labels = BTreeMap::new();
        for folder in &parts.django[at].apps {
            let config = search.files.code(&in_folder(folder, "apps.py"));
            let classes = config.map_or(&[][..], |file| &file.classes);
            let own = classes.iter().find_map(|class| {
                class.app_label.clone().or_else(|| {
                    let name = class.app_name.as_deref()?;
                    Some(name.rsplit('.').next().unwrap_or(name).to_owned())
                })
            });
            let label = own.unwrap_or_else(|| file_name(folder).to_owned());
            labels.entry(label).or_insert_with(|| folder.clone());
        }
        let mut tables: HashMap<String, Option<String>> = HashMap::new();
        let mut user = None;
        for path in kept {
            let Some(file) = search.files.code(path) else {
                continue;
            };
            if has_tables(file, &parts.tables[at]) {
                for class in &file.classes {
                    tables
                        .entry(class.name.clone())
                        .and_modify(|file| *file = None)
                        .or_insert_with(|| Some((*path).to_owned()));
                }
            }
            for setting in &file.settings {
                if setting.name == "AUTH_USER_MODEL"
                    && let [(name, _)] = setting.texts.as_slice()
                {
                    user.get_or_insert_with(|| name.clone());
                }
            }
        }
        let _ = run;
        Strings {
            at,
            search,
            kept,
            labels,
            tables,
            user,
        }
    }

    /// The file of a class of the models of a Django app.
    fn model_of(&self, folder: &str, class: &str) -> Option<String> {
        let package = in_folder(folder, "models");
        for path in [in_folder(&package, INIT), format!("{package}.py")] {
            if self.search.files.code(&path).is_none() {
                continue;
            }
            let found = self
                .search
                .of_module(self.at, &Module::File(path), class)
                .filter(|found| self.declares(found, class));
            if found.is_some() {
                return found;
            }
        }
        let mut below = self
            .kept
            .iter()
            .filter(|path| at_or_below(folder, path) && self.declares(path, class));
        let first = below.next()?;
        below.next().is_none().then(|| (*first).to_owned())
    }

    fn declares(&self, path: &str, class: &str) -> bool {
        self.search
            .files
            .code(path)
            .is_some_and(|file| file.classes.iter().any(|found| found.name == class))
    }

    /// The file of a model by its name: `Customer`, `customers.Customer`.
    fn model(&self, from: &str, name: &str) -> Option<String> {
        match name.rsplit_once('.') {
            Some((label, class)) => {
                let label = label.rsplit('.').next().unwrap_or(label);
                self.model_of(self.labels.get(label)?, class)
            }
            None => {
                let own = self
                    .labels
                    .values()
                    .filter(|folder| at_or_below(folder, from))
                    .max_by_key(|folder| folder.len())?;
                self.model_of(own, name)
            }
        }
    }

    fn module(&self, from: &str, name: &str) -> Option<String> {
        match self.search.modules.absolute(self.at, from, name)?.0 {
            Module::File(path) => Some(path),
            Module::Folder(_) => None,
        }
    }

    fn find(&self, kind: RefKind, from: &str, name: &str) -> Option<String> {
        match kind {
            RefKind::Model => self.model(from, name),
            RefKind::User => self.model(from, self.user.as_deref()?),
            RefKind::Module => self.module(from, name),
            RefKind::Path => {
                let (module, item) = name.rsplit_once('.')?;
                let (found, _) = self.search.modules.absolute(self.at, from, module)?;
                self.search.of_module(self.at, &found, item)
            }
            RefKind::Table => self.tables.get(name)?.clone(),
        }
    }

    /// The files that the names in the strings of a file find.
    pub(crate) fn of_file(&self, path: &str, file: &PyFile) -> Vec<FoundString> {
        let mut found: Vec<FoundString> = file
            .refs
            .iter()
            .filter_map(|string| {
                let to = self.find(string.kind, path, &string.name)?;
                let name = if string.name.is_empty() {
                    self.user.as_deref().unwrap_or_default()
                } else {
                    &string.name
                };
                Some(FoundString {
                    path: to,
                    line: string.line,
                    written: format!("{} {name}", string.by),
                })
            })
            .collect();
        for setting in &file.settings {
            let Some((_, kind)) = SETTINGS.iter().find(|(name, _)| *name == setting.name) else {
                continue;
            };
            for (name, line) in &setting.texts {
                if let Some(to) = self.find(*kind, path, name) {
                    found.push(FoundString {
                        path: to,
                        line: *line,
                        written: format!("{} {name}", setting.name),
                    });
                }
            }
        }
        // The files in a folder of the same name are not one file.
        found.retain(|string| folder_of(&string.path) != string.path);
        found
    }
}
