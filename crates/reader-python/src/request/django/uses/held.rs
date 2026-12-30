//! A form asks if the table has its row: `if self.instance.pk` (D1161). The
//! view that makes the form knows it: `ShopForm(request.POST, instance=shop)`.

use super::super::classes::Own;
use super::super::kinds::{Kind, Kinds, is_super};
use super::Reader;
use super::flags::DEEPEST;
use crate::request::code::{Id, Value};
use crate::request::outline::{Asks, Call, Ex, Guard};

/// The calls that give a row of the table.
const ASKED: [&str; 6] = [
    "earliest",
    "first",
    "get",
    "get_object",
    "get_object_or_404",
    "latest",
];

impl<'r> Kinds<'_, 'r> {
    /// True for lines that wait for the row of a form. `self.instance` alone is
    /// a question only in a serializer: a form of Django always has one.
    pub(super) fn waits_for_row(&self, guard: &Guard, own: Option<Own>) -> bool {
        let Asks::Held(is_alone) = guard.asks else {
            return false;
        };
        own.is_some_and(|own| {
            self.is_form(own.class) && (!is_alone || self.is_serializer(own.class))
        })
    }

    /// Does the table have this row? None when the code does not say it.
    fn is_held(&self, ex: &'r Ex, scope: Id, depth: usize) -> Option<bool> {
        if self.is_made(ex, scope, 0) {
            return Some(false);
        }
        let Ex::Call(call) = self.told(ex, scope) else {
            return None;
        };
        let own = |ex: &Ex, name: &str| {
            let class = self.inside(scope).filter(|_| ex.last() == "self")?;
            self.classes.method(self.code, class, name)
        };
        let to = match &call.callee {
            Ex::Field(on, name) => own(on, name).map(Value::Function),
            _ => None,
        };
        match to.or_else(|| self.code.value(&call.callee, scope, 0)) {
            Some(Value::Function(to)) => {
                let gives = &self.code.function(to).gives;
                let is_row = |ex: &'r Ex| self.is_held(ex, to, depth + 1) == Some(true);
                (depth < DEEPEST && !gives.is_empty() && gives.iter().all(is_row)).then_some(true)
            }
            _ => ASKED.contains(&call.callee.last()).then_some(true),
        }
    }
}

impl<'r> Reader<'_, 'r> {
    /// The row of the form that a view makes with this call.
    pub(super) fn row_of(&self, call: &'r Call) -> Option<bool> {
        let Some(Kind::Class(own)) = self.of(&call.callee) else {
            return None;
        };
        let is_serializer = self.kinds.is_serializer(own.class);
        let first = call.args.first().filter(|_| is_serializer);
        match call.of("instance").or(first) {
            Some(ex) => self.kinds.is_held(ex, self.scope, 0),
            None => (!call.is_open && (is_serializer || call.args.len() < 8)).then_some(false),
        }
    }

    /// The row of the form that a method is called on: `form.save()`.
    pub(super) fn row_on(&self, on: &'r Ex) -> Option<bool> {
        if is_super(on) || matches!(on, Ex::Name(name) if name == "self") {
            return self.held;
        }
        match self.kinds.told(on, self.scope) {
            Ex::Call(call) => self.row_of(call),
            _ => None,
        }
    }

    /// The lines of a method of a form that wait for its row. With no answer,
    /// all of them: a view can use the form in both ways.
    pub(super) fn held(&mut self, to: Id, own: Option<Own>, line: u32) {
        let kinds = self.kinds;
        let guards = &kinds.code.function(to).guards;
        let waits = |guard: &&Guard| kinds.waits_for_row(guard, own);
        let all: Vec<&Guard> = guards.iter().filter(waits).collect();
        if all.is_empty() || self.depth > DEEPEST {
            return;
        }
        let other = kinds.not_run(to, own);
        let held = self.held;
        let is_out = |guard: &Guard| match kinds.waits_for_row(guard, own) {
            true => held.is_some_and(|held| held != guard.is),
            false => true,
        };
        self.lent(to, own, line, |line| {
            all.iter().any(|own| own.has(line))
                && !other.iter().any(|own| is_out(own) && own.has(line))
        });
    }
}
