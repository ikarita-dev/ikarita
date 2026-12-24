//! The steps of each request of a CakePHP app and of a Laravel app, from its route to the methods, the data, the settings and the pages that it uses (33b, "The pages to check").

use std::collections::BTreeSet;

use ikarita_model::{ReaderError, RouteStart, StepFact, Stop};

use super::layouts::{Around, HOOKS, bases};
use super::settings::Settings;
use super::shown::{of_pages, of_templates};
use super::stations::is_model;
use super::{Folders, Passes};
use crate::apps::Source;
use crate::cake;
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
}

impl Context<'_> {
    pub(super) fn holds(&self, path: &str) -> bool {
        let find = |file: &String| file.as_str().cmp(path);
        self.repo.binary_search_by(find).is_ok()
    }
}

/// The file of one App whose methods are followed.
struct Code<'c> {
    context: &'c Context<'c>,
    at: usize,
    path: &'c str,
    file: &'c PhpFile,
    /// The base classes, the nearest first.
    bases: Vec<String>,
    /// True for a class of the data.
    model: bool,
    settings: &'c Settings,
}

pub(super) struct Steps(BTreeSet<StepFact>);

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
) -> Result<(Vec<StepFact>, Vec<RouteStart>), ReaderError> {
    let mut steps = Steps(BTreeSet::new());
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
            // The functions of a file do not say which one runs.
            if !file.decls.is_empty() {
                let code = Code {
                    context,
                    at,
                    path,
                    file,
                    bases: bases(context.files, context.classes, at, path),
                    model: is_model(context.files, context.classes, at, path),
                    settings: &settings,
                };
                code.steps(&mut steps);
            }
        }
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
    Ok((steps.0.into_iter().collect(), routes))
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
        if let Some(base) = self.bases.first() {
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
    fn users(&self, property: &str) -> Vec<&str> {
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
                SiteKind::Class => {
                    let holds = self.file.inside.holds.iter();
                    let of: BTreeSet<&str> = holds
                        .filter(|(_, class)| class == name)
                        .map(|(property, _)| property.as_str())
                        .collect();
                    self.held(&from, hook || member.name.is_empty(), &of, name, steps);
                }
                SiteKind::Member => {
                    // A property of a base class: its object is of its class.
                    for base in &self.bases {
                        let Some(file) = self.context.files.code(base) else {
                            continue;
                        };
                        for (_, class) in file.inside.holds.iter().filter(|(own, _)| own == name) {
                            self.class(&from, class, steps);
                        }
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
                        steps.add(from.clone(), Stop::file(&to), true);
                    }
                }
                SiteKind::Layout | SiteKind::MaybeLayout => {}
            }
        }
        let inside = |line: &u32| {
            let at = self.file.inside.at(*line);
            at.is_some_and(|at| at.name == member.name)
        };
        let words = self.file.conventions.iter();
        for word in words.filter(|word| inside(&word.line)) {
            let apps = &self.context.run.apps;
            let Some(class) = cake::class_of(apps, self.at, self.file, word) else {
                continue;
            };
            // `loadModel('Orders')` gives `$this->Orders`; a component runs
            // for each action.
            let last = word.word.rsplit('.').next().unwrap_or_default();
            let last = last.to_ascii_lowercase();
            let of = match word.named {
                Word::Table => BTreeSet::from([last.as_str()]),
                _ => BTreeSet::new(),
            };
            self.held(&from, hook, &of, &class, steps);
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

    /// A class whose object a property holds: the methods that use the
    /// property reach it, and with none each method does.
    fn held(
        &self,
        from: &Stop,
        for_all: bool,
        properties: &BTreeSet<&str>,
        class: &str,
        steps: &mut Steps,
    ) {
        let users: BTreeSet<&str> = properties
            .iter()
            .filter(|_| for_all)
            .flat_map(|property| self.users(property))
            .collect();
        if users.is_empty() {
            // A method of a class below can use the property.
            let sure = properties.is_empty() || !for_all;
            self.to(from, class, sure, steps);
        }
        for member in users {
            self.class(&Stop::member(self.path, member), class, steps);
        }
    }

    fn class(&self, from: &Stop, class: &str, steps: &mut Steps) {
        self.to(from, class, true, steps);
    }

    fn to(&self, from: &Stop, class: &str, sure: bool, steps: &mut Steps) {
        let context = self.context;
        let Some(to) = context.classes.file(self.at, class) else {
            return;
        };
        // The relations between the tables would join each page with each
        // table (D788); only the row of a table goes with it.
        let model = self.model && is_model(context.files, context.classes, self.at, &to);
        if model && !to.contains("/Entity/") {
            return;
        }
        steps.add(from.clone(), Stop::file(&to), sure);
    }
}
