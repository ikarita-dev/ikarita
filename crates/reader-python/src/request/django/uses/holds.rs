//! The lines of a function that a request does not run: they are for another
//! action of the view, or only for a new row (D1159).

use super::super::classes::Own;
use super::super::kinds::{Kind, Kinds};
use super::Reader;
use super::calls::is_rest;
use crate::request::code::{Bound, Id, Value};
use crate::request::outline::{Asks, Call, Ex, Function, Guard};

fn calls(ex: &Ex) -> bool {
    matches!(ex, Ex::Call(_)) || ex.inner().into_iter().any(calls)
}

/// True for a function with one address for each of many methods:
/// `@api_view(["GET", "POST"])`.
pub(in crate::request) fn has_verbs(function: &Function) -> bool {
    let is = |call: &Call| {
        let list = ["action", "api_view", "require_http_methods"];
        let given = call.args.iter().chain(call.of("methods"));
        list.contains(&call.callee.last())
            && given
                .into_iter()
                .any(|own| matches!(own, Ex::List(all) if all.len() > 1))
    };
    let mut all = function.decorators.iter();
    all.any(|own| matches!(own, Ex::Call(call) if is(call)))
}

impl<'r> Kinds<'_, 'r> {
    fn has_action(&self, class: Id) -> bool {
        is_rest(&self.classes.line(self.code, class))
    }

    /// True for a view whose code asks for the action or for the method.
    pub(in crate::request::django) fn asks_act(&self, class: Id) -> bool {
        if let Some(known) = self.asks.borrow().get(&class) {
            return *known;
        }
        let line = self.classes.line(self.code, class);
        let is_rest = is_rest(&line);
        let is = |own: &Guard| own.is_method() || is_rest && own.is_action();
        let found = line.own.iter().any(|own| {
            let mut all = self.code.outlines[own.file].functions.iter();
            all.any(|f| f.class == Some(own.at) && f.guards.iter().any(is))
        });
        self.asks.borrow_mut().insert(class, found);
        found
    }

    /// The object of a view for one action and one method, when its code asks for
    /// one of them.
    pub(super) fn acting(&self, class: Id, does: &str, verb: &str) -> Own {
        let act = self.asks_act(class).then(|| {
            let mut acts = self.acts.borrow_mut();
            let act = (does.to_owned(), verb.to_owned());
            acts.iter().position(|own| *own == act).unwrap_or_else(|| {
                acts.push(act);
                acts.len() - 1
            })
        });
        Own {
            class,
            model: None,
            act,
        }
    }

    /// The lines that wait for a class, for a flag that a call can turn off, or
    /// for an action that is not the one of the object. With no action, all of them: each view says what it runs.
    pub(in crate::request::django) fn not_run(
        &self,
        scope: Id,
        own: Option<Own>,
    ) -> Vec<&'r Guard> {
        let all = &self.code.function(scope).guards;
        // Another method than these ones has a row that the table has.
        let function = self.code.function(scope);
        let name = function.name.rsplit('.').next().unwrap_or_default();
        let is_both = function.class.is_none() || ["clean", "full_clean", "save"].contains(&name);
        let of_none = all.iter().filter(|own| match own.asks {
            Asks::Class | Asks::Join => own.is,
            Asks::Given(_) => true,
            Asks::New => own.is || is_both,
            _ => false,
        });
        let mut found: Vec<_> = of_none.collect();
        found.extend(self.switched(scope).iter());
        let class = own.map(|own| own.class).or_else(|| self.inside(scope));
        let form = own.or_else(|| class.map(Own::of));
        found.extend(all.iter().filter(|own| self.waits_for_row(own, form)));
        let is_rest = |class: Id| self.has_action(class);
        let is = |is: &dyn Fn(Id) -> bool| {
            class.is_some_and(|own| is(own) || self.classes.below(own).any(is))
        };
        let of_action = all.iter().any(Guard::is_action) && is(&is_rest);
        let of_method = all.iter().any(Guard::is_method)
            && (has_verbs(function) || is(&|class| self.is_view(class)));
        if of_action || of_method {
            let acts = self.acts.borrow();
            let act = own.and_then(|own| acts.get(own.act?));
            found.extend(all.iter().filter(|own| match &own.asks {
                Asks::Action(all) if of_action => {
                    act.is_none_or(|act| all.contains(&act.0) != own.is)
                }
                Asks::Method(all) if of_method => {
                    act.is_none_or(|act| act.1 != "ANY" && all.contains(&act.1) != own.is)
                }
                _ => false,
            }));
        }
        found
    }

    /// True for a function of a signal that does nothing for a row of this
    /// model, or nothing for a new one. `is_all` is true for a function that
    /// hears each model: when it chooses in a way that the map cannot read, it
    /// is deaf too.
    pub(super) fn is_deaf(&self, to: Id, model: usize, is_all: bool, is_new: Option<bool>) -> bool {
        let own: &'r Function = self.code.function(to);
        let is_not = |guard: &'r Guard| match &guard.asks {
            Asks::New => is_new.is_some_and(|own| own != guard.is),
            Asks::Model => is_all,
            Asks::Sender(ex) if is_all => self
                .senders(ex, to)
                .is_none_or(|all| all.contains(&model) != guard.is),
            Asks::Has(name) if is_all => self.has_name(model, name) != guard.is,
            _ => false,
        };
        let not: Vec<&Guard> = own.guards.iter().filter(|own| is_not(own)).collect();
        let is_if = |line: u32| own.guards.iter().any(|own| own.lines.0 == line);
        let is_out = |line: u32| is_if(line) || not.iter().any(|own| own.has(line));
        let mut runs = own.runs.iter().zip(&own.lines);
        !not.is_empty() && runs.all(|(ex, line)| is_out(*line) || !calls(ex))
    }

    /// The models of `sender in WATCHED`; none when one of them is not known.
    fn senders(&self, ex: &'r Ex, scope: Id) -> Option<Vec<usize>> {
        let (all, scope): (Vec<&'r Ex>, Id) = match (ex, self.code.value(ex, scope, 0)) {
            (Ex::List(all), _) => (all.iter().collect(), scope),
            (
                _,
                Some(Value::Bound(Bound {
                    value: Some(Ex::List(all)),
                    scope,
                    each: false,
                    ..
                })),
            ) => (all.iter().collect(), scope),
            _ => (vec![ex], scope),
        };
        let one = |ex: &'r Ex| match self.of(ex, scope, None)? {
            Kind::Model(model) => Some(model),
            _ => None,
        };
        all.into_iter().map(one).collect()
    }

    fn has_name(&self, model: usize, name: &str) -> bool {
        let class = self.models.all[model].class;
        self.models.relation(model, name, false).is_some()
            || class.is_some_and(|own| self.classes.field(self.code, own, name).is_some())
    }
}

impl<'r> Reader<'_, 'r> {
    /// True for the first `save` of a row that this function makes.
    pub(super) fn is_new(&mut self, on: &'r Ex) -> Option<bool> {
        let Ex::Name(name) = on else {
            return None;
        };
        // `update(self, instance, data)` of a serializer has a row of now.
        let own = &self.kinds.code.function(self.scope).name;
        if name == "instance" && own.ends_with(".update") {
            return Some(false);
        }
        let is_first = !self.saved.contains(&name.as_str());
        self.saved.push(name);
        let Some(Value::Bound(Bound {
            value: Some(Ex::Call(call)),
            scope,
            each: false,
            ..
        })) = self.kinds.code.value(on, self.scope, 0)
        else {
            return None;
        };
        let is_made = scope == self.scope && matches!(self.of(&call.callee), Some(Kind::Model(_)));
        let is_asked = ["first", "get", "get_object", "get_object_or_404", "last"]
            .contains(&call.callee.last());
        match (is_first && is_made, is_asked) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        }
    }
}
