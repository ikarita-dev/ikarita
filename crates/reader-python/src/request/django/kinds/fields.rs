//! What a field of a value is: a relation of a row, a manager of a model, or a
//! field of an object.

use super::super::classes::{Own, around};
use super::{Kind, Kinds};
use crate::request::code::Id;
use crate::request::outline::Bind;

impl<'r> Kinds<'_, 'r> {
    /// A field of a value.
    pub(in crate::request::django) fn field(
        &self,
        on: Kind,
        name: &str,
        depth: usize,
    ) -> Option<Kind> {
        match on {
            Kind::Model(model) => {
                let is_start = |at: usize| self.models.all[at].starts.contains(&name);
                if self.is_start(name) || self.models.line(model).any(is_start) {
                    return Some(Kind::Set(model));
                }
                if name == "through" && self.models.is_between(model) {
                    return Some(on);
                }
                // `Channel.checks.through`.
                let own = self.models.relation(model, name, false)?;
                own.between.map(Kind::Model)
            }
            Kind::Row(model) => {
                if let Some(own) = self.models.relation(model, name, false) {
                    return Some(match own.is_many {
                        true => Kind::Set(own.to),
                        false => Kind::Row(own.to),
                    });
                }
                let class = self.models.all[model].class?;
                let own = Own::of(class);
                self.member(own, name, depth)
            }
            Kind::Request => (name == "user").then_some(Kind::Row(self.models.user)),
            Kind::Object(own) if name == "instance" && self.form_model(own.class).is_some() => {
                self.form_model(own.class).map(Kind::Row)
            }
            Kind::Object(own) | Kind::Class(own) => {
                let found = self.member(own, name, depth);
                found.or_else(|| self.of_view(own, name))
            }
            Kind::Set(_) | Kind::Values(_) | Kind::Pair(_) => None,
        }
    }

    /// `objects`, and the names that Django gives to it itself.
    pub(super) fn is_start(&self, name: &str) -> bool {
        ["objects", "_default_manager", "_base_manager"].contains(&name)
    }

    /// A field of an object: its value in the class or in a method, or what a
    /// property gives.
    pub(super) fn member(&self, own: Own, name: &str, depth: usize) -> Option<Kind> {
        let of_class = |bind, scope| self.bound(bind, scope, own, depth);
        if let Some((bind, class)) = self.classes.field(self.code, own.class, name) {
            if let Bind::Function(at) = bind {
                let id = Id {
                    file: class.file,
                    at: *at,
                };
                let is_property = self.code.is_property(id);
                return is_property.then(|| self.result(id, Some(own), depth))?;
            }
            let found = of_class(bind, around(self.code, class));
            if found.is_some() {
                return found;
            }
        }
        let line = self.classes.line(self.code, own.class);
        line.own.iter().find_map(|class| {
            let mut sets = self.code.class(*class).sets.iter();
            sets.find_map(|(field, method, bind)| {
                let scope = Id {
                    file: class.file,
                    at: *method,
                };
                (field == name).then(|| of_class(bind, scope))?
            })
        })
    }

    fn bound(&self, bind: &'r Bind, scope: Id, own: Own, depth: usize) -> Option<Kind> {
        let Bind::Value(value, of) = bind else {
            return None;
        };
        let written = of.as_ref().and_then(|of| self.written(of, scope, None, 0));
        written.or_else(|| self.deep(value.as_ref()?, scope, Some(own), depth))
    }
}
