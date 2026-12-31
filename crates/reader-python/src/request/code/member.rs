//! The member of a value: `store.save`, `self.db.write`.

use std::rc::Rc;

use super::{Bound, Code, Id, Value};
use crate::request::outline::Bind;

impl<'r> Code<'r> {
    pub(super) fn member(&self, on: &Value<'r>, name: &str, depth: usize) -> Option<Value<'r>> {
        if self.is_deep(depth) {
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
        if self.is_deep(depth) {
            return None;
        }
        let line = self.line(class);
        line.iter()
            .find_map(|class| self.own_member(*class, name, depth))
    }

    /// A class and its bases, each one time: in a file that is not right,
    /// two classes can be the base of each other.
    fn line(&self, class: Id) -> Rc<Vec<Id>> {
        if let Some(known) = self.lines.borrow().get(&class) {
            return Rc::clone(known);
        }
        // A base that needs this class to be known is not known.
        let only = Rc::new(vec![class]);
        self.lines.borrow_mut().insert(class, only);
        let mut line = Vec::new();
        let mut front = vec![class];
        while let Some(class) = front.pop() {
            if line.contains(&class) {
                continue;
            }
            line.push(class);
            let own = self.class(class);
            let around = Id {
                file: class.file,
                at: own.around,
            };
            let bases = own.bases.iter().rev();
            front.extend(bases.filter_map(|base| match self.value(base, around, 0)? {
                Value::Class(next) => Some(next),
                _ => None,
            }));
        }
        let line = Rc::new(line);
        self.lines.borrow_mut().insert(class, Rc::clone(&line));
        line
    }

    fn own_member(&self, class: Id, name: &str, depth: usize) -> Option<Value<'r>> {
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
        let (_, method, bind) = set?;
        let scope = Id {
            file: class.file,
            at: *method,
        };
        self.bound(bind, scope, depth + 1)
    }
}
