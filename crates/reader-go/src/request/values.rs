//! What each step of a function is, by the types that the code writes
//! (33e, "How the reader works").

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::handlers::Answer;
use super::index::{Import, Index, Item, Member, Ty};
use super::outline::{At, Call, Step, TypeKind};
use super::words;

mod interfaces;

/// The deepest value that the reader follows.
const DEEPEST: usize = 200;

/// What a step is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Value {
    Unknown,
    Of(Ty),
    /// The name of a type: a call of it changes the type of a value.
    TypeName(Ty),
    Function(usize),
    /// A function literal of a function.
    Closure(usize, u32),
    /// A method of an interface of the repository.
    Interface(usize, Rc<str>),
    Package(usize),
    Lib(Rc<str>),
    /// A function or a variable of a library.
    LibItem(Rc<str>, Rc<str>),
    /// A method of a type of a library.
    LibMethod(Ty, Rc<str>),
}

/// What the reader found for each step of each function.
type Known<T> = RefCell<HashMap<(usize, At), T>>;

pub(super) struct Values<'i, 'a> {
    pub index: &'i Index<'a>,
    known: Known<Value>,
    depth: Cell<usize>,
    /// The texts and the handlers that are known.
    pub(super) texts: Known<Option<Rc<str>>>,
    pub(super) answers: Known<Option<Answer>>,
    /// The method names of each type of the repository.
    sets: OnceCell<Vec<HashSet<&'a str>>>,
    makers: RefCell<HashMap<usize, Rc<Vec<usize>>>>,
}

impl<'i, 'a> Values<'i, 'a> {
    pub(super) fn new(index: &'i Index<'a>) -> Self {
        Values {
            index,
            known: RefCell::default(),
            depth: Cell::new(0),
            texts: RefCell::default(),
            answers: RefCell::default(),
            sets: OnceCell::new(),
            makers: RefCell::default(),
        }
    }

    /// The value of a step of a function.
    pub(super) fn value(&self, function: usize, at: At) -> Value {
        if let Some(own) = self.known.borrow().get(&(function, at)) {
            return own.clone();
        }
        if self.depth.get() > DEEPEST {
            return Value::Unknown;
        }
        // A value that needs itself is not known.
        let key = (function, at);
        self.known.borrow_mut().insert(key, Value::Unknown);
        self.depth.set(self.depth.get() + 1);
        let value = self.read(function, at);
        self.depth.set(self.depth.get() - 1);
        self.known.borrow_mut().insert(key, value.clone());
        value
    }

    /// The type of the value of a step.
    pub(super) fn ty(&self, function: usize, at: At) -> Option<Ty> {
        match self.value(function, at) {
            Value::Of(ty) => Some(ty),
            _ => None,
        }
    }

    fn read(&self, function: usize, at: At) -> Value {
        let index = self.index;
        let file = index.functions[function].file;
        let of = |ty: Option<Ty>| ty.map_or(Value::Unknown, Value::Of);
        let Some(step) = index.step(function, at) else {
            return Value::Unknown;
        };
        match step {
            Step::Typed(ty) | Step::Parameter(_, _, ty) | Step::Make(ty, _) => {
                of(index.ty(ty, file))
            }
            Step::Variable(values) => values
                .iter()
                .map(|own| self.value(function, *own))
                .find(|own| *own != Value::Unknown)
                .unwrap_or(Value::Unknown),
            Step::Name(name) => match index.item(index.files[file].package, name) {
                Some(item) => self.item(item),
                None => match index.import(file, name) {
                    Some(Import::Own(package)) => Value::Package(*package),
                    Some(Import::Lib(path)) => Value::Lib(path.clone()),
                    None => Value::Unknown,
                },
            },
            Step::Select(on, name) => match self.value(function, *on) {
                Value::Package(package) => index
                    .item(package, name)
                    .map_or(Value::Unknown, |item| self.item(item)),
                Value::Lib(path) => Value::LibItem(path, name.as_str().into()),
                Value::LibItem(path, own) => match words::variable(&path, &own) {
                    Some(ty) => Value::LibMethod(Ty::Lib(path, ty.into()), name.as_str().into()),
                    None => Value::Unknown,
                },
                Value::Of(ty) | Value::TypeName(ty) => match index.member(&ty, name) {
                    Some(Member::Method(method)) => Value::Function(method),
                    Some(Member::Interface(ty)) => Value::Interface(ty, name.as_str().into()),
                    Some(Member::Field(_, ty)) => of(ty),
                    Some(Member::Lib(ty)) => Value::LibMethod(ty, name.as_str().into()),
                    None => Value::Unknown,
                },
                _ => Value::Unknown,
            },
            Step::Call(call) => of(self.result(function, call, 0)),
            Step::Result(call, number) => match index.step(function, *call) {
                Some(Step::Call(call)) => of(self.result(function, call, *number as usize)),
                _ => Value::Unknown,
            },
            Step::Element(on, _) => match self.value(function, *on) {
                Value::Of(ty) => of(index.element(&ty)),
                // `f[T]`, a function with its types.
                own @ (Value::Function(_) | Value::TypeName(_)) => own,
                _ => Value::Unknown,
            },
            Step::Closure(number) => Value::Closure(function, *number),
            Step::Text(..) | Step::Sum(..) | Step::Set(..) => Value::Unknown,
        }
    }

    fn item(&self, item: Item) -> Value {
        match item {
            Item::Function(own) => Value::Function(own),
            Item::Type(ty) => Value::TypeName(Ty::Own(ty)),
            Item::Global(function, at) => self.value(function, at),
        }
    }

    /// The type of one result of a call.
    fn result(&self, function: usize, call: &Call, number: usize) -> Option<Ty> {
        let index = self.index;
        match self.value(function, call.callee) {
            Value::Function(own) => {
                let source = &index.functions[own];
                index.ty(source.item.results.get(number)?, source.file)
            }
            Value::Closure(own, closure) => {
                let source = &index.functions[own];
                let closure = source.item.closures.get(closure as usize)?;
                index.ty(closure.results.get(number)?, source.file)
            }
            Value::Interface(ty, name) => index.interface_result(ty, &name, number),
            Value::TypeName(ty) => Some(ty),
            Value::Of(Ty::Function(results)) => results.get(number)?.clone(),
            Value::Of(Ty::Own(ty)) => {
                let source = &index.types[ty];
                match &source.item.kind {
                    TypeKind::Of(text, _) => match index.ty(text, source.file)? {
                        Ty::Function(results) => results.get(number)?.clone(),
                        _ => None,
                    },
                    _ => None,
                }
            }
            Value::LibItem(path, name) if number == 0 => {
                let name = words::made_by(&path, &name)?;
                Some(Ty::Lib(path, name.into()))
            }
            Value::LibMethod(Ty::Lib(path, ty), name) if number == 0 => {
                let name = words::given_by(&path, &ty, &name)?;
                Some(Ty::Lib(path, name.into()))
            }
            _ => None,
        }
    }
}
