//! The routers of the Go code and their routes (33e, "The routes"): which
//! router holds which other one, with the prefix, through functions,
//! fields and variables.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap, HashSet};

use ikarita_model::{NotLookedFor, Place};

use super::handlers::Answer;
use super::index::{Member, Ty};
use super::outline::{At, Step};
use super::values::{Value, Values};
use super::words::Routes;

mod calls;
mod mux;
mod node;
mod own;
mod paths;
mod rows;

/// Where a router comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Key {
    /// A parameter of a function or of a closure of it.
    Parameter(usize, Option<u32>, u32),
    /// A call or a value that makes a router.
    Made(usize, At),
    Field(usize, String),
    /// The mux of the package `net/http`.
    Default,
}

/// A router around another one.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Around {
    node: usize,
    prefix: String,
    /// The file that puts the one in the other.
    file: Option<usize>,
}

struct Node {
    routes: Option<Routes>,
    /// The routers around this one.
    around: Vec<Around>,
    /// The node that is the same router.
    same: Option<usize>,
}

/// One route before its prefixes are known.
struct Raw {
    node: Option<usize>,
    routes: Routes,
    word: String,
    path: String,
    place: Place,
    file: usize,
    answer: Option<Answer>,
}

/// A handler that is also a router: a route when that router has none.
struct Mounted {
    inner: usize,
    prefix: String,
    raw: Raw,
}

/// One route with the prefixes of its routers.
pub(super) struct Route {
    pub routes: Routes,
    pub label: String,
    pub place: Place,
    pub file: usize,
    /// The file that makes the outer router of this route.
    pub way_in: String,
    /// The other files that make its routers or put one in another.
    pub through: Vec<String>,
    pub answer: Option<Answer>,
}

/// What the routers of the repository give.
#[derive(Default)]
pub(super) struct Found {
    pub routes: Vec<Route>,
    pub entries: Vec<(&'static str, Place)>,
    /// The patterns that stopped at a limit.
    pub over: Vec<NotLookedFor>,
    /// True when a router runs a function around its routes.
    pub middleware: bool,
    /// The files with a route on a router type of the App.
    pub unread: BTreeSet<usize>,
}

pub(super) struct Routers<'v, 'i, 'a> {
    values: &'v Values<'i, 'a>,
    nodes: Vec<Node>,
    keys: HashMap<Key, usize>,
    known: RefCell<HashMap<(usize, At), Option<usize>>>,
    raws: Vec<Raw>,
    mounted: Vec<Mounted>,
    entries: Vec<(&'static str, Place)>,
    middleware: bool,
    unread: BTreeSet<usize>,
}

impl<'v, 'i, 'a> Routers<'v, 'i, 'a> {
    /// Each route of the functions of the repository.
    pub(super) fn found(values: &'v Values<'i, 'a>) -> Found {
        let mut routers = Routers {
            values,
            nodes: Vec::new(),
            keys: HashMap::new(),
            known: RefCell::default(),
            raws: Vec::new(),
            mounted: Vec::new(),
            entries: Vec::new(),
            middleware: false,
            unread: BTreeSet::new(),
        };
        for function in 0..values.index.functions.len() {
            routers.function(function);
        }
        routers.end()
    }

    fn function(&mut self, function: usize) {
        let steps = &self.values.index.functions[function].item.steps;
        // The call that uses the value of each call: `r.Handle(..).Methods(..)`.
        let mut after: HashMap<At, At> = HashMap::new();
        for (at, step) in (0..).zip(steps) {
            if let Step::Call(call) = step
                && let Some(Step::Select(on, _)) = steps.get(call.callee as usize)
                && matches!(steps.get(*on as usize), Some(Step::Call(_)))
            {
                after.insert(*on, at);
            }
        }
        for (at, step) in (0..).zip(steps) {
            match step {
                Step::Call(call) => self.call(function, at, call, &after),
                Step::Set(target, value) => {
                    if let Some(value) = self.node(function, *value)
                        && let Some(target) = self.field(function, *target)
                    {
                        self.join(target, value);
                    }
                }
                Step::Make(_, fields) => {
                    let Some(Ty::Own(ty)) = self.values.ty(function, at) else {
                        continue;
                    };
                    for (name, value) in fields {
                        if name.is_empty() {
                            continue;
                        }
                        if let Some(value) = self.node(function, *value) {
                            let field = self.key(Key::Field(ty, name.clone()), None);
                            self.join(field, value);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The node of a field of a type of the repository.
    fn field(&mut self, function: usize, at: At) -> Option<usize> {
        let index = self.values.index;
        let Some(Step::Select(on, name)) = index.step(function, at) else {
            return None;
        };
        let on = self.values.ty(function, *on)?;
        match index.member(&on, name)? {
            Member::Field(owner, ty) => {
                let routes = ty.as_ref().and_then(router);
                Some(self.key(Key::Field(owner, name.clone()), routes))
            }
            _ => None,
        }
    }

    fn key(&mut self, key: Key, routes: Option<Routes>) -> usize {
        let next = self.nodes.len();
        let at = *self.keys.entry(key).or_insert(next);
        if at == next {
            self.nodes.push(Node {
                routes,
                around: Vec::new(),
                same: None,
            });
        }
        at
    }

    fn first(&self, mut at: usize) -> usize {
        while let Some(same) = self.nodes[at].same {
            at = same;
        }
        at
    }

    /// Two nodes that are one router.
    fn join(&mut self, one: usize, other: usize) {
        let (one, other) = (self.first(one), self.first(other));
        if one != other {
            let around = std::mem::take(&mut self.nodes[one].around);
            let routes = self.nodes[one].routes;
            self.nodes[one].same = Some(other);
            self.nodes[other].around.extend(around);
            self.nodes[other].routes = self.nodes[other].routes.or(routes);
        }
    }

    /// `file` puts a router in another one.
    fn put(&mut self, inner: usize, node: usize, prefix: String, file: Option<usize>) {
        let inner = self.first(inner);
        let own = Around { node, prefix, file };
        if !self.nodes[inner].around.contains(&own) {
            self.nodes[inner].around.push(own);
        }
    }

    /// The nodes with a route in them or in a router that they hold.
    fn live(&self, routes: &[bool]) -> HashSet<usize> {
        let mut around: HashMap<usize, Vec<usize>> = HashMap::new();
        for at in 0..self.nodes.len() {
            let own = self.nodes[at].around.iter().map(|own| self.first(own.node));
            around.entry(self.first(at)).or_default().extend(own);
        }
        for own in &self.mounted {
            let to = own.raw.node.map(|node| self.first(node));
            around.entry(self.first(own.inner)).or_default().extend(to);
        }
        let own = self.raws.iter().filter_map(|raw| raw.node);
        let mounted = self.mounted.iter().zip(routes).filter(|own| *own.1);
        let mut front: Vec<usize> = own
            .chain(mounted.filter_map(|own| own.0.raw.node))
            .map(|node| self.first(node))
            .collect();
        let mut live = HashSet::new();
        while let Some(at) = front.pop() {
            if live.insert(at) {
                front.extend(around.get(&at).into_iter().flatten());
            }
        }
        live
    }

    fn end(mut self) -> Found {
        // A handler that is a router with no route is a route of its own.
        let mut routes = vec![false; self.mounted.len()];
        for _ in 0..8 {
            let live = self.live(&routes);
            let own = self.mounted.iter();
            let next: Vec<bool> = own
                .map(|own| !live.contains(&self.first(own.inner)))
                .collect();
            if std::mem::replace(&mut routes, next.clone()) == next {
                break;
            }
        }
        for (own, is_route) in std::mem::take(&mut self.mounted).into_iter().zip(routes) {
            match own.raw.node {
                _ if is_route => self.raws.push(own.raw),
                Some(node) => self.put(own.inner, node, own.prefix, Some(own.raw.file)),
                None => {}
            }
        }
        self.labels()
    }

    fn file_of(&self, function: usize) -> Option<usize> {
        Some(self.values.index.functions[function].file)
    }

    fn entry(&mut self, text: &'static str, function: usize, line: u32) {
        let place = Place::line(self.values.index.path_of(function), line);
        self.entries.push((text, place));
    }
}

/// The library of a type that holds routes.
fn router(ty: &Ty) -> Option<Routes> {
    match ty {
        Ty::Lib(path, name) => Routes::of(path).filter(|own| own.is_router(name)),
        _ => None,
    }
}

/// True for `http.Handler`, which can also be a router.
fn is_handler(ty: &Ty) -> bool {
    matches!(ty, Ty::Lib(path, name) if &**path == "net/http" && &**name == "Handler")
}

/// True for a value that a library gives.
fn is_lib(value: &Value, path: &str, name: &str) -> bool {
    matches!(value, Value::LibItem(own, item) if &**own == path && &**item == name)
}
