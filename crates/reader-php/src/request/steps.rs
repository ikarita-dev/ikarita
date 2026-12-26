//! The steps of each request of a CakePHP app and of a Laravel app, from its route to the methods, the data, the settings and the pages that it uses (33b, "Release C").

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    FunctionLines, ModelTable, OpenQuery, ReaderError, RouteStart, StepFact, Stop, TableFact,
};

use super::data::{Found, Tables};
use super::functions::lines;
use super::layouts::{Around, HOOKS, bases};
use super::settings::Settings;
use super::shown::{of_pages, of_templates};
use super::stations::is_model;
use super::{Folders, Livewire, Passes};
use crate::apps::Source;
use crate::child::PhpFiles;
use crate::classes::Classes;
use crate::parse::{Member, Named as Word, PhpFile, SiteKind};
use crate::paths::at_or_below;
use crate::run::Run;

/// What the steps need of a run.
pub(crate) struct Context<'r> {
    pub repo: &'r [String],
    pub run: &'r Run,
    pub kept: &'r [Vec<&'r str>],
    pub files: &'r PhpFiles,
    pub classes: &'r Classes<'r>,
    pub folders: &'r [Folders],
    pub livewire: &'r Livewire<'r>,
}

impl Context<'_> {
    pub(super) fn holds(&self, path: &str) -> bool {
        let find = |file: &String| file.as_str().cmp(path);
        self.repo.binary_search_by(find).is_ok()
    }
}

/// The file of one App whose methods are followed.
pub(super) struct Code<'c> {
    pub context: &'c Context<'c>,
    pub at: usize,
    pub path: &'c str,
    pub file: &'c PhpFile,
    /// The files with the other methods of the class.
    pub bases: Vec<String>,
    /// True for a class of the data, and for a trait or a scope beside one.
    pub model: bool,
    pub settings: &'c Settings,
    /// The class of each object of the class: `$name` of a property, and
    /// `()name` of the result of a method; of the base classes too.
    pub objects: BTreeMap<String, String>,
}

/// What the reader says about the requests.
pub(crate) struct Request {
    pub steps: Vec<StepFact>,
    pub starts: Vec<RouteStart>,
    pub tables: Vec<TableFact>,
    /// The queries whose table the code does not name.
    pub open: Vec<OpenQuery>,
    /// The tables of the models (33f).
    pub models: Vec<ModelTable>,
    pub functions: Vec<FunctionLines>,
}

#[derive(Default)]
pub(super) struct Steps(pub(super) BTreeSet<StepFact>);

impl Steps {
    pub(super) fn add(&mut self, from: Stop, to: Stop, sure: bool) {
        if from != to {
            self.0.insert(StepFact { from, to, sure });
        }
    }
}

/// The steps and the starts of the routes of each App of the two
/// frameworks; an App of another framework gives none.
///
/// # Errors
///
/// `ReadFailed` when a template cannot be read.
pub(crate) fn steps(
    context: &Context<'_>,
    passes: &Passes,
    around: &[Around],
) -> Result<Request, ReaderError> {
    let mut steps = Steps(BTreeSet::new());
    let mut found = Found::default();
    let mut functions = Vec::new();
    let run = context.run;
    let followed = |at: usize| matches!(run.apps.list[at].source, Source::Laravel | Source::Cake);
    for at in (0..run.apps.list.len()).filter(|at| followed(*at)) {
        let app = &run.apps.list[at];
        let config = context.folders[at].config.as_ref();
        let own: Vec<String> = config.map_or_else(Vec::new, |(folder, _)| {
            let inside = context.repo.iter().filter(|path| at_or_below(folder, path));
            inside.cloned().collect()
        });
        let settings = Settings::of(app, &own, context.files);
        for path in &context.kept[at] {
            let Some(file) = context.files.code(path) else {
                continue;
            };
            functions.extend(lines(path, file));
            // The functions of a file do not say which one runs.
            if !file.decls.is_empty() {
                let mut code = Code {
                    context,
                    at,
                    path,
                    file,
                    bases: bases(context.files, context.classes, at, path),
                    model: is_model(context.files, context.classes, at, path)
                        || path.contains("/Models/"),
                    settings: &settings,
                    objects: BTreeMap::new(),
                };
                code.objects = code.objects();
                code.steps(&mut steps);
            }
        }
        of_interfaces(context, at, &mut steps);
        let tables = Tables::new(context, at);
        let own;
        (own, steps) = tables.all(steps);
        found.uses.extend(own.uses);
        found.open.extend(own.open);
        found.models.extend(own.models);
        let routes = passes.routes.iter().filter(|route| route.app == at);
        found.uses.extend(tables.bound(routes));
        of_templates(context, at, &mut steps)?;
    }
    of_pages(context, passes, &mut steps);
    for item in around {
        steps.add(item.from.clone(), Stop::file(&item.layout), item.sure);
    }
    let routes = passes.routes.iter().filter(|route| followed(route.app));
    let routes = routes
        .map(|route| RouteStart {
            to: route.to.as_ref().map(|to| start(context, route.app, to)),
            ..route.start.clone()
        })
        .collect();
    Ok(Request {
        steps: steps.0.into_iter().collect(),
        starts: routes,
        tables: found.uses.into_iter().collect(),
        open: found.open.into_iter().collect(),
        models: found.models,
        functions,
    })
}

/// A call of an interface runs the class that has it; with more than one
/// class the code does not say which.
fn of_interfaces(context: &Context<'_>, at: usize, steps: &mut Steps) {
    let mut classes: BTreeMap<String, Vec<&str>> = BTreeMap::new();
    for path in &context.kept[at] {
        let own = context.files.code(path).into_iter();
        for name in own.flat_map(|file| &file.inside.implements) {
            if let Some(to) = context.classes.file(at, name) {
                classes.entry(to).or_default().push(path);
            }
        }
    }
    let members = |path: &str| {
        let file = context.files.code(path).into_iter();
        file.flat_map(|file| file.inside.members.iter().skip(1))
    };
    for (interface, paths) in classes {
        for method in members(&interface) {
            for path in &paths {
                if members(path).any(|own| own.name == method.name) {
                    let from = Stop::member(&interface, &method.name);
                    let to = Stop::member(path, &method.name);
                    steps.add(from, to, paths.len() == 1);
                }
            }
        }
    }
}

/// The class that has the method of a route: a base class can have it.
fn start(context: &Context<'_>, at: usize, to: &Stop) -> Stop {
    let Some(member) = &to.member else {
        return to.clone();
    };
    let member = member.to_ascii_lowercase();
    let has = |path: &str| {
        let file = context.files.code(path);
        file.is_some_and(|file| file.inside.members.iter().any(|own| own.name == member))
    };
    if !has(&to.path) {
        let bases = bases(context.files, context.classes, at, &to.path);
        if bases.iter().any(|path| has(path)) {
            // The step of the class to this method of its base class.
            return Stop::member(&to.path, &member);
        }
        return Stop::member(&to.path, "");
    }
    Stop::member(&to.path, &member)
}

impl Code<'_> {
    fn steps(&self, steps: &mut Steps) {
        let here = |member: &str| Stop::member(self.path, member);
        // Each method has the code of its class around it.
        for member in &self.file.inside.members {
            steps.add(Stop::file(self.path), here(&member.name), false);
            if !member.name.is_empty() {
                steps.add(here(&member.name), here(""), true);
            }
            if HOOKS.contains(&member.name.as_str()) {
                steps.add(here(""), here(&member.name), true);
            }
            self.named(member, steps);
        }
        for base in &self.bases {
            steps.add(here(""), Stop::member(base, ""), true);
        }
        // A route can name a method that only a base class has.
        for base in &self.bases {
            let Some(file) = self.context.files.code(base) else {
                continue;
            };
            for member in file.inside.members.iter().skip(1) {
                if !self.has(&member.name) {
                    steps.add(here(&member.name), Stop::member(base, &member.name), true);
                    steps.add(here(&member.name), here(""), true);
                }
            }
        }
    }

    fn has(&self, member: &str) -> bool {
        let mut own = self.file.inside.members.iter();
        own.any(|known| known.name == member)
    }

    /// The methods that use a property, with the ones of this class only.
    pub(super) fn users(&self, property: &str) -> Vec<&str> {
        let name = property.to_ascii_lowercase();
        let uses = |member: &&Member| {
            let hook = HOOKS.contains(&member.name.as_str());
            !hook && member.names.contains(&(SiteKind::Member, name.clone()))
        };
        let own = self.file.inside.members.iter().filter(uses);
        own.map(|member| member.name.as_str()).collect()
    }

    /// The steps of what one method names.
    fn named(&self, member: &Member, steps: &mut Steps) {
        let from = Stop::member(self.path, &member.name);
        let hook = HOOKS.contains(&member.name.as_str());
        for (kind, name) in &member.names {
            match kind {
                SiteKind::Class | SiteKind::Type => {
                    let whole = *kind == SiteKind::Class;
                    let hook = hook || member.name.is_empty();
                    let objects = self.objects.iter().filter(|(_, class)| *class == name);
                    let of = objects.filter_map(|(object, _)| object.strip_prefix('$'));
                    self.held((&from, hook), &of.collect(), (name, whole), steps);
                }
                SiteKind::Call => {
                    if let Some((class, method)) = self.call(name)
                        && let Some(to) = self.file_of(class)
                    {
                        steps.add(from.clone(), Stop::member(&to, method), true);
                        steps.add(from.clone(), Stop::member(&to, ""), true);
                    }
                }
                SiteKind::Member => {
                    // A property of a base class: its object is of its class.
                    let object = self.objects.get(&format!("${name}"));
                    if let Some(class) = object
                        && !hook
                    {
                        self.to(&from, (class, false), true, steps);
                    }
                    if self.has(name) && *name != member.name {
                        steps.add(from.clone(), Stop::member(self.path, name), true);
                    } else if let Some(base) = self.bases.iter().find(|base| {
                        let file = self.context.files.code(base);
                        file.is_some_and(|file| {
                            file.inside.members.iter().any(|own| own.name == *name)
                        })
                    }) {
                        steps.add(from.clone(), Stop::member(base, name), true);
                    }
                }
                SiteKind::Function => {
                    let word = name.rsplit('\\').next().unwrap_or(name);
                    let names = [name.clone(), word.to_owned()];
                    if let Some(to) = self.context.classes.function(self.at, &names) {
                        let file = self.context.files.code(&to).into_iter();
                        let mut members = file.flat_map(|file| &file.inside.members);
                        let own = members.find(|member| {
                            let own = member.name.strip_suffix("()");
                            own.is_some_and(|own| names.iter().any(|name| name == own))
                        });
                        let to = match own {
                            Some(own) => Stop::member(&to, &own.name),
                            None => Stop::file(&to),
                        };
                        steps.add(from.clone(), to, true);
                    }
                }
                SiteKind::Layout | SiteKind::MaybeLayout => {}
            }
        }
        let inside = |line: &u32| {
            let at = self.file.inside.at(*line);
            at.is_some_and(|at| at.name == member.name)
        };
        let words = self.conventions().filter(|(word, _)| inside(&word.line));
        for (word, class) in words {
            // `loadModel('Orders')` gives `$this->Orders`; a component runs
            // for each action.
            let last = word.word.rsplit('.').next().unwrap_or_default();
            let last = last.to_ascii_lowercase();
            let (of, whole) = match word.named {
                // `fetchTable` gives the table to the line that asks for it.
                Word::Table
                    if !word.written.starts_with("loadModel") && self.users(&last).is_empty() =>
                {
                    (BTreeSet::new(), true)
                }
                Word::Table => (BTreeSet::from([last.as_str()]), true),
                _ => (BTreeSet::new(), false),
            };
            self.held((&from, hook), &of, (&class, whole), steps);
        }
        let settings: Vec<(String, u32)> = self.of_lines(&self.file.uses_settings, inside);
        let constants: Vec<(String, u32)> = self.of_lines(&self.file.constants, inside);
        for path in self.settings.used(&settings, &constants).into_keys() {
            steps.add(from.clone(), Stop::file(path), true);
        }
    }

    fn of_lines(&self, all: &[(String, u32)], inside: impl Fn(&u32) -> bool) -> Vec<(String, u32)> {
        all.iter()
            .filter(|(_, line)| inside(line))
            .cloned()
            .collect()
    }
}
