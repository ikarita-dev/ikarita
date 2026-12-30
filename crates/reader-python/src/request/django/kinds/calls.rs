//! What a call gives, and the function that it runs.

use super::super::classes::Own;
use super::{Kind, Kinds};
use crate::request::code::{Id, Value};
use crate::request::outline::{Call, Ex};

/// The methods of a set that give a set.
const SAME: [&str; 25] = [
    "abulk_create",
    "aiterator",
    "alias",
    "all",
    "annotate",
    "bulk_create",
    "complex_filter",
    "defer",
    "difference",
    "distinct",
    "exclude",
    "extra",
    "filter",
    "get_queryset",
    "intersection",
    "iterator",
    "only",
    "order_by",
    "prefetch_related",
    "raw",
    "reverse",
    "select_for_update",
    "select_related",
    "union",
    "using",
];
/// The ones that give values, not rows.
const VALUES: [&str; 4] = ["dates", "datetimes", "values", "values_list"];
/// The ones that give one row.
const ONE: [&str; 15] = [
    "acreate",
    "aearliest",
    "afirst",
    "aget",
    "alast",
    "alatest",
    "create",
    "create_superuser",
    "create_user",
    "earliest",
    "first",
    "get",
    "last",
    "latest",
    "new",
];
/// The ones that give a row and a flag.
pub(in crate::request::django) const PAIR: [&str; 4] = [
    "aget_or_create",
    "aupdate_or_create",
    "get_or_create",
    "update_or_create",
];

/// True for `super()`.
pub(in crate::request::django) fn is_super(ex: &Ex) -> bool {
    matches!(ex, Ex::Call(own) if own.callee.last() == "super")
}

impl<'r> Kinds<'_, 'r> {
    /// The function of the repository that a method of a value is, with the
    /// object that it gets.
    pub(in crate::request::django) fn method(&self, on: Kind, name: &str) -> Option<(Id, Own)> {
        let of = |own: Own| Some((self.classes.method(self.code, own.class, name)?, own));
        match on {
            Kind::Row(model) | Kind::Model(model) => of(Own::of(self.models.all[model].class?)),
            Kind::Set(model) => self.models.line(model).find_map(|at| {
                let mut managers = self.models.all[at].managers.iter();
                managers.find_map(|class| {
                    of(Own {
                        model: Some(model),
                        ..Own::of(*class)
                    })
                })
            }),
            Kind::Object(own) | Kind::Class(own) => of(own),
            Kind::Values(_) | Kind::Pair(_) | Kind::Request => None,
        }
    }

    /// The function that a call runs, with its object.
    pub(super) fn answers(
        &self,
        call: &'r Call,
        scope: Id,
        own: Option<Own>,
        depth: usize,
    ) -> Option<(Id, Option<Own>)> {
        if let Ex::Field(on, name) = &call.callee {
            if is_super(on) {
                let (to, own) = self.above(scope, own, name)?;
                return Some((to, Some(own)));
            }
            if let Some(on) = self.deep(on, scope, own, depth) {
                let (to, own) = self.method(on, name)?;
                return Some((to, Some(own)));
            }
        }
        match self.code.value(&call.callee, scope, 0)? {
            Value::Function(id) => {
                // A function inside the method has the same `self`.
                let own = own.filter(|_| self.inside(id) == self.inside(scope));
                Some((id, own))
            }
            _ => None,
        }
    }

    /// The method that `super()` has here.
    pub(in crate::request::django) fn above(
        &self,
        scope: Id,
        own: Option<Own>,
        name: &str,
    ) -> Option<(Id, Own)> {
        let own = self.own(scope, own)?;
        let inner = self.inside(scope)?;
        let to = self.classes.above(self.code, own.class, inner, name)?;
        Some((to, own))
    }

    pub(super) fn called(
        &self,
        call: &'r Call,
        scope: Id,
        own: Option<Own>,
        depth: usize,
    ) -> Option<Kind> {
        let name = call.callee.last();
        if name == "get_user_model" {
            return Some(Kind::Model(self.models.user));
        }
        if let Some((to, own)) = self.answers(call, scope, own, depth) {
            let found = self.result(to, own, depth);
            // A manager whose `get_queryset` the text does not follow.
            return found.or_else(|| match self.object(own?) {
                Kind::Set(model) if name == "get_queryset" => Some(Kind::Set(model)),
                _ => None,
            });
        }
        match &call.callee {
            Ex::Name(_) => self.python(call, scope, own, depth),
            Ex::Field(on, name) => {
                if ["get", "pop"].contains(&name.as_str())
                    && let Some(found) = self.chosen(on, call.args.first(), scope, own)
                {
                    return Some(found);
                }
                let on = if is_super(on) {
                    self.own(scope, own).map(|own| self.object(own))
                } else {
                    self.deep(on, scope, own, depth)
                };
                on.and_then(|on| match on {
                    Kind::Object(own)
                        if name == "save"
                            || (["create", "update"].contains(&name.as_str())
                                && self.is_serializer(own.class)) =>
                    {
                        self.form_model(own.class).map(Kind::Row)
                    }
                    Kind::Object(own) => self.of_view(own, name),
                    on => given_by(on, name),
                })
            }
            _ => None,
        }
        .or_else(|| self.makes(call, scope, own, depth))
    }

    /// The functions of Python and of Django that give what they get.
    fn python(&self, call: &'r Call, scope: Id, own: Option<Own>, depth: usize) -> Option<Kind> {
        let at = |at: usize| self.deep(call.args.get(at)?, scope, own, depth);
        let model = || match at(0)? {
            Kind::Model(model) | Kind::Set(model) => Some(model),
            _ => None,
        };
        match call.callee.last() {
            "aget_object_or_404" | "get_object_or_404" | "max" | "min" | "next" => {
                model().map(Kind::Row)
            }
            "get_list_or_404" | "iter" | "list" | "reversed" | "set" | "sorted" | "tuple" => {
                model().map(Kind::Set)
            }
            "cast" if call.args.len() > 1 => {
                let written = self.written(&call.args[0], scope, own, 0);
                written.or_else(|| at(1))
            }
            "copy" | "deepcopy" => at(0),
            _ => None,
        }
    }

    /// The object of `Check(…)`.
    fn makes(&self, call: &'r Call, scope: Id, own: Option<Own>, depth: usize) -> Option<Kind> {
        match self.deep(&call.callee, scope, own, depth)? {
            Kind::Model(model) => Some(Kind::Row(model)),
            Kind::Class(own) => Some(Kind::Object(own)),
            _ => None,
        }
    }

    /// What a function of the repository gives back.
    pub(super) fn result(&self, to: Id, own: Option<Own>, depth: usize) -> Option<Kind> {
        let key = (to, own);
        if let Some(known) = self.results.borrow().get(&key) {
            return *known;
        }
        self.results.borrow_mut().insert(key, None);
        let function = self.code.function(to);
        let written = function.gives_type.as_ref();
        let written = written.and_then(|ex| self.written(ex, to, own, 0));
        let found = match written {
            Some(Kind::Row(_) | Kind::Set(_) | Kind::Model(_) | Kind::Values(_)) => written,
            // The class of an object can be one below the written one.
            _ => {
                let mut gives = function.gives.iter();
                let given = gives.find_map(|ex| self.deep(ex, to, own, depth + 1));
                given.or(written)
            }
        };
        self.results.borrow_mut().insert(key, found);
        found
    }
}

/// What a method of Django gives.
fn given_by(on: Kind, name: &str) -> Option<Kind> {
    let (Kind::Set(model) | Kind::Values(model)) = on else {
        return None;
    };
    if SAME.contains(&name) {
        Some(on)
    } else if VALUES.contains(&name) {
        Some(Kind::Values(model))
    } else if ONE.contains(&name) && on == Kind::Set(model) {
        Some(Kind::Row(model))
    } else if PAIR.contains(&name) {
        Some(Kind::Pair(model))
    } else {
        None
    }
}
