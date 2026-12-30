//! The path of a request through the code of a Django app (33m): what each
//! function does with the models, and the methods that it runs.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use ikarita_model::{FunctionLines, StepFact, Stop, TableFact};

use super::code::{Code, Id};
use super::outline::{Bind, Ex, Guard};

mod classes;
mod forms;
mod gone;
mod kinds;
mod models;
mod signals;
mod uses;

use classes::{Classes, Own};
use kinds::Kinds;
pub(super) use models::Models;
use signals::Signals;
pub(super) use uses::{Uses, has_verbs};

/// The classes and the models of the code; empty for a repository with no
/// Django.
#[derive(Debug, Default)]
pub(super) struct Base<'r> {
    classes: Classes,
    pub models: Models<'r>,
}

impl<'r> Base<'r> {
    pub(super) fn new(code: &Code<'r>) -> Self {
        let functions = code.outlines.iter().flat_map(|own| &own.functions);
        let mut binds = functions.flat_map(|own| &own.binds);
        let has_django = binds
            .any(|(_, bind)| matches!(bind, Bind::Import(full) if full.starts_with("django.")));
        if !has_django {
            return Base::default();
        }
        let classes = Classes::new(code);
        let models = Models::new(code, &classes);
        Base { classes, models }
    }
}

type Kept = HashMap<(Id, Option<Own>), Rc<Uses>>;

pub(super) struct Django<'c, 'r> {
    kinds: Kinds<'c, 'r>,
    signals: Signals,
    kept: RefCell<Kept>,
}

impl<'c, 'r> Django<'c, 'r> {
    pub(super) fn new(code: &'c Code<'r>, base: &'c Base<'r>) -> Self {
        let kinds = Kinds::new(code, &base.classes, &base.models);
        let mut signals = Signals::default();
        if !base.models.is_empty() {
            signals = Signals::new(&kinds);
            kinds.hear(&signals.rows());
        }
        Django {
            kinds,
            signals,
            kept: RefCell::default(),
        }
    }

    pub(super) fn models(&self) -> &'c Models<'r> {
        self.kinds.models
    }

    fn uses(&self, id: Id, own: Option<Own>) -> Rc<Uses> {
        if let Some(known) = self.kept.borrow().get(&(id, own)) {
            return Rc::clone(known);
        }
        let found = Rc::new(uses::uses(&self.kinds, &self.signals, id, own));
        let mut kept = self.kept.borrow_mut();
        kept.insert((id, own), Rc::clone(&found));
        found
    }

    /// The only object that a method can have; none for a function, and for a
    /// method of a class with other classes below it.
    fn only(&self, id: Id) -> Option<Own> {
        self.kinds.only(self.kinds.inside(id)?)
    }

    /// What a function does. A method of a base does with the class of its
    /// caller what this one says (D1150): the caller has these uses.
    pub(super) fn follow(&self, id: Id) -> Uses {
        let own = self.only(id);
        let mut found = Uses::clone(&self.uses(id, own));
        let class = self.kinds.inside(id);
        let knows = own.is_none() || class.is_some_and(|own| self.kinds.asks_act(own));
        if class.is_some() && knows {
            // The caller knows the row, or the action that says which one.
            found.open.clear();
        }
        self.lift(found)
    }

    /// The lines of a function that only some of its callers run.
    pub(super) fn waits(&self, id: Id) -> Vec<&'r Guard> {
        match self.kinds.models.is_empty() {
            true => Vec::new(),
            false => self.kinds.not_run(id, self.only(id)),
        }
    }

    /// What a view that is a class does for a method or for an action.
    pub(super) fn view(&self, class: Id, does: &str, verb: &str) -> Uses {
        let does = (does, verb);
        self.lift(uses::view(&self.kinds, &self.signals, class, does))
    }

    /// What a function that answers many methods does for one of them.
    pub(super) fn answer(&self, to: Id, verb: &str) -> Uses {
        self.lift(uses::answer(&self.kinds, &self.signals, to, verb))
    }

    /// True for a method of the class or of one above it.
    pub(super) fn has(&self, class: Id, to: Id) -> bool {
        let line = self.kinds.classes.line(self.kinds.code, class);
        let own = self.kinds.code.function(to).class;
        let mut all = line.own.iter();
        all.any(|class| class.file == to.file && Some(class.at) == own)
    }

    /// True for `self.name()` in a method of a base, when a class below it has
    /// a method of its own with this name.
    pub(super) fn is_other_below(&self, scope: Id, on: &Ex, name: &str) -> bool {
        let is_self = matches!(on, Ex::Name(own) if own == "self" || own == "cls");
        is_self
            && self.kinds.inside(scope).is_some_and(|class| {
                let mut below = self.kinds.classes.below(class);
                below.any(|own| {
                    let mut fields = self.kinds.code.class(own).fields.iter();
                    fields.any(|field| field.0 == name)
                })
            })
    }

    fn lift(&self, mut found: Uses) -> Uses {
        let mut front: Vec<_> = found.steps.iter().copied().collect();
        let mut seen = BTreeSet::new();
        while let Some((to, own, line)) = front.pop() {
            let only = self.only(to);
            let acts = own.is_some_and(|own| own.act.is_some());
            let is_shared = self.kinds.inside(to).is_some() && (only.is_none() || acts);
            if own.is_none() || !is_shared || !seen.insert((to, own)) {
                continue;
            }
            let (with, without) = (self.uses(to, own), self.uses(to, only));
            let tables = with.tables.difference(&without.tables);
            found.tables.extend(tables.map(|own| (own.0, own.1, line)));
            // With no action, another caller knows the row.
            if acts || own.is_none_or(|own| !self.kinds.asks_act(own.class)) {
                found.open.extend(with.open.first().map(|_| line));
            }
            let removed = with.removed.difference(&without.removed);
            found.removed.extend(removed.map(|own| (own.0, line)));
            for (to, own, at) in with.steps.difference(&without.steps) {
                // The same step, for an object that knows its action.
                let same = own.map(|own| Own { act: None, ..own });
                if !without.steps.contains(&(*to, same, *at)) {
                    found.steps.insert((*to, *own, line));
                }
                front.push((*to, *own, line));
            }
        }
        found
    }

    pub(super) fn gone(
        &self,
        first: BTreeMap<usize, BTreeSet<Stop>>,
        steps: &mut BTreeSet<StepFact>,
        tables: &mut BTreeSet<TableFact>,
    ) -> Vec<FunctionLines> {
        gone::gone(self.kinds.code, self.kinds.models, first, steps, tables)
    }
}
