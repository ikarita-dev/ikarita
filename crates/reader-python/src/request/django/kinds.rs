//! What an expression is for Django (33m): a row, a set of rows, a class of a
//! model, an object of a class, or a request.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use super::super::code::{Bound, Code, Fast, Id, Value};
use super::super::outline::{Bind, Call, Ex, Guard};
use super::classes::{Classes, Own};
use super::models::Models;

mod calls;
mod fields;
mod given;
mod views;
mod written;

pub(super) use calls::{PAIR, is_super};

/// The most expressions that one value goes through.
const DEEPEST: usize = 60;

/// The kind of a value; the number is the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Kind {
    Row(usize),
    /// Rows: a manager, a queryset, a list of rows.
    Set(usize),
    /// Values of rows: `values_list("name")`.
    Values(usize),
    Model(usize),
    /// `get_or_create(…)`: the row, then a flag.
    Pair(usize),
    Object(Own),
    Class(Own),
    /// The request of Django, with its `user`.
    Request,
}

/// A value of the code: an expression, the function of its code, and the class
/// of `self` there.
type Key = (*const Ex, Id, Option<Own>);

/// What each function gives, by the class of its object.
type Results = Fast<(Id, Option<Own>), Option<Kind>>;

/// Finds the kind of a value.
pub(in crate::request) struct Kinds<'c, 'r> {
    pub code: &'c Code<'r>,
    pub classes: &'c Classes,
    pub models: &'c Models<'r>,
    known: RefCell<Fast<Key, Option<Kind>>>,
    results: RefCell<Results>,
    /// The model of each class of a view.
    views: RefCell<Fast<Own, Option<usize>>>,
    given: RefCell<Fast<(Id, usize), Option<Kind>>>,
    /// The actions of the views.
    pub acts: RefCell<Vec<(String, String)>>,
    pub asks: RefCell<Fast<Id, bool>>,
    /// The lines of each function that a call can turn off.
    pub switched: RefCell<Fast<Id, Rc<Vec<&'r Guard>>>>,
    /// Each call of the code by the last name that it calls.
    calls: OnceCell<HashMap<&'r str, Vec<(Id, &'r Call)>>>,
    /// The classes that `REST_FRAMEWORK` of the settings names.
    pub settings: OnceCell<Vec<Id>>,
    /// The model of each class of a manager; none when it has more than one.
    rows: HashMap<Id, Option<usize>>,
}

impl<'c, 'r> Kinds<'c, 'r> {
    pub(super) fn new(code: &'c Code<'r>, classes: &'c Classes, models: &'c Models<'r>) -> Self {
        let mut rows: HashMap<Id, Option<usize>> = HashMap::new();
        for at in 0..models.own {
            let model = models.base(at);
            for class in &models.all[at].managers {
                for own in &classes.line(code, *class).own {
                    let known = rows.entry(*own).or_insert(Some(model));
                    if *known != Some(model) {
                        *known = None;
                    }
                }
            }
        }
        Kinds {
            code,
            classes,
            models,
            known: RefCell::default(),
            results: RefCell::default(),
            views: RefCell::default(),
            given: RefCell::default(),
            acts: RefCell::default(),
            asks: RefCell::default(),
            switched: RefCell::default(),
            calls: OnceCell::new(),
            settings: OnceCell::new(),
            rows,
        }
    }

    /// The row that the function of a signal gets as `instance`.
    pub(super) fn hear(&self, rows: &[(Id, usize)]) {
        let mut given = self.given.borrow_mut();
        for (function, model) in rows {
            let mut all = self.code.function(*function).parameters.iter();
            if let Some(place) = all.position(|own| own.name == "instance") {
                given.insert((*function, place), Some(Kind::Row(*model)));
            }
        }
    }

    /// The class of the method that this code is in.
    pub(super) fn inside(&self, scope: Id) -> Option<Id> {
        let outline = self.code.outlines[scope.file];
        let mut at = scope.at;
        while at != 0 {
            let own = &outline.functions[at];
            if let Some(class) = own.class {
                return Some(Id {
                    file: scope.file,
                    at: class,
                });
            }
            at = own.around;
        }
        None
    }

    /// The object of a method, when the code can have only one class for it.
    pub(super) fn only(&self, class: Id) -> Option<Own> {
        if let Some(model) = self.rows.get(&class) {
            return model.map(|model| Own {
                model: Some(model),
                ..Own::of(class)
            });
        }
        // A proxy with no method of its own is the same as its base.
        let is_same = |own: Id| {
            let model = self.models.by_class.get(&own);
            let mut fields = self.code.class(own).fields.iter();
            model.is_some_and(|at| self.models.base(*at) != *at)
                && !fields.any(|(_, bind)| matches!(bind, Bind::Function(_)))
        };
        let is_alone = self.classes.below(class).all(is_same);
        is_alone.then_some(Own::of(class))
    }

    /// `self` in this code.
    pub(super) fn own(&self, scope: Id, own: Option<Own>) -> Option<Own> {
        own.or_else(|| self.only(self.inside(scope)?))
    }

    pub(super) fn object(&self, own: Own) -> Kind {
        match (own.model, self.models.by_class.get(&own.class)) {
            (Some(model), _) => Kind::Set(model),
            (None, Some(model)) => Kind::Row(*model),
            (None, None) => Kind::Object(own),
        }
    }

    fn class(&self, class: Id) -> Kind {
        match self.models.by_class.get(&class) {
            Some(model) => Kind::Model(*model),
            None => Kind::Class(Own::of(class)),
        }
    }

    pub(super) fn of(&self, ex: &'r Ex, scope: Id, own: Option<Own>) -> Option<Kind> {
        self.deep(ex, scope, own, 0)
    }

    fn deep(&self, ex: &'r Ex, scope: Id, own: Option<Own>, depth: usize) -> Option<Kind> {
        if depth > DEEPEST || matches!(ex, Ex::Hole | Ex::Text(..) | Ex::Sum(..)) {
            return None;
        }
        let key = (std::ptr::from_ref(ex), scope, own);
        if let Some(known) = self.known.borrow().get(&key) {
            return *known;
        }
        // "Not known" is kept too: a name with many values is read one time.
        self.known.borrow_mut().insert(key, None);
        let found = self.kind(ex, scope, own, depth + 1);
        self.known.borrow_mut().insert(key, found);
        found
    }

    fn kind(&self, ex: &'r Ex, scope: Id, own: Option<Own>, depth: usize) -> Option<Kind> {
        match ex {
            Ex::Name(name) if name == "self" || name == "cls" => {
                let found = self.object(self.own(scope, own)?);
                Some(match found {
                    Kind::Row(model) if name == "cls" => Kind::Model(model),
                    Kind::Object(own) if name == "cls" => Kind::Class(own),
                    found => found,
                })
            }
            Ex::Name(name) => {
                let all = self.code.all_of(name, scope).into_iter();
                let mut all = all.map(|value| self.value(&value, own, depth));
                all.find_map(|own| own)
            }
            Ex::Field(on, name) => match self.deep(on, scope, own, depth) {
                Some(on) => self.field(on, name, depth),
                // A module, or a class of a library.
                None => self.value(&self.code.value(ex, scope, 0)?, own, depth),
            },
            Ex::Either(all) => all.iter().find_map(|ex| self.deep(ex, scope, own, depth)),
            Ex::List(all) | Ex::Many(all) => match self.deep(all.first()?, scope, own, depth)? {
                Kind::Row(model) => Some(Kind::Set(model)),
                _ => None,
            },
            Ex::Index(on, keys) => self.item(on, keys, scope, own, depth),
            Ex::Call(call) => self.called(call, scope, own, depth),
            Ex::Hole | Ex::Text(..) | Ex::Sum(..) => None,
        }
    }

    /// `value[at]`, also as the outline writes `row, is_new = value`.
    fn item(
        &self,
        on: &'r Ex,
        keys: &'r [Ex],
        scope: Id,
        own: Option<Own>,
        depth: usize,
    ) -> Option<Kind> {
        if let Some(found) = self.chosen(on, keys.first(), scope, own) {
            return Some(found);
        }
        let is_place = !keys.is_empty() && keys.iter().all(|own| *own == Ex::Hole);
        if is_place
            && let Some((ex, scope, own)) = self.part(on, keys.len() - 1, (scope, own), depth)
        {
            return self.deep(ex, scope, own, depth);
        }
        match self.deep(on, scope, own, depth)? {
            Kind::Set(model) | Kind::Row(model) => Some(Kind::Row(model)),
            Kind::Pair(model) if keys.len() == 1 => Some(Kind::Row(model)),
            _ => None,
        }
    }

    /// The item of `return row, count`.
    fn part(
        &self,
        ex: &'r Ex,
        at: usize,
        (scope, own): (Id, Option<Own>),
        depth: usize,
    ) -> Option<(&'r Ex, Id, Option<Own>)> {
        match ex {
            Ex::List(all) => Some((all.get(at)?, scope, own)),
            Ex::Call(call) => {
                let (to, own) = self.answers(call, scope, own, depth)?;
                let mut gives = self.code.function(to).gives.iter();
                gives.find_map(|ex| match ex {
                    Ex::List(all) => Some((all.get(at)?, to, own)),
                    _ => None,
                })
            }
            _ => None,
        }
    }

    /// The kind of a value of the code.
    fn value(&self, value: &Value<'r>, own: Option<Own>, depth: usize) -> Option<Kind> {
        match value {
            Value::Class(class) => Some(self.class(*class)),
            Value::Object(class) => Some(self.object(Own::of(*class))),
            Value::Lib(full) => self.models.outside(full).map(Kind::Model),
            Value::Parameter(function, place) => self.parameter(*function, *place, own, depth),
            Value::Bound(Bound {
                value,
                of,
                scope,
                each,
            }) => {
                if let Some(written) = of.and_then(|of| self.written(of, *scope, own, 0)) {
                    return Some(written);
                }
                let own = own.filter(|_| scope.at != 0);
                let found = self.deep((*value)?, *scope, own, depth)?;
                match (found, *each) {
                    (Kind::Set(model) | Kind::Row(model), true) => Some(Kind::Row(model)),
                    (_, true) => None,
                    (found, false) => Some(found),
                }
            }
            Value::Function(_) | Value::File(_) | Value::Result(_) | Value::Made(..) => None,
        }
    }
}
