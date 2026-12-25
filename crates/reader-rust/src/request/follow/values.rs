//! The value of each step of a function (33d, "How a call is followed"),
//! and what the function reaches with it: other functions, tables and
//! templates.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use ikarita_model::{HOLE, Place, TableAccess};

use super::index::Index;
use super::names::{Def, Space};
use crate::request::outline::{Names, Step, Text, TextPart, TypeKind, TypeText};
use crate::request::sql::Schema;
use crate::request::words::is_holder;

mod queries;
mod run;

pub(crate) use queries::Libraries;
use queries::is_text;
use run::Run;

/// How many aliases and constants one name can pass.
const DEEP: usize = 16;

/// What the reader knows of a value.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Value {
    #[default]
    Unknown,
    /// A value of this type of the repository.
    Type(usize),
    Tuple(Rc<[Value]>),
    Function(usize),
}

/// A use of a table: `None` for a text whose table is not fixed.
pub(crate) type TableUse = (Option<(String, TableAccess)>, Place);

/// What one function reaches.
#[derive(Debug, Default)]
pub(crate) struct Reached {
    /// The functions; false for one of more than one implementation.
    pub functions: BTreeMap<usize, bool>,
    /// The tables; false for a name that no `CREATE TABLE` has.
    pub tables: BTreeMap<TableUse, bool>,
    /// The types with a template.
    pub templates: BTreeSet<usize>,
    /// The files with the SQL that it runs.
    pub queries: BTreeSet<String>,
    /// The queries whose text the code does not say.
    pub open: BTreeSet<Place>,
    /// The parameter with the text of a query of the function.
    pub text_parameter: Option<usize>,
}

/// The values and what the function reaches.
pub(crate) type Followed = Rc<(Vec<Value>, Reached)>;

/// The reader of the SQL files that the code names.
pub(crate) type ReadSql<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Follows the functions of an index.
pub(crate) struct Follower<'a> {
    pub index: &'a Index<'a>,
    /// The tables of the repository: they are read when the first SQL text
    /// asks for them.
    schema: &'a dyn Fn() -> &'a Schema,
    read: ReadSql<'a>,
    /// The folder of each crate.
    folders: Vec<&'a str>,
    /// What asks a database, for each crate.
    libraries: Vec<Libraries>,
    /// The functions that wait for the answer of another one.
    waits: RefCell<BTreeSet<usize>>,
    done: RefCell<Vec<Option<Followed>>>,
}

impl<'a> Follower<'a> {
    pub(crate) fn new(
        index: &'a Index<'a>,
        schema: &'a dyn Fn() -> &'a Schema,
        (folders, libraries): (Vec<&'a str>, Vec<Libraries>),
        read: ReadSql<'a>,
    ) -> Self {
        Follower {
            index,
            schema,
            read,
            folders,
            libraries,
            waits: RefCell::default(),
            done: RefCell::new(vec![None; index.functions.len()]),
        }
    }

    /// Follows one function, one time.
    pub(crate) fn follow(&self, function: usize) -> Followed {
        if let Some(Some(done)) = self.done.borrow().get(function) {
            return Rc::clone(done);
        }
        let source = &self.index.functions[function];
        let mut run = Run {
            follower: self,
            module: source.module,
            file: source.file,
            line: source.item.lines.map_or(1, |(first, _)| first),
            steps: &source.item.steps,
            parameters: &source.item.parameters,
            values: Vec::with_capacity(source.item.steps.len()),
            reached: Reached::default(),
        };
        for step in &source.item.steps {
            let value = run.step(step);
            run.values.push(value);
        }
        let done = Rc::new((run.values, run.reached));
        self.done.borrow_mut()[function] = Some(Rc::clone(&done));
        done
    }

    /// The parameter of a function that gets the text of a query. Only a
    /// function with a text as a parameter is followed for it.
    pub(crate) fn text_parameter(&self, function: usize) -> Option<usize> {
        let item = self.index.functions[function].item;
        let typed = item.parameters.iter().flatten();
        let mut typed = typed.filter_map(|at| item.steps.get(*at as usize));
        if !typed.any(|own| matches!(own, Step::Typed(ty) if is_text(ty))) {
            return None;
        }
        // A function that calls itself has no other answer.
        let first = self.waits.borrow().len() < DEEP && self.waits.borrow_mut().insert(function);
        if !first {
            return None;
        }
        let found = self.follow(function).1.text_parameter;
        self.waits.borrow_mut().remove(&function);
        found
    }

    /// The value of a written type in the code of a module.
    pub(crate) fn typed(&self, ty: &TypeText, module: usize) -> Value {
        self.typed_in(ty, module, DEEP)
    }

    fn typed_in(&self, ty: &TypeText, module: usize, deep: usize) -> Value {
        let Some(deep) = deep.checked_sub(1) else {
            return Value::Unknown;
        };
        match ty {
            TypeText::Unknown => Value::Unknown,
            TypeText::Tuple(places) => {
                let places = places.iter().map(|ty| self.typed_in(ty, module, deep));
                Value::Tuple(places.collect())
            }
            TypeText::Path(names, args) => {
                if let Some(Def::Type(own)) = self.index.resolve(module, names, Space::Type) {
                    let source = &self.index.types[own];
                    let TypeKind::Alias(alias) = &source.item.kind else {
                        return Value::Type(own);
                    };
                    let value = self.typed_in(alias, source.module, deep);
                    // `type Reply<T> = Result<T, Error>;`.
                    return match (value, args.first()) {
                        (Value::Unknown, Some(arg)) => self.typed_in(arg, module, deep),
                        (value, _) => value,
                    };
                }
                let last = names.last().map(String::as_str).unwrap_or_default();
                let inner = if last == "Result" {
                    args.first()
                } else if is_holder(last) {
                    args.last()
                } else {
                    None
                };
                inner.map_or(Value::Unknown, |arg| self.typed_in(arg, module, deep))
            }
        }
    }

    /// The functions of a method of a type; not sure for a trait with more
    /// than one implementation.
    pub(crate) fn methods(&self, ty: usize, name: &str) -> (Vec<usize>, bool) {
        let index = self.index;
        let written = |ty: usize| index.written.get(&(ty, name)).copied();
        if index.is_trait(ty) {
            let own = index.implemented.get(&(ty, name)).cloned();
            let own = own.unwrap_or_else(|| written(ty).into_iter().collect());
            let sure = own.len() <= 1;
            return (own, sure);
        }
        if let Some(own) = index.methods.get(&(ty, name)) {
            // A method of the type itself comes before one of a trait.
            let plain = |own: &&usize| index.functions[**own].item.of_trait.is_none();
            let plain: Vec<usize> = own.iter().filter(plain).copied().collect();
            let own = if plain.is_empty() { own.clone() } else { plain };
            return (own, true);
        }
        let traits = index.traits.get(&ty).into_iter().flatten();
        let own = traits.filter_map(|ty| written(*ty)).take(1).collect();
        (own, true)
    }

    /// The text with the texts of its constants; `HOLE` for each part that
    /// is not fixed.
    pub(crate) fn fixed(&self, text: &Text, module: usize) -> String {
        self.fixed_in(text, module, DEEP)
    }

    fn fixed_in(&self, text: &Text, module: usize, deep: usize) -> String {
        let mut fixed = String::new();
        for part in text {
            match part {
                TextPart::Fixed(part) => fixed.push_str(part),
                TextPart::Hole => fixed.push(HOLE),
                TextPart::Named(names) => {
                    let constant = self.constant(names, module);
                    match constant.zip(deep.checked_sub(1)) {
                        // A text cannot grow without end.
                        Some((constant, deep)) if fixed.len() < 1 << 16 => {
                            let source = &self.index.constants[constant];
                            fixed.push_str(&self.fixed_in(&source.item.text, source.module, deep));
                        }
                        _ => fixed.push(HOLE),
                    }
                }
            }
        }
        fixed
    }

    /// The constant that a path names.
    fn constant(&self, names: &Names, module: usize) -> Option<usize> {
        match self.index.resolve(module, names, Space::Value)? {
            Def::Constant(own) => Some(own),
            Def::Member(ty, name) => self.index.own_constants.get(&(ty, name.as_str())).copied(),
            _ => None,
        }
    }
}
