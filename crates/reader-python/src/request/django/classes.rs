//! The classes of the code with the ones above them: which one has a method,
//! and which class an object of a base can have (33m).

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use super::super::code::{Bound, Code, Fast, Id, Value};
use super::super::outline::{Bind, Ex};

/// The most classes above a class.
const DEEPEST: usize = 60;

/// A class with the ones above it.
#[derive(Debug, Default)]
pub(super) struct Line {
    /// The classes of the repository, in the order of the search.
    pub own: Vec<Id>,
    /// The full names of the bases outside it.
    pub outside: Vec<String>,
}

impl Line {
    /// The last name of a base outside the repository.
    pub(super) fn ends(&self, all: &[&str]) -> bool {
        let mut names = self.outside.iter();
        names.any(|own| all.iter().any(|end| own.ends_with(end)))
    }
}

/// The class of an object, and the model of a manager or of its queryset.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(in crate::request) struct Own {
    pub class: Id,
    pub model: Option<usize>,
    /// The action of a view, when its code asks for it.
    pub act: Option<usize>,
}

impl Own {
    pub(super) fn of(class: Id) -> Self {
        Own {
            class,
            model: None,
            act: None,
        }
    }
}

/// The classes of the code.
#[derive(Debug, Default)]
pub(super) struct Classes {
    lines: RefCell<Fast<Id, Rc<Line>>>,
    /// The classes below each class.
    below: Fast<Id, BTreeSet<Id>>,
}

/// The function around a class.
pub(super) fn around(code: &Code<'_>, class: Id) -> Id {
    Id {
        file: class.file,
        at: code.class(class).around,
    }
}

/// The class that an expression names, also through a name of the code.
pub(super) fn class_of<'r>(code: &Code<'r>, ex: &'r Ex, scope: Id, depth: usize) -> Option<Id> {
    match ex {
        // `models.Manager.from_queryset(Rows)`: the methods of `Rows`.
        Ex::Call(call) if call.callee.last() == "from_queryset" => {
            return class_of(code, call.args.first()?, scope, depth + 1);
        }
        // `Generic[Model]`.
        Ex::Index(on, _) => return class_of(code, on, scope, depth + 1),
        _ => {}
    }
    match code.value(ex, scope, 0)? {
        Value::Class(id) => Some(id),
        Value::Bound(Bound {
            value: Some(own),
            scope,
            each: false,
            ..
        }) if depth < 4 => class_of(code, own, scope, depth + 1),
        _ => None,
    }
}

impl Classes {
    pub(super) fn new(code: &Code<'_>) -> Self {
        let mut found = Classes::default();
        for (file, outline) in code.outlines.iter().enumerate() {
            for at in 0..outline.classes.len() {
                let class = Id { file, at };
                for above in &found.line(code, class).own[1..] {
                    found.below.entry(*above).or_default().insert(class);
                }
            }
        }
        found
    }

    pub(super) fn line<'r>(&self, code: &Code<'r>, class: Id) -> Rc<Line> {
        if let Some(own) = self.lines.borrow().get(&class) {
            return Rc::clone(own);
        }
        let first = Rc::new(Line {
            own: vec![class],
            outside: Vec::new(),
        });
        // A class that is above itself.
        self.lines.borrow_mut().insert(class, first);
        let scope = around(code, class);
        let mut found = Line {
            own: vec![class],
            outside: Vec::new(),
        };
        for base in &code.class(class).bases {
            match class_of(code, base, scope, 0) {
                Some(next) if next != class => {
                    let next = self.line(code, next);
                    if found.own.len() + next.own.len() > DEEPEST {
                        continue;
                    }
                    // A class that two bases have comes after both.
                    found
                        .own
                        .retain(|own| !next.own.contains(own) || *own == class);
                    found
                        .own
                        .extend(next.own.iter().filter(|own| **own != class));
                    found.outside.extend(next.outside.iter().cloned());
                }
                _ => found.outside.extend(outside(code, base, scope, 0)),
            }
        }
        let found = Rc::new(found);
        self.lines.borrow_mut().insert(class, Rc::clone(&found));
        found
    }

    pub(super) fn below(&self, class: Id) -> impl Iterator<Item = Id> {
        self.below.get(&class).into_iter().flatten().copied()
    }

    /// A field or a method of a class, and the class that has it.
    pub(super) fn field<'r>(
        &self,
        code: &Code<'r>,
        class: Id,
        name: &str,
    ) -> Option<(&'r Bind, Id)> {
        let line = self.line(code, class);
        line.own.iter().find_map(|own| {
            let mut fields = code.class(*own).fields.iter().rev();
            fields
                .find(|field| field.0 == name)
                .map(|field| (&field.1, *own))
        })
    }

    pub(super) fn method<'r>(&self, code: &Code<'r>, class: Id, name: &str) -> Option<Id> {
        match self.field(code, class, name)? {
            (Bind::Function(at), own) => Some(Id {
                file: own.file,
                at: *at,
            }),
            _ => None,
        }
    }

    /// The method that `super()` gives in a method of `inner`, for an object of
    /// `class`.
    pub(super) fn above<'r>(
        &self,
        code: &Code<'r>,
        class: Id,
        inner: Id,
        name: &str,
    ) -> Option<Id> {
        let line = self.line(code, class);
        let at = line.own.iter().position(|own| *own == inner)?;
        line.own[at + 1..].iter().find_map(|own| {
            let mut fields = code.class(*own).fields.iter().rev();
            match fields.find(|field| field.0 == name)? {
                (_, Bind::Function(at)) => Some(Id {
                    file: own.file,
                    at: *at,
                }),
                _ => None,
            }
        })
    }
}

/// The full names of a base that is not in the repository.
fn outside<'r>(code: &Code<'r>, ex: &'r Ex, scope: Id, depth: usize) -> Vec<String> {
    match ex {
        Ex::Call(call) if call.callee.last() == "from_queryset" => {
            // `models.Manager.from_queryset(…)` is a manager.
            return match &call.callee {
                Ex::Field(on, _) => outside(code, on, scope, depth + 1),
                _ => Vec::new(),
            };
        }
        Ex::Index(on, _) => return outside(code, on, scope, depth + 1),
        _ => {}
    }
    match code.value(ex, scope, 0) {
        Some(Value::Lib(full)) => vec![full],
        Some(Value::Made(full, ..)) => vec![full],
        Some(Value::Bound(Bound {
            value: Some(own),
            scope,
            each: false,
            ..
        })) if depth < 4 => outside(code, own, scope, depth + 1),
        _ => Vec::new(),
    }
}
