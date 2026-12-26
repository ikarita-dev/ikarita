//! The routes of axum through the routers of all the functions (33d, "The
//! routes"): a router is a small tree of routes, prefixes and other
//! routers, and a root is a router that no other function uses.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::rc::Rc;

use ikarita_model::{Budget, HOLE, Place};

use super::values::{Follower, Value};
use crate::request::outline::{At, Step, TypeText};

mod answers;
mod calls;
mod list;
mod tree;

pub(crate) use answers::Answer;
use calls::{is_route, is_text};
use list::{Around, Listed};
use tree::{Args, Router, in_place, joined};

/// The entry of a path or a prefix that is not a fixed text.
pub(crate) const NOT_LITERAL: &str =
    "Axum routes or prefixes that are not a string literal or a string constant";

/// The entry of a method router that the reader cannot follow.
pub(crate) const UNREADABLE: &str = "Axum routes with a method router that the map cannot read";

/// The entry of a route call in a form that the reader does not know.
pub(crate) const OTHER: &str =
    "Axum routes of a call that the map does not know, for example .typed_get";

/// The entry of a router whose place in the app is not known.
pub(crate) const PASSED: &str = "Axum routes of a function that the code passes as a value: the map cannot read the start of their address, and shows it as …";

/// The entry of a route that a constant of a type can switch off.
pub(crate) const SWITCHED: &str = "Axum routes behind a condition on a type: the map shows them for each type, also when the app does not have them";

/// One route.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AxumRoute {
    pub label: String,
    /// The path of the route in the code.
    pub place: Place,
    /// The function with the call of `.route`.
    pub inside: usize,
    pub answer: Option<Answer>,
}

/// The routes of one crate, and the entries of what is not read.
#[derive(Debug, Default)]
pub(crate) struct Routes {
    /// Each route with the functions whose routers it passes; the first one
    /// has the root.
    pub routes: BTreeMap<AxumRoute, Vec<usize>>,
    pub entries: BTreeSet<(&'static str, Place)>,
}

/// The routers of one function: the one that it gives, and each one that
/// it uses in another way, for example to start the server.
#[derive(Clone, Debug, Default)]
struct Own {
    gives: Option<Rc<Router>>,
    others: Vec<Rc<Router>>,
}

/// The routers of the functions of some crates.
pub(crate) struct Routers<'f, 'a> {
    follower: &'f Follower<'a>,
    done: HashMap<usize, Own>,
    /// The functions whose router another function uses.
    used: HashSet<usize>,
    entries: BTreeSet<(&'static str, Place)>,
    /// The calls of `.route` and `.fallback`, and the ones with a label.
    calls: BTreeSet<(usize, At)>,
    listed: BTreeSet<(usize, At)>,
}

impl<'f, 'a> Routers<'f, 'a> {
    pub(crate) fn new(follower: &'f Follower<'a>) -> Self {
        Routers {
            follower,
            done: HashMap::new(),
            used: HashSet::new(),
            entries: BTreeSet::new(),
            calls: BTreeSet::new(),
            listed: BTreeSet::new(),
        }
    }

    /// The routes of each crate, from its functions. First the routers of all
    /// the crates are read: only then is it known which of them another
    /// function uses, also one of another crate. So the order of the crates
    /// changes nothing.
    pub(crate) fn routes(&mut self, crates: &[Vec<usize>], budgets: &mut [Budget]) -> Vec<Routes> {
        let crates: Vec<Vec<usize>> = crates.iter().map(|own| self.with_routes(own)).collect();
        for function in crates.iter().flatten() {
            self.of(*function);
        }
        let mut all: Vec<Routes> = Vec::new();
        for (functions, budget) in crates.iter().zip(&mut *budgets) {
            let routes = self.roots(functions, budget);
            all.push(Routes {
                routes,
                entries: BTreeSet::new(),
            });
        }
        // A route whose router reaches no root of any crate keeps its own path.
        let calls = std::mem::take(&mut self.calls);
        let listed = std::mem::take(&mut self.listed);
        let mut full = HashSet::new();
        for (function, at) in calls.difference(&listed) {
            let index = self.follower.index;
            let krate = index.modules[index.functions[*function].module].krate;
            let (Some(own), Some(budget)) = (all.get_mut(krate), budgets.get_mut(krate)) else {
                continue;
            };
            if full.contains(&krate) {
                continue;
            }
            let mut listed = Listed::from(*function);
            if !self.route(*function, *at, "", budget, &mut listed) {
                full.insert(krate);
            }
            for (route, through) in listed.found {
                own.routes.entry(route).or_insert(through);
            }
        }
        if let Some(first) = all.first_mut() {
            first.entries = std::mem::take(&mut self.entries);
        }
        all
    }

    /// The functions that make a router.
    fn with_routes(&self, functions: &[usize]) -> Vec<usize> {
        let index = self.follower.index;
        let with_routes = functions.iter().filter(|function| {
            let steps = &index.functions[**function].item.steps;
            steps.iter().any(is_route)
        });
        with_routes.copied().collect()
    }

    /// The routes of the routers that no other function uses.
    fn roots(
        &mut self,
        functions: &[usize],
        budget: &mut Budget,
    ) -> BTreeMap<AxumRoute, Vec<usize>> {
        let mut found: BTreeMap<AxumRoute, Vec<usize>> = BTreeMap::new();
        let args = Args::default();
        let top = Around::top(&args);
        for function in functions {
            let own = self.of(*function);
            let gives = own.gives.filter(|_| !self.used.contains(function));
            let passed = gives.is_some() && self.is_passed(*function);
            if passed {
                let source = &self.follower.index.functions[*function];
                let line = source.item.lines.map_or(1, |(first, _)| first);
                self.entries
                    .insert((PASSED, Place::line(source.file, line)));
            }
            let start = if passed {
                format!("/{HOLE}")
            } else {
                String::new()
            };
            let others = own.others.iter().map(|router| (router, ""));
            for (router, prefix) in others.chain(gives.iter().map(|own| (own, start.as_str()))) {
                let mut listed = Listed::from(*function);
                let complete = self.list(router, prefix, &top, budget, &mut listed);
                for (route, through) in listed.found {
                    let own = found.entry(route).or_default();
                    for at in through {
                        if !own.contains(&at) {
                            own.push(at);
                        }
                    }
                }
                if !complete {
                    break;
                }
            }
        }
        found
    }

    /// The routers of a function, read one time; a function on a cycle has
    /// none.
    fn of(&mut self, function: usize) -> Own {
        if let Some(own) = self.done.get(&function) {
            return own.clone();
        }
        self.done.insert(function, Own::default());
        let item = self.follower.index.functions[function].item;
        let followed = self.follower.follow(function);
        let mut routers: Vec<Option<Rc<Router>>> = Vec::with_capacity(item.steps.len());
        // The routers that no later step uses.
        let mut free: BTreeSet<usize> = BTreeSet::new();
        for (at, step) in item.steps.iter().enumerate() {
            let mut from = Vec::new();
            let router = self.step(function, at, step, &followed.0, &routers, &mut from);
            for used in from {
                free.remove(&used);
            }
            if router.is_some() {
                free.insert(at);
            }
            routers.push(router);
        }
        let mut gives = Vec::new();
        for at in &item.gives {
            let at = *at as usize;
            free.remove(&at);
            gives.extend(routers.get(at).cloned().flatten());
        }
        let own = Own {
            gives: joined(gives),
            others: free
                .into_iter()
                .filter_map(|at| routers.get(at).cloned().flatten())
                .filter(|router| !matches!(**router, Router::Given(_)))
                .collect(),
        };
        self.done.insert(function, own.clone());
        own
    }

    /// The router that a step gives. `from` gets the steps whose router it
    /// uses.
    fn step(
        &mut self,
        function: usize,
        at: usize,
        step: &Step,
        values: &[Value],
        routers: &[Option<Rc<Router>>],
        from: &mut Vec<usize>,
    ) -> Option<Rc<Router>> {
        let mut router = |at: Option<At>| {
            let at = at? as usize;
            let found = routers.get(at).cloned().flatten()?;
            from.push(at);
            Some(found)
        };
        let item = self.follower.index.functions[function].item;
        match step {
            Step::Typed(TypeText::Path(names, _)) => {
                let is_router = names.last().is_some_and(|last| last.ends_with("Router"));
                let at = At::try_from(at).ok();
                let place = item.parameters.iter().position(|own| *own == at)?;
                is_router.then(|| Rc::new(Router::Given(place)))
            }
            Step::Either(all) => joined(all.iter().filter_map(|at| router(Some(*at))).collect()),
            Step::Tuple(all) => {
                let all: Vec<_> = all.iter().map(|at| router(*at)).collect();
                let some = all.iter().any(Option::is_some);
                some.then(|| Rc::new(Router::Tuple(all)))
            }
            Step::Field(on, name) => {
                let own = router(Some(*on))?;
                match name.parse() {
                    Ok(place) => in_place(&own, place),
                    Err(_) => Some(own),
                }
            }
            Step::Call(to, args, _) => {
                let routers: Vec<_> = args.iter().map(|at| router(*at)).collect();
                match values.get(*to as usize) {
                    Some(Value::Function(own)) => {
                        let types = self.types(function, args, values);
                        self.call(*own, Args { routers, types })
                    }
                    _ => joined(routers.into_iter().flatten().collect()),
                }
            }
            Step::Method(call) => {
                let on = router(call.on);
                if let Some(Value::Type(ty)) = call.on.and_then(|on| values.get(on as usize))
                    && let Some(own) = self.follower.methods(*ty, &call.name).0.first()
                {
                    let args = Args {
                        routers: call.args.iter().map(|at| router(*at)).collect(),
                        types: self.types(function, &call.args, values),
                    };
                    if self.follower.index.is_trait(*ty) {
                        return self.of_trait(function, *ty, call, args);
                    }
                    return self.call(*own, args);
                }
                let line = Place::line(self.follower.index.functions[function].file, call.line);
                match (call.name.as_str(), call.args.as_slice()) {
                    ("route" | "route_with_tsr", [Some(path), _])
                        if is_text(item.steps.get(*path as usize)) =>
                    {
                        let own = At::try_from(at).ok()?;
                        self.calls.insert((function, own));
                        let own = Rc::new(Router::Route(function, own));
                        joined(on.into_iter().chain([own]).collect())
                    }
                    ("nest" | "nest_service", [Some(path), inner]) => {
                        let Some(Step::Text(text, _)) = item.steps.get(*path as usize) else {
                            return on;
                        };
                        // The other routes stay when the reader does not
                        // find this router.
                        let Some(inner) = router(*inner) else {
                            return on;
                        };
                        let module = self.follower.index.functions[function].module;
                        let mut prefix = self.follower.fixed(text, module);
                        if prefix.contains(HOLE) {
                            self.entries.insert((NOT_LITERAL, line));
                            if !prefix.starts_with('/') {
                                prefix.insert(0, '/');
                            }
                        }
                        let own = Rc::new(Router::Nest(prefix, inner));
                        joined(on.into_iter().chain([own]).collect())
                    }
                    ("merge", [inner]) => joined(on.into_iter().chain(router(*inner)).collect()),
                    ("fallback", [_]) if on.is_some() || !self.is_other(function, call) => {
                        let own = At::try_from(at).ok()?;
                        self.calls.insert((function, own));
                        let own = Rc::new(Router::Route(function, own));
                        joined(on.into_iter().chain([own]).collect())
                    }
                    _ => on,
                }
            }
            Step::OtherRoute(line) => {
                let file = self.follower.index.functions[function].file;
                self.entries.insert((OTHER, Place::line(file, *line)));
                None
            }
            _ => None,
        }
    }
}
