//! The class of an object, from a written type, a call or `__init__`.

use super::{Bound, Code, Id, Value};
use crate::request::outline::Ex;

/// A type of the code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::request) enum Type {
    Class(Id),
    Lib(String),
}

/// The types whose first argument is the type of the value.
const AROUND: [&str; 9] = [
    "Annotated",
    "Optional",
    "AsyncIterator",
    "AsyncGenerator",
    "Generator",
    "Iterator",
    "Awaitable",
    "Final",
    "ClassVar",
];

/// `"Board | None"`: the first name of a type in a text.
fn of_text(text: &str) -> Option<Ex> {
    let first = text.split('|').next()?.trim();
    let is_name = |c: char| c.is_alphanumeric() || c == '_' || c == '.';
    if first.is_empty() || !first.chars().all(is_name) {
        return None;
    }
    let mut names = first.split('.');
    let start = Ex::Name(names.next()?.to_owned());
    Some(names.fold(start, |on, name| Ex::Field(Box::new(on), name.to_owned())))
}

impl<'r> Code<'r> {
    /// The type that an expression writes.
    pub(in crate::request) fn type_of(&self, ex: &Ex, scope: Id, depth: usize) -> Option<Type> {
        if self.is_deep(depth) {
            return None;
        }
        match ex {
            Ex::Text(text, _) => {
                let own = of_text(text)?;
                self.type_of(&own, scope, depth + 1)
            }
            Ex::Either(all) => all
                .iter()
                .find_map(|own| self.type_of(own, scope, depth + 1)),
            Ex::Index(on, args) => {
                let first = args.first().filter(|_| AROUND.contains(&on.last()))?;
                let first = match first {
                    Ex::List(all) => all.first()?,
                    own => own,
                };
                self.type_of(first, scope, depth + 1)
            }
            Ex::Name(name) => {
                let own = self.name(name, scope, depth + 1)?;
                self.type_of_value(&own, depth + 1)
            }
            Ex::Field(on, name) => {
                let on = match self.type_of(on, scope, depth + 1) {
                    Some(Type::Class(id)) => Value::Class(id),
                    Some(Type::Lib(name)) => Value::Lib(name),
                    None => match &**on {
                        Ex::Name(name) => self.name(name, scope, depth + 1)?,
                        _ => return None,
                    },
                };
                let own = self.member(&on, name, depth + 1)?;
                self.type_of_value(&own, depth + 1)
            }
            _ => None,
        }
    }

    fn type_of_value(&self, own: &Value<'r>, depth: usize) -> Option<Type> {
        match own {
            Value::Class(id) => Some(Type::Class(*id)),
            Value::Lib(name) => Some(Type::Lib(name.clone())),
            // `SessionDep = Annotated[Session, Depends(get_db)]`.
            Value::Bound(own) => self.type_of(own.value?, own.scope, depth + 1),
            _ => None,
        }
    }

    /// The class of the repository whose object a value is.
    pub(in crate::request) fn object(&self, own: &Value<'r>, depth: usize) -> Option<Id> {
        if self.is_deep(depth) {
            return None;
        }
        let of = |ex: Option<&Ex>, scope: Id| match self.type_of(ex?, scope, depth + 1)? {
            Type::Class(id) => Some(id),
            Type::Lib(_) => None,
        };
        match own {
            Value::Object(id) => Some(*id),
            Value::Parameter(function, place) => {
                let own = &self.function(*function).parameters[*place];
                of(own.of.as_ref(), *function).or_else(|| {
                    // `store=Depends(get_store)`: what the function gives.
                    let given = super::super::depends::given(own.value.as_ref()?)?;
                    let given = self.value(given?, *function, depth + 1)?;
                    self.called(&given, depth + 1)
                })
            }
            Value::Bound(Bound {
                value,
                of: written,
                scope,
                each: false,
            }) => of(*written, *scope).or_else(|| {
                let own = self.value((*value)?, *scope, depth + 1)?;
                self.object(&own, depth + 1)
            }),
            Value::Result(id) => self.called(&Value::Function(*id), depth + 1),
            _ => None,
        }
    }

    /// The class of the object that a call of this value gives.
    fn called(&self, own: &Value<'r>, depth: usize) -> Option<Id> {
        match own {
            Value::Class(id) => Some(*id),
            Value::Function(id) => {
                let own = self.function(*id);
                let written = own.gives_type.as_ref();
                let written = written.and_then(|ex| self.type_of(ex, *id, depth + 1));
                match written {
                    Some(Type::Class(id)) => Some(id),
                    Some(Type::Lib(_)) => None,
                    // Two functions can give what the other one gives.
                    None => self.gives.get(*id, || {
                        own.gives.iter().find_map(|ex| {
                            let own = self.value(ex, *id, depth + 1)?;
                            self.object(&own, depth + 1)
                        })
                    }),
                }
            }
            _ => None,
        }
    }
}
