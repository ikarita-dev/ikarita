//! Follows each chain of calls (33h): from a constant, a name or `self` to
//! the file of the class, and from there through the methods and the
//! associations. A class that only a name suggests is approximate.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use ikarita_model::Stop;

use super::classes::{Classes, Role};
use super::names;
use super::{Context, Steps, named};
use crate::parse::{Chain, Macro, Member, Root};
use crate::paths::{at_or_below, in_folder};
use crate::request::Pages;

mod by_rule;
mod calls;
mod held;

/// The most calls inside a call that the reader follows.
const DEPTH: usize = 40;

/// What a value is.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Form {
    Class,
    One,
    Many,
}

/// A value of a class of the repository.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Value<'f> {
    pub path: &'f str,
    pub form: Form,
    pub sure: bool,
    /// False for `Repair.find(id)`, true for `Repair.new`.
    pub is_new: Option<bool>,
}

/// The method that a chain is in.
#[derive(Clone, Copy)]
pub(super) struct Here<'h> {
    pub path: &'h str,
    pub member: &'h Member,
    pub nestings: &'h [Vec<String>],
    pub view: bool,
}

impl<'h> Here<'h> {
    pub(super) fn view(path: &'h str, member: &'h Member, nestings: &'h [Vec<String>]) -> Self {
        Here {
            path,
            member,
            nestings,
            view: true,
        }
    }
}

/// What takes each stop that a chain reaches.
type Out<'o> = &'o mut dyn FnMut(Stop, bool);

pub(super) struct Follow<'f> {
    pub classes: &'f Classes<'f>,
    pub pages: &'f Pages<'f>,
    pub context: &'f Context<'f>,
    at: usize,
    /// The methods of the helpers, and the ones that a controller shares
    /// with its views.
    helpers: HashMap<&'f str, Vec<&'f str>>,
    /// The values of the methods that are known, and the ones that are open.
    known: RefCell<HashMap<(&'f str, &'f str), Option<Value<'f>>>>,
    held: RefCell<HashMap<(String, String), Option<Value<'f>>>>,
    open: RefCell<HashSet<(usize, String)>>,
    depth: Cell<usize>,
    /// The controllers that can show each view.
    shown_by: HashMap<&'f str, Vec<&'f str>>,
}

impl<'f> Follow<'f> {
    pub(super) fn new(
        context: &'f Context<'f>,
        at: usize,
        classes: &'f Classes<'f>,
        pages: &'f Pages<'f>,
    ) -> Self {
        let folder = in_folder(&context.run.apps.list[at].folder, "app/helpers");
        let mut helpers: HashMap<&str, Vec<&str>> = HashMap::new();
        for path in classes.own() {
            let Some(class) = classes.get(path) else {
                continue;
            };
            let inside = &class.file.inside;
            if at_or_below(&folder, path) && path.ends_with("_helper.rb") {
                for member in inside.members.iter().filter(|own| !own.name.is_empty()) {
                    helpers.entry(&member.name).or_default().push(path);
                }
            }
            for own in inside
                .macros
                .iter()
                .filter(|own| own.name == "helper_method")
            {
                for name in &own.args {
                    helpers.entry(name).or_default().push(path);
                }
            }
        }
        let mut shown_by: HashMap<&str, Vec<&str>> = HashMap::new();
        for shows in &pages.shows {
            let own = shown_by.entry(&shows.page).or_default();
            own.push(&shows.place.path);
        }
        Follow {
            classes,
            pages,
            context,
            at,
            helpers,
            known: RefCell::default(),
            held: RefCell::default(),
            open: RefCell::default(),
            depth: Cell::new(0),
            shown_by,
        }
    }

    /// The steps of each method of a class.
    pub(super) fn class(&mut self, path: &'f str, steps: &mut Steps) {
        let Some(class) = self.classes.get(path) else {
            return;
        };
        let body = Stop::member(path, "");
        for base in &class.bases {
            steps.add(&body, Stop::member(base, ""), true);
        }
        let inside = &class.file.inside;
        for member in &inside.members {
            let from = Stop::member(path, &member.name);
            steps.add(&from, body.clone(), true);
            // Its body and its blocks run when the app starts.
            let is_method = !member.name.is_empty() && !member.name.contains(' ');
            if class.starts_app && !is_method {
                continue;
            }
            let here = Here {
                path,
                member,
                nestings: &inside.nestings,
                view: false,
            };
            self.member(&here, &from, steps);
        }
        if class.role == Role::Model {
            self.events(path, steps);
        } else if class.role != Role::Controller && self.classes.is_class(path) {
            // A class above calls the methods that this one has too.
            let line = self.classes.line(path);
            for member in inside.members.iter().filter(|own| !own.name.is_empty()) {
                let mut above = line
                    .iter()
                    .skip(1)
                    .filter_map(|path| self.classes.get(path));
                if above.any(|own| named(&own.file.inside.members, &member.name).is_some()) {
                    steps.add(&body, Stop::member(path, &member.name), false);
                }
            }
        }
    }

    /// The steps from each event of a model to its callbacks, and to the
    /// records that go away with it.
    fn events(&self, path: &'f str, steps: &mut Steps) {
        for (event, too) in names::EVENTS {
            let from = Stop::member(path, event);
            steps.add(&from, Stop::member(path, ""), true);
            if let Some(too) = too {
                steps.add(&from, Stop::member(path, too), true);
            }
            // `create!` in a module saves an object of the class with it.
            let users = self.classes.users(path);
            for user in users {
                steps.add(&from, Stop::member(user, event), users.len() == 1);
            }
        }
        let this = Value {
            path,
            form: Form::One,
            sure: true,
            is_new: None,
        };
        for (_, own) in self.classes.macros(path) {
            for event in names::hooked(&own.name, own.option("on").unwrap_or_default()) {
                let from = Stop::member(path, event);
                for name in &own.args {
                    if let Some((owner, _)) = self.classes.method(path, name) {
                        steps.add(&from, Stop::member(owner, name), true);
                    }
                }
            }
            if own.name == "validates" {
                self.validators(path, own, steps);
            }
            let dependent = own.option("dependent").and_then(<[String]>::first);
            if dependent.is_some_and(|own| own == "destroy")
                && let Some(name) = own.args.first()
                && let Some(value) = self.association(this, name, &mut |_, _| {})
            {
                let from = Stop::member(path, names::DESTROY);
                steps.add(&from, Stop::member(value.path, names::DESTROY), true);
            }
        }
    }

    /// `validates :name, username: true` runs `UsernameValidator`.
    fn validators(&self, path: &str, own: &Macro, steps: &mut Steps) {
        for (key, _) in &own.options {
            let name = self.context.rules[self.at].camel(key);
            if let Some(to) = self.classes.exact(&format!("{name}Validator")) {
                for method in ["", "validate_each"] {
                    let from = Stop::member(path, names::VALID);
                    steps.add(&from, Stop::member(to, method), true);
                }
            }
        }
    }

    /// The steps of one method, or of a view.
    pub(super) fn member(&self, here: &Here<'_>, from: &Stop, steps: &mut Steps) {
        for chain in &here.member.chains {
            self.value(here, chain, &mut |to, sure| steps.add(from, to, sure));
        }
    }

    /// Follows a chain, and gives its value.
    fn value(&self, here: &Here<'_>, chain: &Chain, out: Out<'_>) -> Option<Value<'f>> {
        // Two delegations can name each other.
        if self.depth.get() > DEPTH {
            return None;
        }
        self.depth.set(self.depth.get() + 1);
        let value = self.value_of(here, chain, out);
        self.depth.set(self.depth.get() - 1);
        value
    }

    fn value_of(&self, here: &Here<'_>, chain: &Chain, out: Out<'_>) -> Option<Value<'f>> {
        let mut own = match &chain.root {
            Root::Const(name) => {
                let nesting = &here.nestings[here.member.nesting as usize];
                let path = self.classes.of(name, nesting)?;
                out(Stop::member(path, ""), true);
                Some(Value {
                    path,
                    form: Form::Class,
                    sure: true,
                    is_new: None,
                })
            }
            Root::Held(name) => self.held(here, name),
            Root::This => self.this(here),
            Root::Above => {
                let line = self.classes.line(here.path);
                let mut above = line.iter().skip(1);
                let found = above.find_map(|path| {
                    let members = &self.classes.get(path)?.file.inside.members;
                    named(members, &here.member.name).map(|_| *path)
                });
                if let Some(path) = found {
                    out(Stop::member(path, &here.member.name), true);
                }
                None
            }
            Root::Name(link) => self.name(here, link, out),
            Root::Other => None,
        };
        for link in &chain.links {
            own = self.apply(own?, link, out).1;
        }
        own
    }

    /// The object of a method.
    fn this(&self, here: &Here<'_>) -> Option<Value<'f>> {
        let line = self.classes.line(here.path);
        let path = *line.first()?;
        let of_class = here.member.name.is_empty() || here.member.name.starts_with("self.");
        Some(Value {
            path,
            form: if of_class { Form::Class } else { Form::One },
            sure: true,
            is_new: None,
        })
    }
}
