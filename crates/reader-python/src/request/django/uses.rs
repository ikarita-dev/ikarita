//! What a function reads and writes with the models of Django (33m, D1156),
//! and the methods that it runs.

use std::collections::BTreeSet;
use std::rc::Rc;

use ikarita_model::TableAccess::{self, Read, Write};

use super::super::code::Id;
use super::super::outline::{Call, Ex};
use super::classes::Own;
use super::kinds::{Kind, Kinds, is_super};
use super::signals::Signals;

mod calls;
mod flags;
mod forms;
mod gives;
mod held;
mod holds;
mod lookups;
mod others;
mod signed;
mod starts;
mod views;
mod writes;

pub(in crate::request) use holds::has_verbs;
use starts::{Chain, ONLY_WRITES};
pub(super) use views::{answer, view};

/// What one function does itself.
#[derive(Clone, Debug, Default)]
pub(in crate::request) struct Uses {
    /// The models, each with its line.
    pub tables: BTreeSet<(usize, TableAccess, u32)>,
    /// The functions that it runs, with the object that each one gets.
    pub steps: BTreeSet<(Id, Option<Own>, u32)>,
    /// The models whose rows it removes: other rows can go too.
    pub removed: BTreeSet<(usize, u32)>,
    /// A `save` or a `delete` of a row that the code does not say.
    pub open: BTreeSet<u32>,
}

impl Uses {
    /// The uses of other lines, at the line that brings them.
    fn take(&mut self, all: Uses, line: u32) {
        let tables = all.tables.into_iter();
        self.tables.extend(tables.map(|own| (own.0, own.1, line)));
        let steps = all.steps.into_iter();
        self.steps.extend(steps.map(|own| (own.0, own.1, line)));
        let removed = all.removed.into_iter();
        self.removed.extend(removed.map(|own| (own.0, line)));
        self.open.extend(all.open.first().map(|_| line));
    }
}

pub(super) struct Reader<'a, 'r> {
    kinds: &'a Kinds<'a, 'r>,
    signals: &'a Signals,
    scope: Id,
    own: Option<Own>,
    found: Uses,
    /// The rows that the function saved before.
    saved: Vec<&'r str>,
    /// True for lines that are not of the function itself: their functions are
    /// steps too.
    plain: bool,
    depth: usize,
    /// Does the table have the row of the form? None when the code does not say.
    held: Option<bool>,
    /// The names of the values that a view gives to its form.
    gives: Rc<Vec<&'r str>>,
    /// What the lines that wait for these values do.
    brought: Uses,
}

/// The uses of one function, for the class of the object that it gets.
pub(super) fn uses<'r>(
    kinds: &Kinds<'_, 'r>,
    signals: &Signals,
    scope: Id,
    own: Option<Own>,
) -> Uses {
    let function = kinds.code.function(scope);
    let mut reader = Reader::new(kinds, signals, scope, own);
    reader.signed_in(function);
    let other = kinds.not_run(scope, own);
    for (at, ex) in function.runs.iter().enumerate() {
        let line = function.lines.get(at).copied().unwrap_or(function.line);
        if other.iter().any(|own| own.has(line)) {
            continue;
        }
        reader.plain = own.is_some_and(|own| own.act.is_some())
            && function
                .guards
                .iter()
                .any(|own| (own.is_action() || own.is_method()) && own.has(line));
        reader.read(ex, line, None);
    }
    reader.whole()
}

impl<'a, 'r> Reader<'a, 'r> {
    fn new(kinds: &'a Kinds<'a, 'r>, signals: &'a Signals, scope: Id, own: Option<Own>) -> Self {
        Reader {
            kinds,
            signals,
            scope,
            own,
            found: Uses::default(),
            saved: Vec::new(),
            plain: false,
            depth: 0,
            held: None,
            gives: Rc::default(),
            brought: Uses::default(),
        }
    }

    /// The uses of the function, with the ones that a view brings to a form.
    fn whole(mut self) -> Uses {
        self.found.add(self.brought);
        self.found
    }

    fn add(&mut self, model: usize, access: TableAccess, line: u32) {
        let all = self.kinds.models.line(model);
        self.found.tables.extend(all.map(|own| (own, access, line)));
    }

    /// A method that Django runs, with the flags that it has by itself.
    fn step(&mut self, (to, own): (Id, Own), line: u32) {
        self.found.steps.insert((to, Some(own), line));
        self.flags(to, Some(own), None, line);
        self.held(to, Some(own), line);
        self.given(to, Some(own), None, line);
    }

    /// A method that a call runs.
    fn step_of(&mut self, (to, own): (Id, Own), call: &'r Call) {
        self.found.steps.insert((to, Some(own), call.line));
        self.flags(to, Some(own), Some(call), call.line);
        self.held(to, Some(own), call.line);
        self.given(to, Some(own), Some(call), call.line);
    }

    fn of(&self, ex: &'r Ex) -> Option<Kind> {
        self.kinds.of(ex, self.scope, self.own)
    }

    fn read(&mut self, ex: &'r Ex, line: u32, chain: Option<Chain<'r>>) {
        match ex {
            Ex::Call(call) => {
                // `….get(pk=1).delete()` reads the row first.
                let is_row = matches!(self.of(ex), Some(Kind::Row(_)));
                self.call(call, chain.filter(|_| !is_row));
            }
            Ex::Field(on, name) => self.field(ex, on, name, line, chain),
            Ex::Name(name) => {
                if name == "self" {
                    // `self.filter(…)` in a manager.
                    if let (Some(Kind::Set(model)), Some(_)) = (self.of(ex), chain) {
                        self.start(model, None, line, chain);
                    }
                } else {
                    self.constant(ex, line);
                }
            }
            Ex::Text(..) | Ex::Hole => {}
            Ex::Sum(all, line) => self.all(all, *line),
            ex => self.all(ex.inner(), line),
        }
    }

    fn all(&mut self, all: impl IntoIterator<Item = &'r Ex>, line: u32) {
        for ex in all {
            self.read(ex, line, None);
        }
    }

    /// A field that is not the name of a call.
    fn field(
        &mut self,
        ex: &'r Ex,
        on: &'r Ex,
        name: &'r str,
        line: u32,
        chain: Option<Chain<'r>>,
    ) {
        let line = match on {
            Ex::Call(call) => call.line,
            _ => line,
        };
        let models = self.kinds.models;
        match self.of(on) {
            Some(Kind::Row(model)) => {
                if let Some(own) = models.relation(model, name, false) {
                    if own.is_many {
                        self.start(own.to, own.between, line, chain);
                    } else {
                        self.add(own.to, Read, line);
                    }
                } else if let Some(to) = self.kinds.method(Kind::Row(model), name) {
                    self.step(to, line);
                }
            }
            Some(Kind::Model(model)) => match self.kinds.field(Kind::Model(model), name, 0) {
                Some(Kind::Set(_)) => self.start(model, None, line, chain),
                _ => {
                    if let Some(to) = self.kinds.method(Kind::Model(model), name) {
                        self.step(to, line);
                    }
                }
            },
            Some(Kind::Request) if name == "user" => self.add(models.user, Read, line),
            Some(on) => {
                if let (Kind::Object(form), "data") = (on, name) {
                    self.shows(form, line);
                }
                if let Some(to) = self.kinds.method(on, name) {
                    self.step(to, line);
                }
            }
            None => self.constant(ex, line),
        }
        self.read(on, line, None);
    }

    fn call(&mut self, call: &'r Call, chain: Option<Chain<'r>>) {
        let line = call.line;
        match &call.callee {
            Ex::Field(on, name) => {
                let writes = chain.is_some_and(|own| ONLY_WRITES.contains(&own.last));
                if is_super(on) {
                    self.above(name, call);
                } else {
                    // `Item.objects.select_related("shop").create(…)` brings no row.
                    if !(writes && name.ends_with("_related")) {
                        self.method(on, name, call);
                    }
                    let last = chain.map_or(name.as_str(), |own| own.last);
                    self.read(on, line, Some(Chain { first: name, last }));
                }
            }
            Ex::Name(_) => {}
            callee => self.read(callee, line, None),
        }
        self.function(call);
        let named = call.named.iter().map(|own| &own.1);
        for ex in call.args.iter().chain(named) {
            self.read(ex, line, None);
        }
    }

    /// `row.save()`, `Check.objects.filter(…)`, `self.notify()`.
    fn method(&mut self, on: &'r Ex, name: &'r str, call: &'r Call) {
        let kind = self.of(on);
        let own = kind.and_then(|kind| self.kinds.method(kind, name));
        let before = self.held;
        if matches!(kind, Some(Kind::Object(_))) {
            self.held = self.row_on(on);
        }
        if let Some(own) = own {
            self.step_of(own, call);
        }
        match kind {
            Some(Kind::Row(model)) => self.row(model, on, name, call),
            Some(Kind::Set(model)) if own.is_none() => self.set(model, Some(on), name, call),
            Some(Kind::Object(object)) => self.object(object, name, own.is_some(), call),
            Some(_) => {}
            None => self.unknown(on, name, call),
        }
        self.held = before;
    }

    /// A method of an object of the app: of a form, or of a view.
    fn object(&mut self, own: Own, name: &str, is_own: bool, call: &'r Call) {
        let line = call.line;
        // `form.save(commit=False)` gives the row, and writes nothing.
        if name == "save"
            && call
                .flags
                .iter()
                .any(|own| *own == ("commit".to_owned(), false))
        {
            return;
        }
        // A serializer that chooses its fields shows what its maker says:
        // `ShopSerializer(nested=True).to_representation(shop)`.
        let is_above = matches!(&call.callee, Ex::Field(on, _) if is_super(on));
        if name == "to_representation" && !is_above && self.kinds.is_open(own.class) {
            return;
        }
        if !is_own && self.kinds.is_view(own.class) {
            self.built(own, name, line);
        } else if !is_own && name == "authenticate_credentials" {
            self.token(own, line);
        } else {
            self.form(own, name, is_own, line);
        }
    }

    /// `super().save()`: what Django itself does for this object.
    fn above(&mut self, name: &'r str, call: &'r Call) {
        if let Some(to) = self.kinds.above(self.scope, self.own, name) {
            self.step_of(to, call);
            return;
        }
        let own = self.kinds.own(self.scope, self.own);
        match own.map(|own| self.kinds.object(own)) {
            Some(Kind::Row(model)) if SAVES.contains(&name) || REMOVES.contains(&name) => {
                self.add(model, Write, call.line);
            }
            Some(Kind::Set(model)) => self.set(model, None, name, call),
            Some(Kind::Object(object)) => self.object(object, name, false, call),
            _ => {}
        }
    }
}

const SAVES: [&str; 2] = ["asave", "save"];
const REMOVES: [&str; 2] = ["adelete", "delete"];
