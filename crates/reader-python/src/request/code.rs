//! What a name of the code stands for (33k): a function, a class, an object
//! of a class, or something of a library. It is the text that says it: the
//! names of a function, an import, a written type and `__init__`.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use ikarita_model::Once;

use super::outline::{Bind, Call, Class, Ex, Function, Outline};
use crate::look::Look;
use crate::resolve::Spot;

pub(in crate::request) use fast::Fast;
pub(super) use types::Type;

mod fast;
mod items;
mod member;
mod types;

/// The most names that one value goes through.
pub(super) const STEPS: usize = 14;

/// A function or a class: its file, and its place in the outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct Id {
    pub file: usize,
    pub at: usize,
}

/// A value, with the function whose code writes it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bound<'r> {
    pub value: Option<&'r Ex>,
    /// The type that the code writes.
    pub of: Option<&'r Ex>,
    pub scope: Id,
    /// True for an element of the value: `for x in value`.
    pub each: bool,
}

#[derive(Clone, Debug)]
pub(super) enum Value<'r> {
    Function(Id),
    Class(Id),
    File(usize),
    /// An item of a library, by its full name.
    Lib(String),
    /// An object of a class of the repository.
    Object(Id),
    /// What a function of the repository gives.
    Result(Id),
    /// What a call of a library gives.
    Made(String, &'r Call, Id),
    Bound(Bound<'r>),
    /// A parameter of a function, by its place.
    Parameter(Id, usize),
}

/// Texts by the place of their expression, its function and its depth.
type Texts = Fast<(usize, Id, usize), Rc<Vec<String>>>;

/// The outlines of the kept files.
pub(super) struct Code<'r> {
    pub look: &'r Look<'r>,
    pub paths: Vec<&'r str>,
    pub outlines: Vec<&'r Outline>,
    by_path: HashMap<&'r str, usize>,
    /// The place of each import of a file: the code names one many times.
    imports: RefCell<HashMap<(usize, &'r str), Option<Spot>>>,
    /// The names of each file that are in no function.
    tops: Vec<OnceCell<Fast<&'r str, Vec<&'r Bind>>>>,
    /// What each name of a function is: the code of a base class is read again
    /// for each class below it.
    names: RefCell<Fast<(Id, &'r str), Option<Value<'r>>>>,
    /// Each class with its bases.
    lines: RefCell<Fast<Id, Rc<Vec<Id>>>>,
    /// The class of the object that each function gives.
    gives: Once<Id, Id>,
    /// What each expression can be, by its place.
    items: Once<(usize, Id), Rc<items::Items<'r>>>,
    /// The texts of each expression, by its place and its depth in the search.
    pub(super) texts: RefCell<Texts>,
}

impl<'r> Code<'r> {
    pub(super) fn new(look: &'r Look<'r>, kept: &[&'r str]) -> Self {
        let own = kept
            .iter()
            .filter_map(|path| Some((*path, &look.file(path)?.outline)));
        let (paths, outlines): (Vec<&str>, Vec<&Outline>) =
            own.filter(|(_, own)| !own.functions.is_empty()).unzip();
        let tops = outlines.iter().map(|_| OnceCell::new()).collect();
        Code {
            look,
            by_path: paths
                .iter()
                .enumerate()
                .map(|own| (*own.1, own.0))
                .collect(),
            paths,
            outlines,
            imports: RefCell::default(),
            tops,
            names: RefCell::default(),
            lines: RefCell::default(),
            gives: Once::default(),
            items: Once::default(),
            texts: RefCell::default(),
        }
    }

    /// True when a value goes through too many names: what needs it is not
    /// the last word.
    fn is_deep(&self, depth: usize) -> bool {
        let is_deep = depth > STEPS;
        if is_deep {
            self.gives.stop();
        }
        is_deep
    }

    pub(super) fn file(&self, path: &str) -> Option<usize> {
        self.by_path.get(path).copied()
    }

    /// The item that a text names: `"api.auth.TokenAuthentication"`.
    pub(super) fn at_text(&self, text: &str) -> Option<Value<'r>> {
        let spot = self.look.absolute(self.paths.first()?, text)?;
        self.of_file(self.file(&spot.path)?, &spot.name?, 0)
    }

    pub(super) fn function(&self, id: Id) -> &'r Function {
        &self.outlines[id.file].functions[id.at]
    }

    pub(super) fn class(&self, id: Id) -> &'r Class {
        &self.outlines[id.file].classes[id.at]
    }

    /// Each function, also the code of each file in no function.
    pub(super) fn functions(&self) -> impl Iterator<Item = Id> {
        self.outlines
            .iter()
            .enumerate()
            .flat_map(|(file, own)| (0..own.functions.len()).map(move |at| Id { file, at }))
    }

    fn top(&self, file: usize) -> &Fast<&'r str, Vec<&'r Bind>> {
        self.tops[file].get_or_init(|| {
            let mut found: Fast<&'r str, Vec<&'r Bind>> = Fast::default();
            for (name, bind) in &self.outlines[file].functions[0].binds {
                found.entry(name).or_default().push(bind);
            }
            found
        })
    }

    /// Each value that the code gives a name of this function, or of one
    /// around it.
    pub(super) fn binds(&self, name: &str, scope: Id) -> Vec<Value<'r>> {
        let mut at = scope.at;
        loop {
            let id = Id {
                file: scope.file,
                at,
            };
            let own = self.function(id);
            let is = |bind: &'r Bind| self.bound(bind, id, 0);
            let mut found: Vec<Value<'r>> = if at == 0 {
                let all = self.top(scope.file).get(name).into_iter().flatten();
                all.filter_map(|bind| is(bind)).collect()
            } else {
                let all = own.binds.iter().filter(|own| own.0 == name);
                all.filter_map(|(_, bind)| is(bind)).collect()
            };
            let place = own.parameters.iter().position(|own| own.name == name);
            found.extend(place.map(|place| Value::Parameter(id, place)));
            if !found.is_empty() {
                return found;
            }
            if at == 0 {
                return Vec::new();
            }
            at = own.around;
        }
    }

    /// What a bind gives.
    fn bound(&self, bind: &'r Bind, scope: Id, depth: usize) -> Option<Value<'r>> {
        let id = |at: usize| Id {
            file: scope.file,
            at,
        };
        let value = |value: Option<&'r Ex>, of: Option<&'r Ex>, each: bool| {
            Some(Value::Bound(Bound {
                value,
                of,
                scope,
                each,
            }))
        };
        match bind {
            Bind::Value(own, of) => value(own.as_ref(), of.as_ref(), false),
            Bind::With(own) => value(Some(own), None, false),
            Bind::Each(own) => value(Some(own), None, true),
            Bind::Function(at) => Some(Value::Function(id(*at))),
            Bind::Class(at) => Some(Value::Class(id(*at))),
            Bind::Import(full) => self.import(full, scope, depth),
        }
    }

    /// What an import gives: an item of the repository, else of a library.
    fn import(&self, full: &'r str, scope: Id, depth: usize) -> Option<Value<'r>> {
        let path = self.paths[scope.file];
        let lib = || (!full.starts_with('.')).then(|| Value::Lib(full.to_owned()));
        let mut imports = self.imports.borrow_mut();
        let spot = imports.entry((scope.file, full));
        let spot = spot.or_insert_with(|| self.look.find(path, full)).clone();
        drop(imports);
        let Some(Spot { path: to, name }) = spot else {
            return lib();
        };
        let Some(file) = self.file(&to) else {
            return lib();
        };
        let Some(name) = name else {
            return Some(Value::File(file));
        };
        if to == path && name == full.trim_start_matches('.') {
            // No module of the repository has it.
            return lib();
        }
        let mut names = name.split('.');
        let first = names.next()?;
        let mut found = self.of_file(file, first, depth + 1)?;
        for name in names {
            found = self.member(&found, name, depth + 1)?;
        }
        Some(found)
    }

    /// A name at the top of a file: its own one, else the one that a star
    /// import or a module inside a package gives.
    pub(super) fn of_file(&self, file: usize, name: &str, depth: usize) -> Option<Value<'r>> {
        if self.is_deep(depth) {
            return None;
        }
        let top = Id { file, at: 0 };
        let mut own = self.top(file).get(name).into_iter().flatten();
        // `try: import a … except: a = None`.
        let known = own.find_map(|bind| match bind {
            Bind::Value(None | Some(Ex::Hole), None) => None,
            bind => self.bound(bind, top, depth + 1),
        });
        if known.is_some() {
            return known;
        }
        let path = self.paths[file];
        let spot = self.look.member(path, name)?;
        let to = self.file(&spot.path)?;
        match spot.name {
            None => Some(Value::File(to)),
            Some(inner) if to != file || inner != name => self.of_file(to, &inner, depth + 1),
            Some(_) => None,
        }
    }

    /// The first value of a name.
    pub(super) fn name(&self, name: &str, scope: Id, depth: usize) -> Option<Value<'r>> {
        if self.is_deep(depth) {
            return None;
        }
        if matches!(name, "self" | "cls")
            && let Some(class) = self.own_class(scope)
        {
            return Some(Value::Object(class));
        }
        let found = self.binds(name, scope);
        let is_known = |own: &&Value<'r>| {
            !matches!(
                own,
                Value::Bound(Bound {
                    value: None | Some(Ex::Hole),
                    of: None,
                    ..
                })
            )
        };
        let first = found.iter().find(is_known).or(found.first()).cloned();
        first.or_else(|| self.of_file(scope.file, name, depth + 1))
    }

    /// The same as `name`, and the answer is kept. An answer from far down can
    /// miss a part: it is not kept. The same is true inside a search for what a
    /// function gives.
    fn kept_name(&self, name: &'r str, scope: Id, depth: usize) -> Option<Value<'r>> {
        if let Some(known) = self.names.borrow().get(&(scope, name)) {
            return known.clone();
        }
        let found = self.name(name, scope, depth);
        if depth < STEPS / 4 && self.gives.is_idle() {
            let mut names = self.names.borrow_mut();
            names.insert((scope, name), found.clone());
        }
        found
    }

    /// The class of the method that this code is in.
    fn own_class(&self, scope: Id) -> Option<Id> {
        let mut at = scope.at;
        while at != 0 {
            let own = &self.outlines[scope.file].functions[at];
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

    /// What an expression names.
    pub(super) fn value(&self, ex: &'r Ex, scope: Id, depth: usize) -> Option<Value<'r>> {
        if self.is_deep(depth) {
            return None;
        }
        match ex {
            Ex::Name(name) => self.kept_name(name, scope, depth + 1),
            Ex::Field(on, name) => {
                let on = self.value(on, scope, depth + 1)?;
                self.member(&on, name, depth + 1)
            }
            Ex::Call(call) => match self.value(&call.callee, scope, depth + 1)? {
                Value::Class(id) => Some(Value::Object(id)),
                Value::Function(id) => Some(Value::Result(id)),
                Value::Lib(name) => Some(Value::Made(name, call, scope)),
                _ => None,
            },
            Ex::Either(all) => all.iter().find_map(|own| self.value(own, scope, depth + 1)),
            _ => None,
        }
    }
}
