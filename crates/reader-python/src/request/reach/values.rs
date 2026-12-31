//! The functions that a value runs, and the ones that `Depends(…)` gives
//! (33k).

use std::collections::{BTreeSet, HashSet, VecDeque};

use super::super::code::{Bound, Id, Value};
use super::super::depends;
use super::super::outline::Ex;
use super::{Own, Reach};

impl<'r> Reach<'_, 'r> {
    pub(super) fn method(&self, class: Id, name: &str) -> Option<Id> {
        match self.code.of_class(class, name, 0)? {
            Value::Function(id) => Some(id),
            _ => None,
        }
    }

    /// The functions that a value runs: the one of a call, or one that a call
    /// gives to another function (D1141).
    pub(super) fn runs(&self, ex: &'r Ex, scope: Id, is_called: bool, own: &mut BTreeSet<Id>) {
        // Each value one time: two names can stand for each other.
        let mut seen = HashSet::new();
        let mut front = VecDeque::from([(ex, scope, is_called, 0)]);
        while let Some((ex, scope, is_called, depth)) = front.pop_front() {
            if depth <= 6 && seen.insert((std::ptr::from_ref(ex), scope, is_called)) {
                let mut look = |ex: &'r Ex, scope: Id, is_called: bool| {
                    front.push_back((ex, scope, is_called, depth + 1));
                };
                self.runs_here(ex, scope, is_called, &mut look, own);
            }
        }
    }

    fn runs_here(
        &self,
        ex: &'r Ex,
        scope: Id,
        is_called: bool,
        look: &mut dyn FnMut(&'r Ex, Id, bool),
        own: &mut BTreeSet<Id>,
    ) {
        let values = match ex {
            Ex::Name(name) => self.code.all_of(name, scope),
            Ex::Field(..) => self.code.value(ex, scope, 0).into_iter().collect(),
            Ex::Either(all) => {
                for ex in all {
                    look(ex, scope, is_called);
                }
                return;
            }
            // `HANDLERS[kind](…)`: each item that the code can call.
            Ex::Index(..) if is_called => {
                for (item, at) in self.code.items(ex, scope).iter() {
                    if !matches!(item, Ex::Index(..)) {
                        look(item, *at, true);
                    }
                }
                return;
            }
            _ => return,
        };
        for value in values {
            match value.clone() {
                Value::Function(id) => {
                    own.insert(id);
                }
                Value::Class(class) if is_called => {
                    let start = ["__init__", "__post_init__"];
                    own.extend(start.iter().filter_map(|name| self.method(class, name)));
                }
                Value::Bound(Bound {
                    value: Some(ex),
                    scope,
                    each,
                    ..
                }) => match ex {
                    Ex::Name(_) | Ex::Field(..) | Ex::Either(_) | Ex::Index(..) if !each => {
                        look(ex, scope, is_called);
                    }
                    // `for step in (load, save): step(conn)`.
                    ex if each && is_called => {
                        for (list, at) in self.code.items(ex, scope).iter() {
                            for item in list.inner() {
                                look(item, *at, true);
                            }
                        }
                    }
                    _ if is_called => own.extend(self.call_of(&value)),
                    _ => {}
                },
                _ if is_called => own.extend(self.call_of(&value)),
                _ => {}
            }
        }
    }

    /// `checker(…)` for an object of a class with `__call__`.
    fn call_of(&self, value: &Value<'r>) -> Option<Id> {
        let class = self.code.object(value, 0)?;
        self.method(class, "__call__")
    }

    /// The functions of each `Depends(…)` in an expression, also through the
    /// name of a type. `of` is the type of the parameter.
    pub(super) fn depends(
        &self,
        ex: &'r Ex,
        of: Option<&'r Ex>,
        scope: Id,
        depth: usize,
        own: &mut Own,
    ) {
        if depth > 6 {
            return;
        }
        match ex {
            Ex::Name(_) | Ex::Field(..) => {
                // `SessionDep = Annotated[Session, Depends(get_db)]`.
                if let Some(Value::Bound(Bound {
                    value: Some(ex),
                    scope,
                    each: false,
                    ..
                })) = self.code.value(ex, scope, 0)
                {
                    self.depends(ex, Some(ex), scope, depth + 1, own);
                }
            }
            Ex::Index(..) | Ex::Either(_) => {
                for ex in ex.inner() {
                    self.depends(ex, of, scope, depth + 1, own);
                }
            }
            ex => {
                for call in depends::all(ex) {
                    self.given(call.at(0, "dependency"), of, scope, own);
                }
            }
        }
    }

    /// The function of one `Depends(…)`.
    pub(in crate::request) fn given_by(&self, ex: &'r Ex, scope: Id) -> BTreeSet<Id> {
        let mut own = Own::default();
        self.depends(ex, None, scope, 0, &mut own);
        own.functions
    }

    fn given(&self, ex: Option<&'r Ex>, of: Option<&'r Ex>, scope: Id, own: &mut Own) {
        let Some(ex) = ex else {
            // `Depends()` makes an object of the type of the parameter.
            let of = match of {
                Some(Ex::Index(_, args)) => args.first(),
                of => of,
            };
            if let Some(of) = of {
                self.runs(of, scope, true, &mut own.functions);
            }
            return;
        };
        self.runs(ex, scope, true, &mut own.functions);
        // `Depends(get_repository(Users))`: the function that it gives.
        if let Ex::Call(call) = ex {
            self.runs(&call.callee, scope, true, &mut own.functions);
            for arg in &call.args {
                self.runs(arg, scope, false, &mut own.functions);
            }
            if let Some(value) = self.code.value(ex, scope, 0) {
                own.functions.extend(self.call_of(&value));
            }
        }
    }
}
