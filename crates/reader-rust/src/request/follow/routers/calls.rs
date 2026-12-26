//! The router that a call gives: the one of a function, or the one of a
//! method of a trait, whose type the call around it says.

use std::rc::Rc;

use super::Routers;
use super::tree::{Args, Method, Router, Typed, joined};
use crate::request::follow::values::Value;
use crate::request::outline::{At, MethodCall, Step};
use crate::request::words::{ROUTER, is_same_method};

impl Routers<'_, '_> {
    /// The router that a function of the repository gives: the one of each
    /// version of it, when a `cfg` condition chooses one.
    pub(super) fn call(&mut self, own: usize, args: Args) -> Option<Rc<Router>> {
        let versions = self.follower.index.versions.get(&own);
        let versions = versions.into_iter().flatten().copied();
        let mut all = Vec::new();
        for own in std::iter::once(own).chain(versions) {
            self.used.insert(own);
            if let Some(gives) = self.of(own).gives {
                all.push(Rc::new(Router::Of(own, gives, args.clone())));
            }
        }
        joined(all).or_else(|| joined(args.routers.into_iter().flatten().collect()))
    }

    /// True when no code calls the function, and a call gives it to another
    /// function of the repository: `serve(ui_routes)`. That function can put
    /// a prefix before its routes.
    pub(super) fn is_passed(&self, function: usize) -> bool {
        let index = self.follower.index;
        let name = &index.functions[function].item.name;
        let mut passed = false;
        for (number, one) in index.functions.iter().enumerate() {
            let steps = &one.item.steps;
            let is_named = |step: &Step| matches!(step, Step::Path(path) if path.last().is_some_and(|last| last == name));
            if !steps.iter().any(is_named) {
                continue;
            }
            let followed = self.follower.follow(number);
            let value = |at: At| followed.0.get(at as usize);
            for step in steps {
                let Step::Call(to, args, _) = step else {
                    continue;
                };
                let Some(Value::Function(to)) = value(*to) else {
                    continue;
                };
                if *to == function {
                    return false;
                }
                let given = args.iter().flatten().filter_map(|at| value(*at));
                passed |= given
                    .into_iter()
                    .any(|own| *own == Value::Function(function));
            }
        }
        passed
    }

    /// The router that a method of a trait gives: the type that the call
    /// around it gives says which one.
    pub(super) fn of_trait(
        &mut self,
        function: usize,
        of_trait: usize,
        call: &MethodCall,
        args: Args,
    ) -> Option<Rc<Router>> {
        let index = self.follower.index;
        let member = (of_trait, call.name.as_str());
        let all = index.implemented.get(&member).into_iter().flatten();
        let mut gives = false;
        for own in all.chain(index.written.get(&member)) {
            if self.of(*own).gives.is_some() {
                self.used.insert(*own);
                gives = true;
            }
        }
        if !gives {
            return joined(args.routers.into_iter().flatten().collect());
        }
        Some(Rc::new(Router::Method(Method {
            on: call.on.and_then(|on| self.parameter(function, on)),
            of_trait,
            name: call.name.clone(),
            args,
        })))
    }

    /// The parameter that a step gives, also as a clone.
    fn parameter(&self, function: usize, mut at: At) -> Option<usize> {
        let item = self.follower.index.functions[function].item;
        loop {
            if let Some(place) = item.parameters.iter().position(|own| *own == Some(at)) {
                return Some(place);
            }
            match item.steps.get(at as usize)? {
                Step::Method(call) if is_same_method(&call.name) => at = call.on?,
                _ => return None,
            }
        }
    }

    pub(super) fn types(
        &self,
        function: usize,
        args: &[Option<At>],
        values: &[Value],
    ) -> Vec<Option<Typed>> {
        let typed = |at: At| match self.parameter(function, at) {
            Some(place) => Some(Typed::Parameter(place)),
            None => match values.get(at as usize)? {
                Value::Type(ty) => Some(Typed::Is(*ty)),
                _ => None,
            },
        };
        args.iter().map(|at| at.and_then(typed)).collect()
    }
}

/// True for a step that makes a route, for the search of the routers.
pub(super) fn is_route(step: &Step) -> bool {
    match step {
        Step::Method(call) => ROUTER.contains(&call.name.as_str()),
        Step::OtherRoute(_) => true,
        _ => false,
    }
}

pub(super) fn is_text(step: Option<&Step>) -> bool {
    matches!(step, Some(Step::Text(..)))
}
