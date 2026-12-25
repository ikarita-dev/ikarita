//! What a call does on a value (33h): the method that runs, the events of a
//! record, and the value that the call gives.

use ikarita_model::Stop;

use super::super::classes::Role;
use super::super::names::{self, Gives};
use super::DEPTH;
use super::{Follow, Form, Here, Out, Value};
use crate::parse::{Link, Member};

impl<'f> Follow<'f> {
    /// One call on a value: true when the map knows what it is, and the
    /// value that it gives.
    pub(super) fn apply(
        &self,
        on: Value<'f>,
        link: &Link,
        out: Out<'_>,
    ) -> (bool, Option<Value<'f>>) {
        let Some(class) = self.classes.get(on.path) else {
            return (false, None);
        };
        let name = match (link.name.as_str(), link.words.first()) {
            ("send" | "public_send", Some(word)) => word.as_str(),
            (name, _) => name,
        };
        let of_class = on.form != Form::One;
        let with = |form| Some(Value { form, ..on });
        // `validate :price` in the body of a class is a macro, not a call.
        let events = match name {
            "validate" if on.form == Form::Class => &[],
            _ => names::events(name, link.new.or(on.is_new)),
        };
        if class.role == Role::Model {
            let runs = |event: &str| !(link.unchecked && event == names::VALID);
            for (event, sure) in events.iter().filter(|(event, _)| runs(event)) {
                out(Stop::member(on.path, event), on.sure && *sure);
            }
        }
        // A mailer and a job run their method for a call of the class.
        if of_class && class.role == Role::Job && names::runs(name) {
            if let Some((owner, _)) = self.classes.method(on.path, "perform") {
                out(Stop::member(owner, "perform"), on.sure);
            }
            return (true, None);
        }
        let of_self = format!("self.{name}");
        let mut found = None;
        if of_class {
            found = self.classes.method(on.path, &of_self);
        }
        if found.is_none()
            && (!of_class || matches!(class.role, Role::Mailer | Role::Current | Role::Other))
        {
            found = self.classes.method(on.path, name);
        }
        if let Some((owner, member)) = found {
            out(Stop::member(owner, &member.name), on.sure);
            return (true, self.result(on, owner, member));
        }
        // A class in `app/models` can be no record, with its own `initialize`.
        let is_made = name == "new" && on.form == Form::Class;
        if is_made && let Some((owner, _)) = self.classes.method(on.path, "initialize") {
            out(Stop::member(owner, "initialize"), on.sure);
        }
        if class.role == Role::Model && !link.words.is_empty() {
            self.loads(on, &link.words, out);
        }
        if let Some(value) = self.association(on, name, out) {
            return (true, Some(value));
        }
        if class.role == Role::Model {
            match (names::of_model(name), on.form) {
                (Some(Gives::One), Form::Class | Form::Many) => {
                    let one = with(Form::One).map(|own| Value {
                        is_new: names::is_new(name),
                        ..own
                    });
                    return (true, one);
                }
                (Some(Gives::Many), Form::Class | Form::Many) => return (true, with(Form::Many)),
                _ => {}
            }
        }
        if name == "[]" && on.form == Form::Many {
            return (true, with(Form::One));
        }
        if is_made {
            return (true, with(Form::One));
        }
        if self.has_attribute(on.path, name) {
            return (true, self.attribute(on.path, name));
        }
        if names::is_same(name) {
            return (true, Some(on));
        }
        (!events.is_empty(), None)
    }

    /// True for `attribute :user` of `Current`, and for `attr_reader :user`.
    /// An `attribute` of another model is a value, not an object.
    pub(super) fn has_attribute(&self, path: &str, name: &str) -> bool {
        let line = self.classes.line(path);
        let mut files = line.iter().filter_map(|path| self.classes.get(path));
        files.any(|class| {
            class.file.inside.macros.iter().any(|own| {
                let is_one = match own.name.as_str() {
                    "attr_reader" | "attr_accessor" => true,
                    "attribute" => class.role == Role::Current,
                    _ => false,
                };
                is_one && own.args.iter().any(|own| own == name)
            })
        })
    }

    /// The value of an attribute: from what the class sets, else its name.
    pub(super) fn attribute(&self, path: &str, name: &str) -> Option<Value<'f>> {
        let held = self.of_class(path, &format!("@{name}"));
        held.or_else(|| self.by_name(name))
    }

    /// The value that a method gives.
    pub(super) fn result(
        &self,
        on: Value<'f>,
        owner: &'f str,
        member: &'f Member,
    ) -> Option<Value<'f>> {
        if member.scope {
            return Some(Value {
                form: Form::Many,
                ..on
            });
        }
        let key = (owner, member.name.as_str());
        let known = self.known.borrow().get(&key).copied();
        let value = match known {
            Some(value) => value,
            None => {
                self.known.borrow_mut().insert(key, None);
                let inside = &self.classes.get(owner)?.file.inside;
                let here = Here {
                    path: owner,
                    member,
                    nestings: &inside.nestings,
                    view: false,
                };
                let chain = member.result.as_ref();
                let value = chain.and_then(|chain| self.value(&here, chain, &mut |_, _| {}));
                self.known.borrow_mut().insert(key, value);
                value
            }
        }?;
        // A method of a module or of a class above gives the class itself.
        let path = if value.path == owner {
            on.path
        } else {
            value.path
        };
        Some(Value {
            path,
            sure: value.sure && on.sure,
            ..value
        })
    }

    /// The associations that `includes(:mechanic, bike: :customer)` loads.
    pub(super) fn loads(&self, on: Value<'f>, words: &[String], out: Out<'_>) {
        let mut open = vec![on];
        for word in words {
            let found = open.iter().rev().copied();
            let mut found = found.filter_map(|from| self.association(from, word, &mut |_, _| {}));
            if let Some(value) = found.next() {
                out(Stop::member(value.path, ""), value.sure);
                open.push(value);
            }
        }
    }

    /// The model of an association, or of a method that another object does
    /// (`delegate :customer, to: :bike`).
    pub(super) fn association(&self, on: Value<'f>, name: &str, out: Out<'_>) -> Option<Value<'f>> {
        if self.depth.get() > DEPTH {
            return None;
        }
        self.depth.set(self.depth.get() + 1);
        let value = self.association_of(on, name, out);
        self.depth.set(self.depth.get() - 1);
        value
    }

    pub(super) fn association_of(
        &self,
        on: Value<'f>,
        name: &str,
        out: Out<'_>,
    ) -> Option<Value<'f>> {
        // `create_webhook!` and `build_webhook` of `has_one :webhook`.
        let made = ["create_", "build_"].iter().find_map(|start| {
            let name = name.strip_prefix(start)?;
            Some((*start, name.trim_end_matches('!')))
        });
        if let Some((start, one)) = made
            && on.form == Form::One
            && self.classes.method(on.path, one).is_none()
            && let Some(value) = self.association(on, one, out)
        {
            if start == "create_" {
                for event in [names::CREATE, names::VALID] {
                    out(Stop::member(value.path, event), value.sure);
                }
            }
            return Some(value);
        }
        for path in self.classes.line(on.path).iter() {
            let file = self.classes.get(path)?.file;
            if let Some(own) = file.associations.iter().find(|own| own.name == name) {
                if own.unknown {
                    return None;
                }
                let rules = &self.context.rules[self.at];
                let class = match &own.class_name {
                    Some(name) => name.clone(),
                    None if own.many => rules.camel(&rules.singular(&own.name)),
                    None => rules.camel(&own.name),
                };
                let nesting = &file.nestings[own.nesting as usize];
                let to = self.classes.of(&class, nesting)?;
                out(Stop::member(to, ""), on.sure);
                return Some(Value {
                    path: to,
                    form: if own.many { Form::Many } else { Form::One },
                    sure: on.sure,
                    is_new: None,
                });
            }
            for own in file
                .inside
                .macros
                .iter()
                .filter(|own| own.name == "delegate")
            {
                let to = own.option("to").and_then(<[String]>::first);
                if let Some(to) = to.filter(|to| *to != name)
                    && own.args.iter().any(|own| own == name)
                {
                    let this = Value {
                        form: Form::One,
                        ..on
                    };
                    let next = self.apply(this, &Link::named(to), out).1?;
                    return self.apply(next, &Link::named(name), out).1;
                }
            }
        }
        None
    }
}
