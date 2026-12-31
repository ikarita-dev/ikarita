//! Follows each chain of calls (33h): from a constant, a name or `self` to
//! the file of the class, and from there through the methods and the
//! associations. A class that only a name suggests is approximate.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ikarita_model::{Once, Stop};

use super::classes::{Classes, Role};
use super::overridden::Overridden;
use super::{Context, Steps, named};
use crate::parse::{Chain, Member, Root};
use crate::paths::{at_or_below, in_folder};
use crate::request::Pages;

mod above;
mod by_rule;
mod calls;
mod events;
mod held;
mod shared;

/// The most calls inside a call that the reader follows: it keeps the stack
/// of the thread small. A circle ends at `Once`.
const DEPTH: usize = 1000;

/// What a value is.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Form {
    Class,
    One,
    Many,
}

/// A value of a class of the repository.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

/// What the reader looks for one time.
#[derive(Clone, PartialEq, Eq, Hash)]
enum Key<'f> {
    /// A name in a method, by the place of the method.
    Held(usize, String),
    /// The same, only from what this method sets.
    Set(usize, String),
    /// `@name` in the methods of a class, or before an action of it.
    Class(String, String),
    /// What a method of a file gives.
    Method(&'f str, &'f str),
    /// What `delegate :name` gives for a value.
    Delegated(Value<'f>, String),
}

/// What a search gives, and the stops on its way.
#[derive(Clone)]
struct Given<'f> {
    value: Option<Value<'f>>,
    stops: Rc<Vec<(Stop, bool)>>,
}

impl<'f> Given<'f> {
    fn of(value: Value<'f>) -> Self {
        Given {
            value: Some(value),
            stops: Rc::default(),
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
    once: Once<Key<'f>, Given<'f>>,
    /// The model that each name suggests.
    suggested: RefCell<HashMap<String, Option<Value<'f>>>>,
    depth: Cell<usize>,
    overridden: Overridden<'f>,
    /// What the views ask of a controller that two of them have.
    asked: RefCell<shared::Asked<'f>>,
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
            once: Once::default(),
            suggested: RefCell::default(),
            depth: Cell::new(0),
            overridden: Overridden::new(classes),
            asked: RefCell::default(),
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
        } else if !Overridden::is_of_rails(class.role) && self.classes.is_class(path) {
            // A class above calls the methods that this one has too.
            let line = self.classes.line(path);
            for member in inside.members.iter().filter(|own| !own.name.is_empty()) {
                let mut above = line
                    .iter()
                    .skip(1)
                    .filter_map(|path| self.classes.get(path));
                if above.any(|own| named(&own.file.inside.members, &member.name).is_some())
                    && self.overridden.is_called(self.classes, path, &member.name)
                {
                    steps.add(&body, Stop::member(path, &member.name), false);
                }
            }
        }
    }

    /// The steps of one method, or of a view.
    pub(super) fn member(&self, here: &Here<'_>, from: &Stop, steps: &mut Steps) {
        let chains = here.member.chains.iter();
        for chain in chains.filter(|chain| !self.only_validates(here, chain)) {
            self.value(here, chain, &mut |to, sure| steps.add(from, to, sure));
        }
    }

    /// Follows a chain, and gives its value.
    fn value(&self, here: &Here<'_>, chain: &Chain, out: Out<'_>) -> Option<Value<'f>> {
        // Two delegations can name each other.
        if self.depth.get() > DEPTH {
            self.once.stop();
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
            Root::Above => self.above(here, out),
            Root::Name(link) => self.name(here, link, out),
            Root::Other => None,
        };
        for (at, link) in chain.links.iter().enumerate() {
            self.rich_text(here, own, &chain.links[at..], out);
            own = match self.becomes(here, link) {
                Some(value) => Some(Value {
                    is_new: own.and_then(|own| own.is_new),
                    ..value
                }),
                None => self.apply(own?, link, out).1,
            };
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
