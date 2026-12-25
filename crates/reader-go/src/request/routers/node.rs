//! The router that a step of a function is.

use super::{Key, Routers, is_handler, is_lib, router};
use crate::request::index::{Member, Ty};
use crate::request::outline::{At, Call, Step};
use crate::request::texts::is_fixed;
use crate::request::values::Value;
use crate::request::words::Routes;

impl Routers<'_, '_, '_> {
    /// The router of a step, when it is one.
    pub(super) fn node(&mut self, function: usize, at: At) -> Option<usize> {
        if let Some(own) = self.known.borrow().get(&(function, at)) {
            return *own;
        }
        self.known.borrow_mut().insert((function, at), None);
        let node = self.read(function, at);
        self.known.borrow_mut().insert((function, at), node);
        node
    }

    fn read(&mut self, function: usize, at: At) -> Option<usize> {
        let values = self.values;
        let index = values.index;
        match index.step(function, at)? {
            Step::Parameter(closure, number, _) => {
                let ty = values.ty(function, at)?;
                let routes = router(&ty);
                (routes.is_some() || is_handler(&ty))
                    .then(|| self.key(Key::Parameter(function, *closure, *number), routes))
            }
            Step::Variable(own) => {
                // A value comes before the written type of the variable.
                let is_type = |at: &At| matches!(index.step(function, *at), Some(Step::Typed(_)));
                let (types, own): (Vec<At>, Vec<At>) = own.iter().partition(|at| is_type(at));
                own.into_iter()
                    .chain(types)
                    .find_map(|own| self.node(function, own))
            }
            Step::Typed(_) | Step::Make(..) => match values.ty(function, at)? {
                Ty::Own(ty) => self.of_type(ty),
                ty => {
                    let routes = router(&ty)?;
                    Some(self.key(Key::Made(function, at), Some(routes)))
                }
            },
            Step::Name(_) | Step::Select(..) => {
                if let Some((function, at)) = values.global(function, at) {
                    return self.node(function, at);
                }
                if is_lib(&values.value(function, at), "net/http", "DefaultServeMux") {
                    return Some(self.key(Key::Default, Some(Routes::Http)));
                }
                let ty = values.ty(function, at)?;
                if router(&ty).is_some() || is_handler(&ty) {
                    return self.field(function, at);
                }
                match ty {
                    Ty::Own(ty) => self.of_type(ty),
                    _ => None,
                }
            }
            Step::Call(call) => self.made(function, at, call),
            Step::Result(call, 0) => self.node(function, *call),
            _ => None,
        }
    }

    /// The router that a type of the repository holds: it embeds one, or
    /// its `ServeHTTP` gives the request to one.
    fn of_type(&mut self, ty: usize) -> Option<usize> {
        let index = self.values.index;
        match index.member(&Ty::Own(ty), "ServeHTTP")? {
            Member::Lib(own) => {
                let routes = router(&own)?;
                let Ty::Lib(_, name) = own else { return None };
                Some(self.key(Key::Field(ty, name.to_string()), Some(routes)))
            }
            Member::Method(method) => {
                let steps = &index.functions[method].item.steps;
                steps.iter().find_map(|step| {
                    let Step::Select(on, name) = step else {
                        return None;
                    };
                    (name == "ServeHTTP").then(|| self.node(method, *on))?
                })
            }
            _ => None,
        }
    }

    /// The router that a call gives.
    fn made(&mut self, function: usize, at: At, call: &Call) -> Option<usize> {
        let values = self.values;
        let index = values.index;
        let first = |own: &mut Self| {
            let mut args = call.args.iter().flatten();
            args.find_map(|arg| own.node(function, *arg))
        };
        match values.value(function, call.callee) {
            Value::Function(own) => {
                let source = &index.functions[own];
                let result = source.item.results.first();
                let result = result.and_then(|text| index.ty(text, source.file))?;
                let gives = &source.item.gives;
                if router(&result).is_none() && !is_handler(&result) {
                    let Ty::Own(ty) = result else { return None };
                    return self.of_type(ty);
                }
                let given = gives.iter().find_map(|own_at| self.node(own, *own_at));
                given.or_else(|| first(self))
            }
            // `func() chi.Router { … }()`.
            Value::Closure(own, closure) => {
                let item = index.functions[own].item;
                let gives = &item.closures.get(closure as usize)?.gives;
                gives.iter().find_map(|own_at| self.node(own, *own_at))
            }
            Value::LibMethod(ty, name) => {
                let routes = router(&ty)?;
                let on = self.on(function, call)?;
                match (routes, &*name) {
                    (Routes::Chi, "With" | "Group" | "Route") => self.node(function, on),
                    (Routes::Gin | Routes::Echo, "Group") => {
                        let prefix = self.path_of(function, call, 0);
                        self.group(function, at, on, prefix, routes)
                    }
                    (Routes::Mux, "Subrouter") => {
                        let chain = self.chain(function, on);
                        let prefix = chain.path(self, function).unwrap_or_default();
                        self.group(function, at, chain.base, prefix, routes)
                    }
                    (Routes::Mux, _) => self.node(function, on),
                    // `r.Use(..)` of Gin gives the router.
                    (Routes::Gin, "Use") => self.node(function, on),
                    _ => None,
                }
            }
            _ => match values.ty(function, at) {
                Some(ty) if router(&ty).is_some() => {
                    Some(self.key(Key::Made(function, at), router(&ty)))
                }
                // A function of a library around a router.
                _ => first(self),
            },
        }
    }

    /// The value before the name of the method of a call.
    pub(super) fn on(&self, function: usize, call: &Call) -> Option<At> {
        match self.values.index.step(function, call.callee)? {
            Step::Select(on, _) => Some(*on),
            _ => None,
        }
    }

    fn group(
        &mut self,
        function: usize,
        at: At,
        on: At,
        prefix: String,
        routes: Routes,
    ) -> Option<usize> {
        let around = self.node(function, on);
        let own = self.key(Key::Made(function, at), Some(routes));
        if let Some(around) = around {
            self.put(own, around, prefix, self.file_of(function));
        } else {
            self.open(own);
        }
        Some(own)
    }

    /// A router whose place in the app is not known.
    pub(super) fn open(&mut self, node: usize) {
        let unknown = self.key(Key::Field(usize::MAX, String::new()), None);
        self.put(node, unknown, ikarita_model::HOLE.to_string(), None);
    }

    /// The text of an argument, with an entry when it is not fixed.
    pub(super) fn path_of(&mut self, function: usize, call: &Call, number: usize) -> String {
        let Some(at) = call.args.get(number).copied().flatten() else {
            return ikarita_model::HOLE.to_string();
        };
        let text = self.values.text(function, at);
        if !is_fixed(&text)
            && let Value::LibMethod(ty, _) = self.values.value(function, call.callee)
            && let Some(routes) = router(&ty)
        {
            self.entry(routes.unreadable(), function, call.line);
        }
        text
    }
}
