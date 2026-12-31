//! The components of Livewire in a Laravel app (33b): the class or the Blade file of a name in a template or in a route, and what a component runs when its page shows.

use std::collections::BTreeMap;

use ikarita_model::{ReaderError, Stop};

use super::layouts::bases;
use super::steps::Steps;
use crate::apps::{App, Source};
use crate::child::PhpFiles;
use crate::classes::Classes;
use crate::engine::LIMIT;
use crate::parse::PhpFile;
use crate::paths::{below, in_folder};
use crate::routes::{Drawn, Target, ViewName};
use crate::run::Run;

mod names;

pub(crate) use names::registered;
use names::{class_names, kebab};

/// The packages that bring Livewire.
const PACKAGES: [&str; 3] = ["livewire/livewire", "livewire/volt", "livewire/flux"];
/// The folder and the namespace of the classes: Livewire 3 and 4, then 2.
pub(super) const CLASSES: [(&str, &str); 2] = [
    ("app/Livewire", "App\\Livewire"),
    ("app/Http/Livewire", "App\\Http\\Livewire"),
];
/// The folders of the components in a Blade file: Livewire 4, then Volt.
const FOLDERS: [&str; 3] = ["components", "livewire", "pages"];
/// The signs that Livewire 4 puts before the name of a file.
const SIGNS: [&str; 4] = ["", "⚡", "⚡\u{fe0e}", "⚡\u{fe0f}"];
/// What runs each time a page shows the component, the first one that a
/// class has answers for it. Another method runs when a person uses the page.
const SHOWS: [&str; 7] = [
    "render",
    "mount",
    "boot",
    "booted",
    "rendering",
    "rendered",
    "dehydrate",
];

/// The names that the code of each App registers, with the class of each.
pub(crate) type Registered = Vec<BTreeMap<String, String>>;

/// How a template names a component.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Called {
    Name(String),
    Class(String),
}

/// What a name is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Component {
    /// The full name of the class, and its file.
    Class(String, String),
    Template(String),
}

impl Component {
    pub(crate) fn path(&self) -> &str {
        match self {
            Component::Class(_, path) | Component::Template(path) => path,
        }
    }
}

/// True for a Laravel app that names Livewire in its `composer.json`.
pub(super) fn uses(run: &Run, at: usize) -> bool {
    let composer = run.apps.composer(at);
    run.apps.list[at].source == Source::Laravel
        && composer.is_some_and(|own| PACKAGES.iter().any(|package| own.names(package)))
}

/// What finds the components of a run.
pub(crate) struct Livewire<'r> {
    pub repo: &'r [String],
    pub run: &'r Run,
    pub files: &'r PhpFiles,
    pub classes: &'r Classes<'r>,
    pub registered: &'r Registered,
}

impl Livewire<'_> {
    fn app(&self, at: usize) -> &App {
        &self.run.apps.list[at]
    }

    fn holds(&self, path: &str) -> bool {
        let find = |file: &String| file.as_str().cmp(path);
        self.repo.binary_search_by(find).is_ok()
    }

    /// The component of a name: more than one when the code does not say
    /// which, none when the repository does not have it.
    ///
    /// # Errors
    ///
    /// `ReadFailed` when a template cannot be read.
    pub(crate) fn find(&self, at: usize, called: &Called) -> Result<Vec<Component>, ReaderError> {
        if !uses(self.run, at) {
            return Ok(Vec::new());
        }
        let of_class = |class: &str| {
            let path = self.classes.file(at, class)?;
            Some(Component::Class(class.to_owned(), path))
        };
        let name = match called {
            Called::Class(class) => return Ok(of_class(class).into_iter().collect()),
            Called::Name(name) => name,
        };
        if let Some(class) = self.registered[at].get(name) {
            return Ok(of_class(class).into_iter().collect());
        }
        let class = class_names(name)
            .into_iter()
            .find_map(|name| of_class(&name));
        Ok([class, self.template(at, name)?]
            .into_iter()
            .flatten()
            .collect())
    }

    /// The Blade file that has the code of the component too.
    fn template(&self, at: usize, name: &str) -> Result<Option<Component>, ReaderError> {
        let views = in_folder(&self.app(at).folder, "resources/views");
        let (folders, name) = match name.split_once("::") {
            Some((space @ ("pages" | "layouts"), name)) => (vec![space], name),
            Some(_) => return Ok(None),
            None => (FOLDERS.to_vec(), name),
        };
        let path = name.replace('.', "/");
        let (up, last) = path.rsplit_once('/').unwrap_or(("", &path));
        if last.is_empty() {
            return Ok(None);
        }
        for folder in folders {
            let folder = in_folder(&views, folder);
            let folder = if up.is_empty() {
                folder
            } else {
                in_folder(&folder, up)
            };
            for sign in SIGNS {
                let own = in_folder(&folder, &format!("{sign}{last}"));
                // The code is in its own file beside the template.
                let beside = format!("{own}/{last}.blade.php");
                if self.holds(&beside) && self.holds(&format!("{own}/{last}.php")) {
                    return Ok(Some(Component::Template(beside)));
                }
                for path in [
                    format!("{own}.blade.php"),
                    beside,
                    format!("{own}/{sign}index.blade.php"),
                ] {
                    if self.holds(&path) {
                        let text = self.files.bytes(&path, LIMIT)?;
                        if text.trim_ascii_start().starts_with(b"<?php") {
                            return Ok(Some(Component::Template(path)));
                        }
                    }
                }
            }
        }
        Ok(None)
    }

    /// The files with the methods of a class, its own file first.
    fn whole(&self, at: usize, path: &str) -> Vec<(String, &PhpFile)> {
        let above = bases(self.files, self.classes, at, path);
        let paths = std::iter::once(path.to_owned()).chain(above);
        paths
            .filter_map(|path| Some((path.clone(), self.files.code(&path)?)))
            .collect()
    }

    /// True for a class that extends a component of Livewire, or of a
    /// package for it.
    pub(crate) fn is_component(&self, at: usize, path: &str) -> bool {
        uses(self.run, at)
            && self.whole(at, path).iter().any(|(_, file)| {
                let base = file.decls.first().and_then(|decl| decl.extends.first());
                base.is_some_and(|base| base.contains("Livewire") && base.ends_with("Component"))
            })
    }

    /// The method that answers for a component when its page shows.
    fn first(&self, path: &str) -> Option<&'static str> {
        let file = self.files.code(path)?;
        let has = |name: &&&str| file.inside.members.iter().any(|own| own.name == **name);
        SHOWS.iter().find(has).copied()
    }

    /// The place that a step to a component goes to.
    pub(super) fn stop(&self, component: &Component) -> Stop {
        match component {
            Component::Class(_, path) => Stop::member(path, self.first(path).unwrap_or_default()),
            Component::Template(path) => Stop::file(path),
        }
    }

    /// What runs in the component of a class when its page shows.
    pub(super) fn steps(&self, at: usize, path: &str, steps: &mut Steps) {
        if !self.is_component(at, path) {
            return;
        }
        let from = Stop::member(path, self.first(path).unwrap_or_default());
        // The methods that a person runs on the page are not sure.
        steps.add(from.clone(), Stop::file(path), true);
        steps.add(from.clone(), Stop::member(path, ""), true);
        for (own, file) in self.whole(at, path) {
            // `mountSorting` of the trait `Sorting`.
            let of_trait =
                |name: &str| own != path && (name.starts_with("mount") || name.starts_with("boot"));
            for member in &file.inside.members {
                let name = member.name.as_str();
                if SHOWS.contains(&name) || of_trait(name) {
                    steps.add(from.clone(), Stop::member(&own, name), true);
                }
            }
        }
    }

    /// The names that the view of a component can have when no method
    /// `render` names it, with the line of the class.
    pub(crate) fn views(&self, at: usize, path: &str) -> Option<(Vec<ViewName>, u32)> {
        let line = self.files.code(path)?.decls.first()?.line;
        if !self.is_component(at, path) {
            return None;
        }
        let whole = self.whole(at, path);
        let mut members = whole.iter().flat_map(|(_, file)| &file.inside.members);
        if members.any(|member| member.name == "render") {
            return None;
        }
        let inside = below(&self.app(at).folder, path);
        let mut names: Vec<String> = CLASSES
            .iter()
            .filter_map(|(folder, _)| inside.strip_prefix(folder)?.strip_prefix('/'))
            .map(|class| kebab(class.trim_end_matches(".php")))
            .collect();
        let known = self.registered[at].iter();
        let known = known.filter(|(_, class)| {
            let file = self.classes.file(at, class);
            file.as_deref() == Some(path)
        });
        names.extend(known.map(|(name, _)| name.replace('.', "/")));
        let views = names.iter().map(|name| format!("livewire/{name}"));
        Some((views.map(ViewName::Blade).collect(), line))
    }

    /// The code that answers each route of a component.
    ///
    /// # Errors
    ///
    /// `ReadFailed` when a template cannot be read.
    pub(crate) fn routes(&self, at: usize, drawn: &mut Drawn) -> Result<(), ReaderError> {
        for route in &mut drawn.routes {
            let class = match &route.target {
                Target::Component(name) => {
                    let found = self.find(at, &Called::Name(name.clone()))?;
                    route.target = Target::App;
                    match found.as_slice() {
                        [Component::Class(class, _)] => class.clone(),
                        [Component::Template(path)] => {
                            let view = ViewName::File(path.clone());
                            drawn.views.push((view, route.place.clone()));
                            continue;
                        }
                        _ => continue,
                    }
                }
                Target::Class(class, None) => class.clone(),
                _ => continue,
            };
            let path = self.classes.file(at, &class);
            let path = path.filter(|path| self.is_component(at, path));
            if let Some(path) = path {
                let method = self.first(&path).map(str::to_owned);
                route.target = Target::Class(class, method);
            }
        }
        Ok(())
    }
}
