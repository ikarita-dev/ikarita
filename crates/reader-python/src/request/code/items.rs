//! The items of a list, of a dictionary and of their rows: `for name, run in
//! STEPS`, `HANDLERS[kind]`.

use std::collections::HashSet;
use std::rc::Rc;

use super::{Bound, Code, Id, Value};
use crate::request::outline::Ex;

/// Expressions, each with the function of its code.
pub(super) type Items<'r> = Vec<(&'r Ex, Id)>;

/// The deepest value that the search goes through: it keeps the stack of the
/// thread small. A circle ends at `Once`.
const DEEPEST: usize = 1000;

/// The place of an item that the outline wrote: `value[at]`.
fn place(keys: &[Ex]) -> Option<usize> {
    let is_item = !keys.is_empty() && keys.iter().all(|own| *own == Ex::Hole);
    is_item.then(|| keys.len() - 1)
}

impl<'r> Code<'r> {
    /// Each expression that a value can be, with the function of its code: an
    /// item of a list gives each one of the list.
    pub(in crate::request) fn items(&self, ex: &'r Ex, scope: Id) -> Rc<Items<'r>> {
        self.items_in(ex, scope, 0)
    }

    /// Each value one time: `rows = rows[1:]` gives no item that the other
    /// values of `rows` do not give. Without it, a name with many such lines
    /// needs seconds.
    fn items_in(&self, ex: &'r Ex, scope: Id, depth: usize) -> Rc<Items<'r>> {
        let key = (std::ptr::from_ref(ex) as usize, scope);
        let found = self.items.get(key, || {
            if depth > DEEPEST {
                self.items.stop();
                return None;
            }
            let mut found = Vec::new();
            self.items_of(ex, scope, depth + 1, &mut found);
            let mut seen = HashSet::new();
            found.retain(|(ex, scope)| seen.insert((std::ptr::from_ref(*ex), *scope)));
            Some(Rc::new(found))
        });
        found.unwrap_or_default()
    }

    fn items_of(&self, ex: &'r Ex, scope: Id, depth: usize, found: &mut Items<'r>) {
        let deep = |ex: &'r Ex, scope: Id| self.items_in(ex, scope, depth);
        match ex {
            Ex::Index(on, keys) => {
                let at = place(keys);
                for (list, scope) in deep(on, scope).iter() {
                    let Ex::List(all) = list else {
                        continue;
                    };
                    let own = match at {
                        Some(at) => all.get(at..=at).unwrap_or_default(),
                        None => all.as_slice(),
                    };
                    for ex in own {
                        found.extend(deep(ex, *scope).iter());
                    }
                }
            }
            Ex::Name(_) | Ex::Field(..) => {
                let values = match ex {
                    Ex::Name(name) => self.all_of(name, scope),
                    _ => self.value(ex, scope, 0).into_iter().collect(),
                };
                let before = found.len();
                for value in values {
                    if let Value::Bound(Bound {
                        value: Some(ex),
                        scope,
                        each,
                        ..
                    }) = value
                    {
                        for (own, scope) in deep(ex, scope).iter() {
                            match own {
                                Ex::List(all) if each => {
                                    found.extend(all.iter().map(|own| (own, *scope)));
                                }
                                own if !each => found.push((own, *scope)),
                                _ => {}
                            }
                        }
                    }
                }
                if found.len() == before {
                    found.push((ex, scope));
                }
            }
            Ex::Either(all) => {
                for ex in all {
                    found.extend(deep(ex, scope).iter());
                }
            }
            ex => found.push((ex, scope)),
        }
    }

    /// Each value of a name: of the function, else of the file.
    pub(in crate::request) fn all_of(&self, name: &str, scope: Id) -> Vec<Value<'r>> {
        let all = self.binds(name, scope);
        match all.is_empty() {
            true => self.name(name, scope, 0).into_iter().collect(),
            false => all,
        }
    }
}
