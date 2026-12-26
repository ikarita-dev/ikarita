//! The classes of a Rails app by their files (33h): the class above, the
//! modules in it, and the file that has a method.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use super::Context;
use crate::index::Index;
use crate::parse::{Macro, Member, RbFile};
use crate::paths::{at_or_below, in_folder};

mod opens;
mod said;

use said::Names;

/// What a class is for Rails.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Role {
    Controller,
    Model,
    Mailer,
    Job,
    /// `Current` of Rails: the class answers for its one object.
    Current,
    Other,
}

pub(super) struct Class<'f> {
    pub file: &'f RbFile,
    pub role: Role,
    /// The files of the modules, then the one of the class above.
    pub bases: Vec<&'f str>,
    /// The files of the classes above, without the modules.
    pub above: Vec<&'f str>,
    /// True when the class above is of a gem and not of Rails itself.
    pub of_gem: bool,
    /// True for `class Engine < Rails::Engine`: its body runs one time, when
    /// the app starts, and not for a request.
    pub starts_app: bool,
    pub names: Names<'f>,
}

/// True for the class of Rails that starts an app, an engine or a gem.
fn starts_app(above: &str) -> bool {
    let above = above.trim_start_matches("::");
    matches!(
        above,
        "Rails::Engine" | "Rails::Railtie" | "Rails::Application"
    )
}

pub(super) struct Classes<'f> {
    own: Vec<&'f str>,
    all: BTreeMap<&'f str, Class<'f>>,
    index: Index,
    /// The classes that have a module.
    users: HashMap<&'f str, Vec<&'f str>>,
    lines: RefCell<HashMap<&'f str, std::rc::Rc<Vec<&'f str>>>>,
}

impl<'f> Classes<'f> {
    pub(super) fn new(context: &Context<'f>, at: usize) -> Self {
        let mut index = context.indexes[at].clone();
        let mut apps = vec![at];
        for dep in &context.run.deps[at] {
            index.extend(&context.indexes[dep.to]);
            apps.push(dep.to);
        }
        // The files that a class can name, by the text that lives long.
        let paths: BTreeMap<&str, &'f str> = context
            .kept
            .iter()
            .flatten()
            .map(|path| (*path, *path))
            .collect();
        let mut all = BTreeMap::new();
        for at in apps {
            let folder = &context.run.apps.list[at].folder;
            for path in &context.kept[at] {
                let Some(file) = context.files.code(path) else {
                    continue;
                };
                let mut above = file.decls.iter().filter_map(|own| own.superclass.as_ref());
                let starts_app = above.any(|above| starts_app(above));
                // Ruby looks in the module of the last `include` first.
                let mut modules = Vec::new();
                for own in &file.inside.macros {
                    // The blocks of an engine change the classes of a gem.
                    if starts_app {
                        break;
                    }
                    if matches!(
                        own.name.as_str(),
                        "include" | "prepend" | "extend" | "helper"
                    ) {
                        let nesting = &file.inside.nestings[own.nesting as usize];
                        let found = own
                            .args
                            .iter()
                            .filter_map(|name| index.resolve(name, nesting));
                        modules.push(found.filter_map(|path| paths.get(path).copied()).collect());
                    }
                }
                let modules = modules.into_iter().rev();
                let mut bases: Vec<&str> = modules.flat_map(|own: Vec<&str>| own).collect();
                let main = file.main(path);
                let mut of_gem = false;
                let mut classes = Vec::new();
                for decl in &file.decls {
                    let above = decl.superclass.as_ref();
                    let found = index.above(file, decl);
                    let is_rails = |name: &String| name.contains("ActionController::");
                    // `class LoginError < StandardError` beside the controller.
                    let is_main = main.is_some_and(|main| std::ptr::eq(main, decl));
                    of_gem |= is_main && found.is_none() && above.is_some_and(|own| !is_rails(own));
                    classes.extend(found.and_then(|path| paths.get(path)));
                }
                bases.extend(&classes);
                bases.retain(|base| base != path);
                let inside = |name: &str| at_or_below(&in_folder(folder, name), path);
                let mut above = file.decls.iter().filter_map(|own| own.superclass.as_ref());
                let role = if above.any(|above| above.ends_with("CurrentAttributes")) {
                    Role::Current
                } else if inside("app/controllers") {
                    Role::Controller
                } else if inside("app/models") {
                    Role::Model
                } else if inside("app/mailers") {
                    Role::Mailer
                } else if ["app/jobs", "app/workers", "app/sidekiq"]
                    .iter()
                    .any(|f| inside(f))
                {
                    Role::Job
                } else {
                    Role::Other
                };
                all.insert(
                    *path,
                    Class {
                        file,
                        role,
                        bases,
                        above: classes,
                        of_gem,
                        starts_app,
                        names: Names::of(file, role),
                    },
                );
            }
        }
        let mut users: HashMap<&str, Vec<&str>> = HashMap::new();
        for (path, class) in &all {
            for base in &class.bases {
                users.entry(base).or_default().push(path);
            }
        }
        Classes {
            own: context.kept[at].clone(),
            all,
            index,
            users,
            lines: RefCell::default(),
        }
    }

    pub(super) fn own(&self) -> &[&'f str] {
        &self.own
    }

    /// Each file with its class.
    pub(super) fn files(&self) -> impl Iterator<Item = (&'f str, &Class<'f>)> {
        self.all.iter().map(|(path, class)| (*path, class))
    }

    pub(super) fn get(&self, path: &str) -> Option<&Class<'f>> {
        self.all.get(path)
    }

    /// The file of a constant.
    pub(super) fn of(&self, name: &str, nesting: &[String]) -> Option<&'f str> {
        let path = self.index.resolve(name, nesting)?;
        let (path, class) = self.all.get_key_value(path)?;
        (!opens::only_opens(class.file, path, name)).then_some(*path)
    }

    /// The file of a class with exactly this name.
    pub(super) fn exact(&self, name: &str) -> Option<&'f str> {
        let path = self.index.exact(name, &[])?;
        self.all.get_key_value(path).map(|(path, _)| *path)
    }

    /// False for an action that no class has: `resources :repairs` makes the
    /// route, and Rails answers that there is no such page. A class of a gem
    /// can have it.
    pub(super) fn has_action(&self, path: &str, action: &str) -> bool {
        self.method(path, action).is_some()
            || self.line(path).iter().any(|path| {
                self.all.get(path).is_some_and(|class| {
                    let mut macros = class.file.inside.macros.iter();
                    let named = |own: &Macro| own.args.iter().any(|own| own == action);
                    class.of_gem
                        || macros.any(|own| {
                            own.name == "define_method"
                                || (own.name.starts_with("alias") && named(own))
                        })
                })
            })
    }

    /// The class, its modules and the classes above it, the nearest first.
    pub(super) fn line(&self, path: &str) -> std::rc::Rc<Vec<&'f str>> {
        let Some((path, _)) = self.all.get_key_value(path) else {
            return std::rc::Rc::default();
        };
        if let Some(known) = self.lines.borrow().get(path) {
            return known.clone();
        }
        // Two classes can name each other: then the line ends.
        let mut found = vec![*path];
        self.lines.borrow_mut().insert(path, found.clone().into());
        let Some(class) = self.all.get(path) else {
            return found.into();
        };
        // A class above has its modules already: they do not run again.
        let mut above = Vec::new();
        for base in &class.above {
            above.extend(self.line(base).iter().copied());
        }
        let mut seen: HashSet<&str> = above.iter().copied().chain([*path]).collect();
        for base in class.bases.iter().filter(|own| !class.above.contains(own)) {
            let own = self.line(base);
            found.extend(own.iter().filter(|path| seen.insert(path)).copied());
        }
        let mut seen: HashSet<&str> = found.iter().copied().collect();
        found.extend(above.into_iter().filter(|path| seen.insert(path)));
        let found = std::rc::Rc::new(found);
        self.lines.borrow_mut().insert(path, found.clone());
        found
    }

    /// The method of a class, with the file that has it.
    pub(super) fn method(&self, path: &str, name: &str) -> Option<(&'f str, &'f Member)> {
        self.line(path).iter().find_map(|path| {
            let member = self.all.get(path)?.names.members.get(name)?;
            Some((*path, *member))
        })
    }

    /// The method that is after a file in the line of a class.
    pub(super) fn after(
        &self,
        class: &str,
        path: &str,
        name: &str,
    ) -> Option<(&'f str, &'f Member)> {
        let line = self.line(class);
        let mut after = line.iter().skip_while(|own| **own != path).skip(1);
        after.find_map(|path| {
            let member = self.all.get(path)?.names.members.get(name)?;
            Some((*path, *member))
        })
    }

    /// The classes with a module; none for a class.
    pub(super) fn users(&self, path: &str) -> &[&'f str] {
        match self.users.get(path) {
            Some(users) if !self.is_class(path) => users,
            _ => &[],
        }
    }

    /// True for a file with a class below another one.
    pub(super) fn is_class(&self, path: &str) -> bool {
        self.all.get(path).is_some_and(|class| {
            let mut own = class.file.decls.iter();
            own.any(|own| own.superclass.is_some())
        })
    }

    /// The method that the classes with this module, or below this class,
    /// have; true when only one class with the module can have it.
    pub(super) fn method_of_users(
        &self,
        path: &str,
        name: &str,
    ) -> (Vec<(&'f str, &'f Member)>, bool) {
        let users = self.users.get(path).map_or(&[][..], Vec::as_slice);
        let mut is_below = false;
        let mut found = Vec::new();
        for user in users {
            if let Some(own) = self.method(user, name) {
                let class = self.all.get(user);
                is_below |= class.is_some_and(|class| class.above.contains(&path));
                found.push(own);
            }
        }
        let sure = found.len() == 1 && !is_below;
        (found, sure)
    }

    /// The macros of a class with the ones of the classes above, the
    /// farthest first.
    pub(super) fn macros(&self, path: &str) -> Vec<(&'f str, &'f Macro)> {
        let line = self.line(path);
        let files = line.iter().rev();
        files
            .filter_map(|path| Some((*path, self.all.get(path)?.file)))
            .flat_map(|(path, file)| file.inside.macros.iter().map(move |own| (path, own)))
            .collect()
    }
}
