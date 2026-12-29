//! The member of a value: `store.save`, `self.db.write`.

use super::{Bound, Code, Id, STEPS, Value};
use crate::request::outline::Bind;

impl<'r> Code<'r> {
    pub(super) fn member(&self, on: &Value<'r>, name: &str, depth: usize) -> Option<Value<'r>> {
        if depth > STEPS {
            return None;
        }
        match on {
            Value::File(file) => self.of_file(*file, name, depth + 1),
            Value::Lib(own) => Some(Value::Lib(format!("{own}.{name}"))),
            Value::Class(class) => self.of_class(*class, name, depth + 1),
            _ => {
                let class = self.object(on, depth + 1)?;
                let found = self.of_class(class, name, depth + 1)?;
                // `board.db` of a property is what the property gives.
                match found {
                    Value::Function(id) if self.is_property(id) => Some(Value::Result(id)),
                    found => Some(found),
                }
            }
        }
    }

    pub(in crate::request) fn is_property(&self, id: Id) -> bool {
        let own = &self.function(id).decorators;
        own.iter()
            .any(|own| matches!(own.last(), "property" | "cached_property"))
    }

    /// A method or a field of a class, also of its bases.
    pub(in crate::request) fn of_class(
        &self,
        class: Id,
        name: &str,
        depth: usize,
    ) -> Option<Value<'r>> {
        if depth > STEPS {
            return None;
        }
        let own = self.class(class);
        let around = Id {
            file: class.file,
            at: own.around,
        };
        let field = own.fields.iter().rev().find(|own| own.0 == name);
        // `db: Database` in the body says the type, and `__init__` the value.
        let set = own.sets.iter().find(|own| own.0 == name);
        if let Some((_, Bind::Value(value, of))) = field
            && (of.is_some() || set.is_none())
        {
            return Some(Value::Bound(Bound {
                value: value.as_ref(),
                of: of.as_ref(),
                scope: around,
                each: false,
            }));
        }
        if let Some((_, bind)) = field.filter(|_| set.is_none()) {
            return self.bound(bind, around, depth + 1);
        }
        if let Some((_, method, bind)) = set {
            let scope = Id {
                file: class.file,
                at: *method,
            };
            return self.bound(bind, scope, depth + 1);
        }
        own.bases
            .iter()
            .find_map(|base| match self.value(base, around, depth + 1)? {
                Value::Class(next) if next != class => self.of_class(next, name, depth + 1),
                _ => None,
            })
    }
}
