//! What a name holds (33h): a local name, `@repair`, a helper, or the model
//! that the name suggests.

use ikarita_model::Stop;

use super::super::callbacks::running;
use super::super::classes::Role;
use super::{Follow, Form, Given, Here, Key, Out, Value};
use crate::parse::{Link, Member};
use crate::paths::{at_or_below, in_folder};

impl<'f> Follow<'f> {
    /// A name with no receiver: a local name, a method of the class, or a
    /// helper.
    pub(super) fn name(&self, here: &Here<'_>, link: &Link, out: Out<'_>) -> Option<Value<'f>> {
        let name = link.name.as_str();
        if here.member.sets.iter().any(|(own, _)| own == name) {
            return self.held(here, name);
        }
        if here.member.params.iter().any(|own| own == name) {
            return self.by_name(name);
        }
        self.special(here, link, out);
        if !here.view
            && let Some(this) = self.this(here)
        {
            let (found, value) = self.apply(this, link, out);
            if found {
                return value;
            }
            // A module calls a method of the class that has it. A class calls
            // one of a class below: another class below does not run it.
            let (users, sure) = self.classes.method_of_users(here.path, name);
            for (owner, _) in &users {
                out(Stop::member(owner, name), sure);
            }
            if let Some((owner, member)) = users.first() {
                let value = self.result(this, owner, member);
                return value.map(|value| Value {
                    sure: value.sure && sure,
                    ..value
                });
            }
        }
        if let Some(value) = self.helper(here, name, out) {
            return value;
        }
        if here.view || name.starts_with("current_") {
            return self.by_name(name);
        }
        None
    }

    /// The method of a helper: a view has the ones of all files.
    pub(super) fn helper(
        &self,
        here: &Here<'_>,
        name: &str,
        out: Out<'_>,
    ) -> Option<Option<Value<'f>>> {
        let folder = in_folder(&self.pages.app.folder, "app/helpers");
        if !here.view && !at_or_below(&folder, here.path) {
            return None;
        }
        let mut owners = self.helpers.get(name)?.clone();
        // Two controllers can share a method with this name: the one that
        // shows the view gives its own.
        let shown_by = self.shown_by.get(here.path).into_iter().flatten();
        let shown_by: Vec<&str> = shown_by.copied().collect();
        if !shown_by.is_empty() && shown_by.iter().all(|own| owners.contains(own)) {
            owners.retain(|own| shown_by.contains(own));
        }
        let mut found = Vec::new();
        for path in owners {
            if let Some(own) = self.classes.method(path, name) {
                found.push(own);
            }
        }
        found.dedup_by_key(|(path, _)| *path);
        let sure = found.len() == 1;
        let of_controller = |path: &str| {
            let class = self.classes.get(path);
            class.is_some_and(|class| class.role == Role::Controller)
        };
        if here.view && !sure && found.iter().all(|(path, _)| of_controller(path)) {
            let owners = found.iter().map(|(path, _)| *path).collect();
            let asked = (here.path.to_owned(), name.to_owned(), owners);
            self.asked.borrow_mut().insert(asked);
        } else {
            for (path, _) in &found {
                out(Stop::member(path, name), sure);
            }
        }
        let (path, member) = *found.first()?;
        let this = Value {
            path,
            form: Form::One,
            sure,
            is_new: None,
        };
        Some(self.result(this, path, member))
    }

    /// What a name holds in a method, in its class, or for a view in the
    /// controller that shows it.
    pub(super) fn held(&self, here: &Here<'_>, name: &str) -> Option<Value<'f>> {
        let member = std::ptr::from_ref(here.member) as usize;
        if self.once.is_open(&Key::Set(member, name.to_owned())) {
            return None;
        }
        let find = || self.held_in(here, name).or_else(|| self.by_name(name));
        self.kept(Key::Held(member, name.to_owned()), false, find)
    }

    /// The value of a search: for `keeps`, its first value is the last word.
    pub(super) fn kept(
        &self,
        key: Key<'f>,
        keeps: bool,
        find: impl FnOnce() -> Option<Value<'f>>,
    ) -> Option<Value<'f>> {
        let find = || find().map(Given::of);
        let given = if keeps {
            self.once.first(key, find)
        } else {
            self.once.get(key, find)
        };
        given?.value
    }

    pub(super) fn held_in(&self, here: &Here<'_>, name: &str) -> Option<Value<'f>> {
        let own = self.of_sets(here, name);
        if own.is_some() || !name.starts_with('@') {
            return own;
        }
        if here.view {
            let owners = self.shown_by.get(here.path);
            let mut owners = owners.into_iter().flatten().collect::<Vec<_>>();
            owners.dedup();
            let values: Vec<Value<'f>> = owners
                .iter()
                .filter_map(|path| self.of_class(path, name))
                .collect();
            return one_of(&values);
        }
        self.of_callbacks(here, name)
            .or_else(|| self.of_class(here.path, name))
    }

    /// What `@name` holds in an action: the value of the callbacks that run
    /// before it, and not the one of another action.
    fn of_callbacks(&self, here: &Here<'_>, name: &str) -> Option<Value<'f>> {
        let class = self.classes.get(here.path)?;
        let action = &here.member.name;
        if class.role != Role::Controller || action.is_empty() {
            return None;
        }
        let key = Key::Class(format!("{}#{action}", here.path), name.to_owned());
        self.kept(key, true, || self.set_before(here.path, action, name))
    }

    fn set_before(&self, path: &str, action: &str, name: &str) -> Option<Value<'f>> {
        let run = running(self.classes, path, action);
        // The last callback that sets the name wins.
        let run = run.iter().rev().filter(|(own, _)| *own != action);
        let members: Vec<_> = run
            .filter_map(|(own, _)| self.classes.method(path, own))
            .filter(|(_, own)| own.sets.iter().any(|(own, _)| own == name))
            .collect();
        self.of_members(&members, name)
    }

    /// What the methods give to `@name`.
    fn of_members(&self, members: &[(&'f str, &'f Member)], name: &str) -> Option<Value<'f>> {
        let mut values = Vec::new();
        for (path, member) in members {
            let Some(class) = self.classes.get(path) else {
                continue;
            };
            let here = Here {
                path,
                member,
                nestings: &class.file.inside.nestings,
                view: false,
            };
            let member = std::ptr::from_ref(*member) as usize;
            if !self.once.is_open(&Key::Held(member, name.to_owned())) {
                let key = Key::Set(member, name.to_owned());
                values.extend(self.kept(key, false, || self.of_sets(&here, name)));
            }
        }
        one_of(&values)
    }

    pub(super) fn of_sets(&self, here: &Here<'_>, name: &str) -> Option<Value<'f>> {
        let sets = here.member.sets.iter().filter(|(own, _)| own == name);
        let values: Vec<Value<'f>> = sets
            .filter_map(|(_, chain)| self.value(here, chain, &mut |_, _| {}))
            .collect();
        one_of(&values)
    }

    /// What `@name` holds in the methods of a class.
    pub(super) fn of_class(&self, path: &str, name: &str) -> Option<Value<'f>> {
        let key = Key::Class(path.to_owned(), name.to_owned());
        self.kept(key, true, || self.set_in(path, name))
    }

    fn set_in(&self, path: &str, name: &str) -> Option<Value<'f>> {
        let line = self.classes.line(path);
        let files = line
            .iter()
            .filter_map(|path| Some((*path, self.classes.get(path)?.file)));
        let members = files.flat_map(|(path, file)| {
            let members = file.inside.members.iter();
            members.map(move |own| (path, own))
        });
        let members: Vec<_> = members
            .filter(|(_, own)| own.sets.iter().any(|(own, _)| own == name))
            .collect();
        self.of_members(&members, name)
    }

    /// The model that a name suggests: `repair` and `@repairs`. The code does
    /// not prove it.
    pub(super) fn by_name(&self, name: &str) -> Option<Value<'f>> {
        let name = name.trim_start_matches('@');
        let name = name.strip_prefix("current_").unwrap_or(name);
        if let Some(known) = self.suggested.borrow().get(name) {
            return *known;
        }
        let value = self.suggested_by(name);
        self.suggested.borrow_mut().insert(name.to_owned(), value);
        value
    }

    fn suggested_by(&self, name: &str) -> Option<Value<'f>> {
        let rules = &self.context.rules[self.at];
        let one = rules.singular(name);
        let path = self.classes.exact(&rules.camel(&one))?;
        let is_model = self.classes.get(path)?.role == Role::Model;
        is_model.then_some(Value {
            path,
            form: if one == name { Form::One } else { Form::Many },
            sure: false,
            is_new: None,
        })
    }
}

/// The value of a name with several: two classes are not sure.
fn one_of<'f>(values: &[Value<'f>]) -> Option<Value<'f>> {
    let first = values
        .iter()
        .find(|value| value.sure)
        .or_else(|| values.first())?;
    let same = values.iter().all(|value| value.path == first.path);
    let as_new = values.iter().all(|value| value.is_new == first.is_new);
    Some(Value {
        sure: first.sure && same,
        is_new: first.is_new.filter(|_| as_new),
        ..*first
    })
}
