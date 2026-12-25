//! The routes of gorilla/mux: a chain of calls on one route.

use std::collections::HashMap;

use super::rows::Told;
use super::{Routers, router};
use crate::request::outline::{At, Call, Step};
use crate::request::values::Value;
use crate::request::words::Routes;

/// The calls on one route of gorilla/mux, before and after each other.
pub(super) struct Chain {
    /// The router before the first call.
    pub base: At,
    calls: Vec<(String, Call)>,
}

impl Chain {
    /// The path of `Path` or of `PathPrefix`.
    pub(super) fn path(
        &self,
        routers: &mut Routers<'_, '_, '_>,
        function: usize,
    ) -> Option<String> {
        let own = self.calls.iter();
        let mut own = own.filter(|own| own.0 == "Path" || own.0 == "PathPrefix");
        own.next()
            .map(|(_, call)| routers.path_of(function, call, 0))
    }

    fn at(&self, name: &str) -> Option<At> {
        let own = self.calls.iter().find(|own| own.0 == name)?;
        own.1.args.first().copied().flatten()
    }
}

impl Routers<'_, '_, '_> {
    /// The calls before a value, up to the router.
    pub(super) fn chain(&self, function: usize, mut on: At) -> Chain {
        let mut calls = Vec::new();
        for _ in 0..64 {
            let Some(Step::Call(call)) = self.values.index.step(function, on) else {
                break;
            };
            match self.values.value(function, call.callee) {
                Value::LibMethod(ty, name)
                    if router(&ty) == Some(Routes::Mux) && &*name != "Subrouter" =>
                {
                    let Some(before) = self.on(function, call) else {
                        break;
                    };
                    calls.push((name.to_string(), call.clone()));
                    on = before;
                }
                _ => break,
            }
        }
        Chain { base: on, calls }
    }

    pub(super) fn mux_route(
        &mut self,
        function: usize,
        at: At,
        call: &Call,
        after: &HashMap<At, At>,
    ) {
        let Some(on) = self.on(function, call) else {
            return;
        };
        let mut chain = self.chain(function, on);
        let mut next = at;
        while let Some(own) = after.get(&next).filter(|own| **own > next) {
            next = *own;
            if let Some(Step::Call(call)) = self.values.index.step(function, next)
                && let Some(Step::Select(_, name)) = self.values.index.step(function, call.callee)
            {
                chain.calls.push((name.clone(), call.clone()));
            }
        }
        let node = self.node(function, chain.base);
        let below = chain.at("PathPrefix");
        let (path, handler) = match call.args[..] {
            [path, handler] => (path, handler),
            [handler] => (chain.at("Path").or(below), handler),
            _ => return,
        };
        let methods = chain.calls.iter().filter(|own| own.0 == "Methods");
        let words: Vec<At> = methods
            .flat_map(|own| own.1.args.iter().flatten().copied())
            .collect();
        let told = Told {
            path,
            words,
            below: below.is_some() && path == below,
            ..Told::default()
        };
        self.route(function, call, node, Routes::Mux, &told, (handler, &[]));
    }
}
