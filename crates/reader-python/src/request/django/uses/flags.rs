//! A flag that a call turns off: `revision.activate(update_db=False)` does not
//! run the lines of `if update_db` (D1160). When one call of the code turns a
//! flag off, these lines are not of the function: each other call has them.

use std::rc::Rc;

use super::super::classes::Own;
use super::super::kinds::{Kind, Kinds};
use super::{Reader, Uses};
use crate::request::code::{Id, Value};
use crate::request::outline::{Asks, Call, Ex, Guard};

/// The most calls inside calls that bring their lines up.
pub(super) const DEEPEST: usize = 4;

/// True for lines that one call can turn off.
pub(super) fn is_of_call(guard: &Guard) -> bool {
    matches!(guard.asks, Asks::Flag(_) | Asks::Filled(..) | Asks::Said(_))
}

impl<'r> Kinds<'_, 'r> {
    /// The value of a flag of the function in one call; none when the call does
    /// not say it.
    fn flag(&self, to: Id, name: &str, call: Option<&Call>) -> Option<bool> {
        let mut flags = call.into_iter().flat_map(|own| &own.flags);
        if let Some((_, flag)) = flags.find(|own| own.0 == name) {
            return Some(*flag);
        }
        let own = self.code.function(to);
        let flag = own.parameters.iter().find(|own| own.name == name)?.flag;
        flag.filter(|_| self.is_missing(to, name, call))
    }

    /// True for a call that does not give this parameter.
    fn is_missing(&self, to: Id, name: &str, call: Option<&Call>) -> bool {
        let own = self.code.function(to);
        let place = own.parameters.iter().position(|own| own.name == name);
        let first = usize::from(own.class.is_some());
        let last = place.map_or(0, |place| place.saturating_sub(first));
        !call.is_some_and(|own| own.is_open || own.of(name).is_some() || own.args.len() > last)
    }

    /// True for a new row that the code makes only to use its values: the rows
    /// that it joins come from no table.
    pub(super) fn is_made(&self, ex: &'r Ex, scope: Id, depth: usize) -> bool {
        let Ex::Call(call) = self.told(ex, scope) else {
            return false;
        };
        match self.code.value(&call.callee, scope, 0) {
            Some(Value::Class(_)) => matches!(self.of(ex, scope, None), Some(Kind::Row(_))),
            Some(Value::Function(to)) if depth < DEEPEST => {
                let gives = &self.code.function(to).gives;
                !gives.is_empty() && gives.iter().all(|ex| self.is_made(ex, to, depth + 1))
            }
            _ => false,
        }
    }

    /// The value of a name of the function.
    pub(super) fn told(&self, ex: &'r Ex, scope: Id) -> &'r Ex {
        match (ex, self.code.value(ex, scope, 0)) {
            (Ex::Name(_), Some(Value::Bound(own))) if own.scope == scope && !own.each => {
                own.value.unwrap_or(ex)
            }
            _ => ex,
        }
    }

    pub(super) fn is_off(&self, to: Id, guard: &'r Guard, call: Option<&Call>) -> bool {
        match &guard.asks {
            Asks::Filled(name, ex) => self.is_missing(to, name, call) && self.is_made(ex, to, 0),
            // With no call, Django runs the function and can give the value.
            Asks::Said(name) => guard.is && call.is_some() && self.is_missing(to, name, call),
            Asks::Flag(name) => self.flag(to, name, call).is_some_and(|own| own != guard.is),
            _ => false,
        }
    }

    /// The lines of a function that one of its calls turns off.
    pub(super) fn switched(&self, to: Id) -> Rc<Vec<&'r Guard>> {
        if let Some(known) = self.switched.borrow().get(&to) {
            return Rc::clone(known);
        }
        let own = self.code.function(to);
        let name = own.name.rsplit('.').next().unwrap_or_default();
        let flags = own.guards.iter();
        let flags = flags.filter(|own| is_of_call(own));
        let found = flags.filter(|guard| {
            let mut all = self.calls().get(name).into_iter().flatten();
            all.any(|(scope, call)| {
                // `route.merge()` is no call of the function `merge`.
                let is_own = || self.code.value(&call.callee, *scope, 0);
                let is_own = || matches!(is_own(), Some(Value::Function(own)) if own == to);
                self.is_off(to, guard, Some(call)) && (own.class.is_some() || is_own())
            })
        });
        let found = Rc::new(found.collect());
        let mut kept = self.switched.borrow_mut();
        kept.insert(to, Rc::clone(&found));
        found
    }
}

impl<'r> Reader<'_, 'r> {
    /// The lines of a function with flags that this call does not turn off.
    pub(super) fn flags(&mut self, to: Id, own: Option<Own>, call: Option<&'r Call>, line: u32) {
        let kinds = self.kinds;
        let all = kinds.switched(to);
        if all.is_empty() || self.depth > DEEPEST {
            return;
        }
        let (off, on): (Vec<&Guard>, Vec<&Guard>) =
            all.iter().partition(|own| kinds.is_off(to, own, call));
        let other = kinds.not_run(to, own);
        self.lent(to, own, line, |line| {
            on.iter().any(|own| own.has(line))
                && !off.iter().any(|own| own.has(line))
                && !other.iter().any(|own| !is_of_call(own) && own.has(line))
        });
    }

    /// The lines of a function of a signal for the rows that a relation joins,
    /// when the model has such a relation.
    pub(super) fn joined(&mut self, to: Id, model: usize, line: u32) {
        let kinds = self.kinds;
        let of_join = |own: &&Guard| own.is && own.asks == Asks::Join;
        let on: Vec<&Guard> = kinds
            .code
            .function(to)
            .guards
            .iter()
            .filter(of_join)
            .collect();
        let models = kinds.models;
        if on.is_empty()
            || self.depth > DEEPEST
            || !(models.is_between(model) || models.joins(model))
        {
            return;
        }
        self.lent(to, None, line, |line| on.iter().any(|own| own.has(line)));
    }

    /// The lines of `save`, or of a function that hears it, for a new row or
    /// for one that the table has. With no answer, none of them.
    pub(super) fn fresh(&mut self, to: Id, own: Option<Own>, is_new: Option<bool>, line: u32) {
        let kinds = self.kinds;
        let guards = &kinds.code.function(to).guards;
        let Some(is_new) = is_new.filter(|_| self.depth <= DEEPEST) else {
            return;
        };
        if guards.iter().any(|own| own.asks == Asks::New) {
            let other = kinds.not_run(to, own);
            let is_out = |own: &&Guard| own.asks != Asks::New || own.is != is_new;
            self.lent(to, own, line, |line| {
                let mut of_new = guards.iter().filter(|own| own.asks == Asks::New);
                of_new.any(|own| own.has(line))
                    && !other.iter().any(|own| is_out(own) && own.has(line))
            });
        }
        // `super().save()` in it gets the same row.
        if let Some((above, own)) = kinds.above(to, own, "save") {
            self.fresh(above, Some(own), Some(is_new), line);
        }
    }

    /// The lines of a view that is a function for one method of the request.
    pub(super) fn answers(&mut self, to: Id, verb: &str, line: u32) {
        let kinds = self.kinds;
        let guards = &kinds.code.function(to).guards;
        let is_on = |own: &Guard| match &own.asks {
            Asks::Method(all) => all.iter().any(|own| own == verb) == own.is,
            _ => true,
        };
        let other = kinds.not_run(to, None);
        self.lent(to, None, line, |line| {
            guards.iter().any(|own| own.is_method() && own.has(line))
                && !guards.iter().any(|own| !is_on(own) && own.has(line))
                && !other.iter().any(|own| !own.is_method() && own.has(line))
        });
    }

    /// Some lines of a function, as uses of the line that calls it.
    pub(super) fn lent(&mut self, to: Id, own: Option<Own>, line: u32, runs: impl Fn(u32) -> bool) {
        let kinds = self.kinds;
        let function = kinds.code.function(to);
        let mut inner = Reader {
            kinds,
            signals: self.signals,
            scope: to,
            own,
            found: Uses::default(),
            saved: Vec::new(),
            plain: true,
            depth: self.depth + 1,
            held: self.held,
            gives: self.gives.clone(),
            brought: Uses::default(),
        };
        for (ex, line) in function.runs.iter().zip(&function.lines) {
            if runs(*line) {
                inner.read(ex, *line, None);
            }
        }
        self.found.take(inner.found, line);
        self.brought.take(inner.brought, line);
    }
}
