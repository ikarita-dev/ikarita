//! The kind that a type of the code says: `QuerySet[Check]`, `type[Check]`.

use super::super::classes::Own;
use super::{Kind, Kinds};
use crate::request::code::{Id, Type};
use crate::request::outline::Ex;

/// The types of many values.
const MANY: [&str; 13] = [
    "AsyncIterator",
    "Collection",
    "Iterable",
    "Iterator",
    "List",
    "Manager",
    "QuerySet",
    "Sequence",
    "Set",
    "frozenset",
    "list",
    "set",
    "tuple",
];

impl Kinds<'_, '_> {
    /// The kind that a written type says: `QuerySet[Check]`, `type[Check]`.
    pub(in crate::request::django) fn written(
        &self,
        ex: &Ex,
        scope: Id,
        own: Option<Own>,
        depth: usize,
    ) -> Option<Kind> {
        if depth > 8 {
            return None;
        }
        match ex {
            Ex::Index(on, args) => {
                let inner = self.written(args.first()?, scope, own, depth + 1);
                match (on.last(), inner) {
                    ("type" | "Type", Some(Kind::Row(model))) => Some(Kind::Model(model)),
                    ("type" | "Type", Some(Kind::Object(own))) => Some(Kind::Class(own)),
                    ("Optional" | "Annotated" | "Union", inner) => inner,
                    (name, Some(Kind::Row(model))) if MANY.contains(&name) => {
                        Some(Kind::Set(model))
                    }
                    _ => None,
                }
            }
            Ex::Either(all) => all
                .iter()
                .find_map(|ex| self.written(ex, scope, own, depth + 1)),
            ex if ex.last() == "Self" => Some(self.object(self.own(scope, own)?)),
            ex => match self.code.type_of(ex, scope, 0)? {
                Type::Class(class) => Some(self.object(Own::of(class))),
                Type::Lib(full) => {
                    let is_django = ["django.", "rest_framework."];
                    if is_django.iter().any(|own| full.starts_with(own))
                        && (full.ends_with("Request"))
                    {
                        return Some(Kind::Request);
                    }
                    self.models.outside(&full).map(Kind::Row)
                }
            },
        }
    }
}
