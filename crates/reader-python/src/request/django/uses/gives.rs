//! The values that a view gives to its form: `kwargs["timer"] = …` in
//! `get_form_kwargs`. The lines of the form that wait for such a value are of
//! the addresses of this view (D1168).

use std::rc::Rc;

use super::super::classes::Own;
use super::super::kinds::Kinds;
use super::flags::{DEEPEST, is_of_call};
use super::{Reader, Uses};
use crate::request::code::Id;
use crate::request::outline::{Asks, Bind, Call, Ex, Guard};

impl<'r> Kinds<'_, 'r> {
    /// The texts in each `get_form_kwargs` of the view.
    fn given_by(&self, view: Id) -> Vec<&'r str> {
        let mut front: Vec<&'r Ex> = Vec::new();
        for class in &self.classes.line(self.code, view).own {
            for (name, bind) in &self.code.class(*class).fields {
                if let ("get_form_kwargs", Bind::Function(at)) = (name.as_str(), bind) {
                    let file = class.file;
                    let own = self.code.function(Id { file, at: *at });
                    front.extend(&own.runs);
                    front.extend(own.binds.iter().filter_map(|(_, bind)| match bind {
                        Bind::Value(value, _) => value.as_ref(),
                        Bind::Each(value) => Some(value),
                        _ => None,
                    }));
                }
            }
        }
        let mut found = Vec::new();
        while let Some(ex) = front.pop() {
            if let Ex::Text(text, _) = ex {
                found.push(text.as_str());
            }
            front.extend(ex.inner());
        }
        found
    }
}

/// True for a call that can hand the values on: `self.add_timer()`,
/// `initial(kwargs)`.
fn hands_on(ex: &Ex) -> bool {
    let is_own = |ex: &Ex| matches!(ex, Ex::Name(name) if name == "kwargs" || name == "self");
    let here = matches!(ex, Ex::Call(call) if call.args.iter().any(is_own)
        || matches!(&call.callee, Ex::Field(on, _) if is_own(on) || on.last() == "super"));
    here || ex.inner().into_iter().any(hands_on)
}

impl<'r> Reader<'_, 'r> {
    /// Reads a form of this view with the values that the view gives.
    pub(super) fn giving(&mut self, view: Own, does: impl FnOnce(&mut Self)) {
        let gives = Rc::new(self.kinds.given_by(view.class));
        let before = std::mem::replace(&mut self.gives, gives);
        does(self);
        self.gives = before;
    }

    /// The lines of a function that wait for a value which the view gives, and
    /// the same lines of the functions that it runs.
    pub(super) fn given(&mut self, to: Id, own: Option<Own>, call: Option<&'r Call>, line: u32) {
        if self.gives.is_empty() || self.depth > DEEPEST {
            return;
        }
        let kinds = self.kinds;
        let gives = Rc::clone(&self.gives);
        let waits =
            |own: &Guard| matches!(&own.asks, Asks::Given(name) if gives.contains(&name.as_str()));
        let function = kinds.code.function(to);
        let on: Vec<&Guard> = function.guards.iter().filter(|own| waits(own)).collect();
        let mut other = kinds.not_run(to, own);
        other.retain(|own| !waits(own) && (!is_of_call(own) || kinds.is_off(to, own, call)));
        let is_out = |line: u32| other.iter().any(|own| own.has(line));
        let before = std::mem::take(&mut self.found);
        if !on.is_empty() {
            self.lent(to, own, line, |line| {
                on.iter().any(|own| own.has(line)) && !is_out(line)
            });
        }
        let found = std::mem::take(&mut self.found);
        self.brought.add(found);
        let lines = function.runs.iter().zip(&function.lines);
        let hands = lines.filter(|(ex, line)| hands_on(ex) && !is_out(**line));
        let lines: Vec<u32> = hands.map(|(_, line)| *line).collect();
        if !lines.is_empty() {
            self.lent(to, own, line, |line| lines.contains(&line));
        }
        // These lines are of the function itself: only what they bring counts.
        self.found = before;
    }
}

impl Uses {
    pub(super) fn add(&mut self, all: Uses) {
        self.tables.extend(all.tables);
        self.steps.extend(all.steps);
        self.removed.extend(all.removed);
        self.open.extend(all.open);
    }
}
