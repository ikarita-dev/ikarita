//! The items of a list, of a dictionary and of their rows: `for name, run in
//! STEPS`, `HANDLERS[kind]`.

use super::{Bound, Code, Id, Value};
use crate::request::outline::Ex;

/// The deepest value that the search goes through.
const DEEPEST: usize = 8;

/// The place of an item that the outline wrote: `value[at]`.
fn place(keys: &[Ex]) -> Option<usize> {
    let is_item = !keys.is_empty() && keys.iter().all(|own| *own == Ex::Hole);
    is_item.then(|| keys.len() - 1)
}

impl<'r> Code<'r> {
    /// Each expression that a value can be, with the function of its code: an
    /// item of a list gives each one of the list.
    pub(in crate::request) fn items(&self, ex: &'r Ex, scope: Id) -> Vec<(&'r Ex, Id)> {
        let mut found = Vec::new();
        self.items_in(ex, scope, &mut Vec::new(), &mut found);
        found
    }

    /// `way` is the values that the search is in: `rows = rows[1:]` gives no
    /// item that the other values of `rows` do not give. Without it, a name with
    /// many such lines needs seconds.
    fn items_in(
        &self,
        ex: &'r Ex,
        scope: Id,
        way: &mut Vec<(&'r Ex, Id)>,
        found: &mut Vec<(&'r Ex, Id)>,
    ) {
        if way.len() > DEEPEST || way.contains(&(ex, scope)) {
            return;
        }
        way.push((ex, scope));
        self.items_of(ex, scope, way, found);
        way.pop();
    }

    fn items_of(
        &self,
        ex: &'r Ex,
        scope: Id,
        way: &mut Vec<(&'r Ex, Id)>,
        found: &mut Vec<(&'r Ex, Id)>,
    ) {
        let mut deep = |ex: &'r Ex, scope: Id| {
            let mut all = Vec::new();
            self.items_in(ex, scope, way, &mut all);
            all
        };
        match ex {
            Ex::Index(on, keys) => {
                let at = place(keys);
                for (list, scope) in deep(on, scope) {
                    let Ex::List(all) = list else {
                        continue;
                    };
                    let own = match at {
                        Some(at) => all.get(at..=at).unwrap_or_default(),
                        None => all.as_slice(),
                    };
                    found.extend(own.iter().flat_map(|ex| deep(ex, scope)));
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
                        for (own, scope) in deep(ex, scope) {
                            match own {
                                Ex::List(all) if each => {
                                    found.extend(all.iter().map(|own| (own, scope)));
                                }
                                own if !each => found.push((own, scope)),
                                _ => {}
                            }
                        }
                    }
                }
                if found.len() == before {
                    found.push((ex, scope));
                }
            }
            Ex::Either(all) => found.extend(all.iter().flat_map(|ex| deep(ex, scope))),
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
