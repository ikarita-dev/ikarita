use std::collections::BTreeSet;

use ikarita_jsonc::yaml;
use ikarita_model::{Place, ReaderError};

use super::{Drawn, Target, ViewName, methods, plain_parameters, slashed};
use crate::apps::{App, Source};
use crate::child::PhpFiles;
use crate::entries::{PACKAGE_ROUTES, PARTIAL, REFUSED, UNREADABLE_ROUTES, entry};
use crate::parse::{HOLE, Root, Value};
use crate::paths::{at_or_below, folder_of, in_folder, join};

mod attributes;
mod config;

/// The pattern of a route of Symfony (03c).
pub(crate) const ROUTE: &str = "symfony-route";
/// The largest route file.
const LIMIT: usize = 4 << 20;
/// The bytes of a route file that are one step of the budget.
const STEP: usize = 16;
/// The controllers of Symfony itself that answer with no code of the app.
const FRAMEWORK: &str = "Symfony\\Bundle\\FrameworkBundle\\Controller\\";

/// The controllers that a configuration loads with their attributes.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Resource {
    /// A folder or a file; `None` for each controller of the app.
    path: Option<String>,
    prefixes: Vec<String>,
}

/// The work on one App.
struct Symfony<'a> {
    repo: &'a [String],
    app: &'a App,
    files: &'a mut PhpFiles,
    resources: Vec<Resource>,
    /// The route files that are read, in each scope one time.
    read: BTreeSet<String>,
    /// The route files that the reader is in: two can load each other.
    open: Vec<String>,
    /// True when a route file cannot be read, or loads a path that is not
    /// fixed.
    dynamic: bool,
    out: Drawn,
}

/// The routes of a Symfony app or bundle: `mine` are its kept files.
///
/// # Errors
///
/// `ReadFailed` when a file cannot be read.
pub(crate) fn draw(
    repo: &[String],
    app: &App,
    mine: &[&str],
    files: &mut PhpFiles,
) -> Result<Drawn, ReaderError> {
    let mut work = Symfony {
        repo,
        app,
        files,
        resources: Vec::new(),
        read: BTreeSet::new(),
        open: Vec::new(),
        dynamic: false,
        out: Drawn::default(),
    };
    if app.source == Source::Symfony {
        work.configuration()?;
    }
    work.attributes(mine);
    Ok(work.out)
}

impl Symfony<'_> {
    fn configuration(&mut self) -> Result<(), ReaderError> {
        let folder = in_folder(&self.app.folder, "config/routes");
        let mut start: Vec<String> = ["yaml", "yml", "php"]
            .iter()
            .map(|end| format!("{folder}.{end}"))
            .collect();
        start.push(in_folder(&self.app.folder, "app/config/routing.yml"));
        start.extend(
            self.repo
                .iter()
                .filter(|path| at_or_below(&folder, path) && is_config(path))
                .cloned(),
        );
        let kernel = in_folder(&self.app.folder, "src/Kernel.php");
        start.push(kernel);
        for path in start {
            if !self.read.contains(&path) {
                self.file(&path, &[String::new()])?;
            }
        }
        Ok(())
    }

    fn entry(&mut self, text: &str, place: Place) {
        self.out.entries.push(entry(text, Some(place)));
    }

    /// The routes of one route file, below each of the prefixes.
    fn file(&mut self, path: &str, prefixes: &[String]) -> Result<(), ReaderError> {
        let path = path.to_owned();
        let is_new = !self.open.contains(&path) && self.read.len() < 1_000;
        if !is_new || self.repo.binary_search(&path).is_err() || !self.out.budget.steps(1) {
            return Ok(());
        }
        if !self.read.insert(path.clone()) && prefixes == [String::new()] {
            return Ok(());
        }
        self.open.push(path.clone());
        let read = self.routes_of(path, prefixes);
        self.open.pop();
        read
    }

    fn routes_of(&mut self, path: String, prefixes: &[String]) -> Result<(), ReaderError> {
        if path.ends_with(".php") {
            let Some(script) = self.files.script(&path)?.cloned() else {
                self.dynamic = true;
                self.entry(REFUSED, Place::file(&path));
                return Ok(());
            };
            if script.partial {
                self.entry(PARTIAL, Place::file(&path));
            }
            return self.script(&path, &script, prefixes);
        }
        let bytes = self.files.bytes(&path, LIMIT)?;
        // Each load of a file reads its text again.
        if !self.out.budget.steps(bytes.len() / STEP) {
            return Ok(());
        }
        let top = std::str::from_utf8(&bytes)
            .ok()
            .filter(|_| bytes.len() <= LIMIT)
            .and_then(yaml::read);
        let Some(top) = top else {
            self.dynamic = true;
            self.entry(UNREADABLE_ROUTES, Place::file(&path));
            return Ok(());
        };
        self.items(&path, &top, prefixes)
    }

    /// What a `resource` loads: another route file, or the controllers of a
    /// folder with their attributes.
    fn load(
        &mut self,
        from: &str,
        resource: &Value,
        prefixes: Vec<String>,
        place: Place,
    ) -> Result<(), ReaderError> {
        let path = match resource {
            Value::Path(Root::Dir(up), rest) => {
                let mut folder = folder_of(from);
                for _ in 0..*up {
                    folder = folder_of(folder);
                }
                join(folder, rest)
            }
            Value::Text(text) if text == "routing.controllers" => {
                self.resources.push(Resource {
                    path: None,
                    prefixes,
                });
                return Ok(());
            }
            // `@AcmeBundle/config/routes.php` and the name of a service.
            Value::Text(text)
                if text.starts_with('@')
                    || !text.contains(['/', '*', '\\']) && !is_config(text) =>
            {
                self.entry(PACKAGE_ROUTES, place);
                return Ok(());
            }
            Value::Text(text) => text.strip_prefix("%kernel.project_dir%/").map_or_else(
                || join(folder_of(from), text),
                |rest| join(&self.app.folder, rest),
            ),
            _ => None,
        };
        let Some(path) = path.filter(|path| !path.contains(HOLE)) else {
            self.dynamic = true;
            return Ok(());
        };
        if is_config(&path) && self.repo.binary_search(&path).is_ok() && !is_class(self, &path) {
            return self.file(&path, &prefixes);
        }
        // The folder before the first sign of a pattern.
        let fixed = match path.find(['*', '{', '?']) {
            Some(at) => folder_of(&path[..at]).to_owned(),
            None => path,
        };
        self.resources.push(Resource {
            path: Some(fixed),
            prefixes,
        });
        Ok(())
    }

    /// One route of a route file.
    fn one(&mut self, route: &One<'_>, prefixes: &[String]) {
        let list = methods(route.methods);
        let target = match route.controller {
            _ if route.template.is_some() => Target::App,
            Some(name) if name.starts_with(FRAMEWORK) => return,
            Some(name) => controller(name),
            None => return,
        };
        self.out.views.extend(
            route
                .template
                .map(|name| (ViewName::Twig(name.to_owned()), route.place.clone())),
        );
        for prefix in prefixes {
            let path = below(prefix, &route.path);
            self.out.route(&list, &path, &target, &route.place);
        }
    }
}

/// One route as a route file writes it.
struct One<'a> {
    path: String,
    methods: Option<&'a Value>,
    controller: Option<&'a str>,
    template: Option<&'a str>,
    place: Place,
}

/// `App\C::show`, or `App\C` for a class with one action.
fn controller(name: &str) -> Target {
    if name.contains(HOLE) {
        return Target::Unknown;
    }
    let name = name.trim_start_matches('\\');
    match name.split_once("::") {
        Some((class, method)) => Target::Class(class.to_owned(), Some(method.to_owned())),
        None => Target::Class(name.to_owned(), None),
    }
}

/// A path below a prefix, as Symfony joins them.
fn below(prefix: &str, path: &str) -> String {
    let path = slashed(path);
    let prefix = prefix.trim().trim_matches('/');
    let path = if prefix.is_empty() {
        path
    } else {
        format!("/{prefix}{path}")
    };
    plain_parameters(&path)
}

fn is_config(path: &str) -> bool {
    [".yaml", ".yml", ".php"]
        .iter()
        .any(|end| path.ends_with(end))
}

/// True for the file of one controller: its routes are attributes.
fn is_class(work: &Symfony<'_>, path: &str) -> bool {
    work.files
        .code(path)
        .is_some_and(|file| !file.decls.is_empty())
}

#[cfg(test)]
mod tests;
