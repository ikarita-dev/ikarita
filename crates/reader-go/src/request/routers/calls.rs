//! The calls that add a route or a router to a router.

use std::collections::HashMap;

use ikarita_model::Place;

use super::rows::Told;
use super::{Key, Mounted, Raw, Routers, is_handler, router};
use crate::request::handlers::Answer;
use crate::request::outline::{At, Call, Step, TypeText};
use crate::request::values::Value;
use crate::request::words::{Routes, verb};

impl Routers<'_, '_, '_> {
    pub(super) fn call(&mut self, function: usize, at: At, call: &Call, after: &HashMap<At, At>) {
        let value = self.values.value(function, call.callee);
        match &value {
            Value::LibItem(path, name) => {
                if &**path == "net/http" && matches!(&**name, "Handle" | "HandleFunc") {
                    let node = self.key(Key::Default, Some(Routes::Http));
                    self.pattern(function, call, Some(node), Routes::Http);
                }
            }
            Value::LibMethod(ty, name) => {
                if let Some(routes) = router(ty) {
                    self.method(function, at, call, (routes, name), after);
                }
            }
            Value::Closure(own, closure) => {
                let item = self.values.index.functions[*own].item;
                if let Some(item) = item.closures.get(*closure as usize) {
                    self.given(function, call, (*own, Some(*closure)), &item.parameters);
                }
            }
            _ => {
                for (own, _) in self.values.functions(&value) {
                    self.own_router(function, call, own);
                    let item = self.values.index.functions[own].item;
                    self.given(function, call, (own, None), &item.parameters);
                }
            }
        }
    }

    /// The routers that a call gives to a function of the repository.
    fn given(
        &mut self,
        function: usize,
        call: &Call,
        to: (usize, Option<u32>),
        parameters: &[TypeText],
    ) {
        let index = self.values.index;
        let file = index.functions[to.0].file;
        for (number, text) in (0..).zip(parameters) {
            let Some(ty) = index.ty(text, file) else {
                continue;
            };
            let routes = router(&ty);
            if routes.is_none() && !is_handler(&ty) {
                continue;
            }
            let arg = call.args.get(number as usize).copied().flatten();
            let given = arg.and_then(|arg| self.node(function, arg));
            let own = self.key(Key::Parameter(to.0, to.1, number), routes);
            match given {
                Some(given) => self.put(own, given, String::new(), self.file_of(function)),
                None if routes.is_some() => self.open(own),
                None => {}
            }
        }
    }

    fn method(
        &mut self,
        function: usize,
        at: At,
        call: &Call,
        (routes, name): (Routes, &str),
        after: &HashMap<At, At>,
    ) {
        let Some(on) = self.on(function, call) else {
            return;
        };
        if matches!(name, "Use" | "With" | "Pre") {
            self.middleware = true;
        }
        let args = call.args.as_slice();
        match (routes, name, args) {
            (Routes::Mux, "Handle" | "HandleFunc" | "Handler" | "HandlerFunc", _) => {
                self.mux_route(function, at, call, after);
            }
            (Routes::Http, "Handle" | "HandleFunc", _)
            | (Routes::Chi, "Handle" | "HandleFunc", [_, _]) => {
                let node = self.node(function, on);
                self.pattern(function, call, node, routes);
            }
            (Routes::Chi, "Route", [_, Some(inside)]) => {
                let prefix = self.path_of(function, call, 0);
                self.inside(function, on, *inside, prefix);
            }
            (Routes::Chi, "Group", [Some(inside)]) => {
                self.inside(function, on, *inside, String::new());
            }
            (Routes::Chi, "Mount", [Some(path), Some(handler)]) => {
                let node = self.node(function, on);
                let told = Told {
                    path: Some(*path),
                    ..Told::default()
                };
                self.route(function, call, node, routes, &told, (Some(*handler), &[]));
            }
            (Routes::Chi, "Method" | "MethodFunc", [word, path, handler])
            | (Routes::Echo, "Add", [word, path, handler, ..]) => {
                let node = self.node(function, on);
                let told = Told {
                    word: *word,
                    path: *path,
                    ..Told::default()
                };
                self.route(function, call, node, routes, &told, (*handler, &[]));
            }
            (Routes::Gin, "Handle" | "Match", [word, path, around @ .., handler]) => {
                let node = self.node(function, on);
                let told = Told {
                    word: *word,
                    path: *path,
                    ..Told::default()
                };
                self.route(function, call, node, routes, &told, (*handler, around));
            }
            (_, _, [path, rest @ ..]) if !rest.is_empty() || routes != Routes::Http => {
                let word = match verb(name) {
                    Some(word) => word,
                    None if name == "Any" => "ANY",
                    None => return,
                };
                let (handler, around) = match (routes, rest) {
                    (Routes::Gin, [around @ .., handler]) => (*handler, around),
                    (_, [handler, around @ ..]) => (*handler, around),
                    _ => (None, &[][..]),
                };
                let node = self.node(function, on);
                let told = Told {
                    path: *path,
                    fixed: Some(word),
                    ..Told::default()
                };
                self.route(function, call, node, routes, &told, (handler, around));
            }
            _ => {}
        }
    }

    /// `r.Route("/api", func(r chi.Router) {…})`.
    fn inside(&mut self, function: usize, on: At, inside: At, prefix: String) {
        let to = match self.values.value(function, inside) {
            Value::Closure(own, closure) => (own, Some(closure)),
            Value::Function(own) => (own, None),
            _ => return,
        };
        let own = self.key(Key::Parameter(to.0, to.1, 0), Some(Routes::Chi));
        match self.node(function, on) {
            Some(around) => self.put(own, around, prefix, self.file_of(function)),
            None => self.open(own),
        }
    }

    /// `Handle("GET /books", h)`: the method can stand before the path.
    fn pattern(&mut self, function: usize, call: &Call, node: Option<usize>, routes: Routes) {
        let [path, handler] = call.args[..] else {
            // The last argument is not there when the outline does not know it.
            if let [path] = call.args[..] {
                let told = Told {
                    path,
                    ..Told::default()
                };
                self.route(function, call, node, routes, &told, (None, &[]));
            }
            return;
        };
        let told = Told {
            path,
            ..Told::default()
        };
        self.route(function, call, node, routes, &told, (handler, &[]));
    }

    /// One route, or one for each row of a list of routes.
    pub(super) fn route(
        &mut self,
        function: usize,
        call: &Call,
        node: Option<usize>,
        routes: Routes,
        told: &Told,
        (handler, around): (Option<At>, &[Option<At>]),
    ) {
        let place = Place::line(self.values.index.path_of(function), call.line);
        let file = self.values.index.functions[function].file;
        let around: Vec<Answer> = around
            .iter()
            .filter_map(|own| self.values.answer(function, (*own)?))
            .collect();
        for row in self.rows(function, told, handler) {
            let is_mount = &*self.name_of(function, call) == "Mount";
            let inner = row
                .handler
                .and_then(|(function, at)| self.mounted_in(function, at, 0));
            let Some((words, path)) = self.told(&row, told, routes) else {
                self.entry(routes.unreadable(), function, call.line);
                // The routes of a router with an unknown prefix stay.
                if let (Some((inner, _)), Some(node)) = (inner, node) {
                    self.put(inner, node, ikarita_model::HOLE.to_string(), Some(file));
                }
                continue;
            };
            if path.contains(ikarita_model::HOLE) {
                self.entry(routes.unreadable(), function, call.line);
            }
            let mut answer = row
                .handler
                .and_then(|(function, at)| self.values.answer(function, at));
            if let Some(answer) = &mut answer {
                for own in &around {
                    answer.around.push(own.unit);
                    answer.around.extend(&own.around);
                }
            }
            for word in words {
                let raw = Raw {
                    node,
                    routes,
                    word,
                    path: path.clone(),
                    place: place.clone(),
                    file,
                    answer: answer.clone(),
                };
                match &inner {
                    // An answer of its own is no router around a router.
                    Some((inner, stripped)) if node.is_some() => {
                        let is_chi = self.nodes[*inner].routes == Some(Routes::Chi);
                        let prefix = match stripped {
                            Some(prefix) => prefix.clone(),
                            None if is_mount && is_chi => path.clone(),
                            None => String::new(),
                        };
                        self.mounted.push(Mounted {
                            inner: *inner,
                            prefix,
                            raw: below(raw, is_mount || told.below),
                        });
                    }
                    _ => self.raws.push(below(raw, is_mount || told.below)),
                }
            }
        }
    }

    fn name_of(&self, function: usize, call: &Call) -> String {
        match self.values.index.step(function, call.callee) {
            Some(Step::Select(_, name)) => name.clone(),
            _ => String::new(),
        }
    }

    /// The router in a handler, with the prefix that `StripPrefix` takes
    /// away.
    fn mounted_in(
        &mut self,
        function: usize,
        at: At,
        depth: usize,
    ) -> Option<(usize, Option<String>)> {
        if depth < 8
            && let Some(Step::Call(call)) = self.values.index.step(function, at)
        {
            let strips = super::is_lib(
                &self.values.value(function, call.callee),
                "net/http",
                "StripPrefix",
            );
            if strips && let [Some(prefix), Some(inner)] = call.args[..] {
                let prefix = self.values.text(function, prefix);
                let (inner, more) = self.mounted_in(function, inner, depth + 1)?;
                return Some((inner, Some(prefix + &more.unwrap_or_default())));
            }
            let args = call.args.iter().flatten();
            let inside = args.filter_map(|arg| {
                let is_call = matches!(self.values.index.step(function, *arg), Some(Step::Call(_)));
                is_call.then(|| self.mounted_in(function, *arg, depth + 1))?
            });
            let found = inside.collect::<Vec<_>>().into_iter().next();
            if let Some(found @ (_, Some(_))) = found {
                return Some(found);
            }
        }
        self.node(function, at).map(|node| (node, None))
    }
}

/// A route that answers each path below its own one.
fn below(mut raw: Raw, is_below: bool) -> Raw {
    if is_below && !raw.path.ends_with('*') {
        raw.path = format!("{}/*", raw.path.trim_end_matches('/'));
    }
    raw
}
