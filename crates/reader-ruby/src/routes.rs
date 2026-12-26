//! The routes of a Rails app or engine (27e, "The routes"; D415): the
//! calls of `config/routes.rb` and of each `config/routes/<name>.rb` that
//! a `draw :name` names, as data, with the scopes of Rails around them.
//! Each route gives its methods, its path as Rails writes it (no
//! `(.:format)`), its controller as a path (`admin/orders`) and its
//! action. Nothing runs: both branches of an `if` count.

mod resources;
mod scope;
mod verbs;

use std::collections::BTreeMap;

use ikarita_jsonc::inflect::Inflections;
use ikarita_model::{Budget, HOLE, NotLookedFor, Place};

use crate::entries::{GEM_ROUTES, PATH_NOT_FIXED, entry};
use crate::parse::{Arg, DslFile};

pub(crate) use scope::{Options, Scope};

/// The pattern of a route (03c).
pub(crate) const ROUTE: &str = "rails-route";
/// The pattern of a mounted app.
pub(crate) const MOUNT: &str = "rails-mount";
/// The deepest block that the reader follows.
const DEPTH: usize = 64;

/// One route.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    pub method: &'static str,
    pub path: String,
    /// The controller as a path (`admin/orders`), or `None`.
    pub controller: Option<String>,
    pub action: Option<String>,
    pub place: Place,
}

/// One `mount`: the constant (`Accounts::Engine`) or `None`, and the
/// path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Mount {
    pub target: Option<String>,
    pub path: String,
    pub place: Place,
}

/// What the routes of one App give.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Drawn {
    pub routes: Vec<Route>,
    pub mounts: Vec<Mount>,
    pub entries: Vec<NotLookedFor>,
    /// The module of an engine (`Accounts` of `Accounts::Engine.routes`).
    pub module: Option<String>,
}

/// One file of routes with the blocks of its calls.
struct Source<'a> {
    path: &'a str,
    file: &'a DslFile,
    children: Vec<Vec<usize>>,
    roots: Vec<usize>,
}

impl<'a> Source<'a> {
    fn new(path: &'a str, file: &'a DslFile) -> Self {
        let mut children = vec![Vec::new(); file.calls.len()];
        let mut roots = Vec::new();
        for (at, call) in file.calls.iter().enumerate() {
            match call.parent {
                Some(parent) => children[parent as usize].push(at),
                None => roots.push(at),
            }
        }
        Source {
            path,
            file,
            children,
            roots,
        }
    }
}

/// The state of one expansion.
pub(crate) struct Draw<'a> {
    sources: Vec<Source<'a>>,
    /// The files of `draw :name`, by name, as indexes of `sources`.
    named: BTreeMap<String, usize>,
    concerns: BTreeMap<String, (usize, usize)>,
    rules: &'a Inflections,
    budget: Budget,
    /// The files and concerns that are open now: no loop.
    open: Vec<String>,
    out: Drawn,
}

/// The routes of the main file and of the files of `draw`.
pub(crate) fn draw(
    main: (&str, &DslFile),
    named: &[(String, String, DslFile)],
    rules: &Inflections,
) -> Drawn {
    let mut sources = vec![Source::new(main.0, main.1)];
    let mut by_name = BTreeMap::new();
    for (name, path, file) in named {
        by_name.insert(name.clone(), sources.len());
        sources.push(Source::new(path, file));
    }
    let mut concerns = BTreeMap::new();
    for (at, source) in sources.iter().enumerate() {
        for (index, call) in source.file.calls.iter().enumerate() {
            if call.method == "concern"
                && call.block
                && call.receiver.is_none()
                && let Some(name) = call.args.first().and_then(word)
            {
                concerns.entry(name).or_insert((at, index));
            }
        }
    }
    let mut state = Draw {
        sources,
        named: by_name,
        concerns,
        rules,
        budget: Budget::default(),
        open: vec![main.0.to_owned()],
        out: Drawn::default(),
    };
    let scope = Scope::default();
    for root in state.sources[0].roots.clone() {
        let call = &state.sources[0].file.calls[root];
        if call.method == "draw" && call.block {
            if state.out.module.is_none() {
                state.out.module = call.receiver.as_deref().and_then(engine_module);
            }
            let list = state.sources[0].children[root].clone();
            state.block(0, &list, &scope, 0);
        }
    }
    state
        .out
        .entries
        .extend(state.budget.entry(ROUTE, Place::file(main.0)));
    state.out
}

/// The module of an engine from the receiver of `draw`:
/// `Accounts::Engine.routes` gives `Accounts`.
fn engine_module(receiver: &str) -> Option<String> {
    let engine = receiver.strip_suffix(".routes")?;
    let module = engine.strip_suffix("::Engine")?;
    let plain = !module.is_empty()
        && module.split("::").all(|segment| {
            segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        });
    plain.then(|| module.trim_start_matches("::").to_owned())
}

/// The text of a symbol or a string.
pub(crate) fn word(arg: &Arg) -> Option<String> {
    match arg {
        Arg::Sym(text) | Arg::Str(text) => Some(text.clone()),
        _ => None,
    }
}

/// The text of a path: `…` for each part that is not a fixed text (D656).
pub(crate) fn path_text(arg: &Arg) -> String {
    match arg {
        Arg::Sym(text) | Arg::Str(text) | Arg::Open(text) => text.clone(),
        _ => HOLE.to_string(),
    }
}

/// The value of an option `key:` of a call.
pub(crate) fn option<'b>(args: &'b [Arg], key: &str) -> Option<&'b Arg> {
    args.iter().find_map(|arg| match arg {
        Arg::Pair(name, value) if matches!(&**name, Arg::Sym(k) if k == key) => Some(&**value),
        _ => None,
    })
}

/// The words of a symbol, a string or a list of them.
pub(crate) fn words(arg: &Arg) -> Vec<String> {
    match arg {
        Arg::List(items) => items.iter().filter_map(word).collect(),
        other => word(other).into_iter().collect(),
    }
}

/// The calls that add no route and hold no route: the helpers of the
/// routes.
const HELPERS: [&str; 2] = ["direct", "resolve"];

/// The scope of a file of `draw` and of a concern: their code is not in the
/// block of `with_options`.
fn without_options(scope: &Scope) -> Scope {
    Scope {
        options: Options::default(),
        ..scope.clone()
    }
}

impl Draw<'_> {
    fn place(&self, source: usize, index: usize) -> Place {
        let source = &self.sources[source];
        Place::line(source.path, source.file.calls[index].line)
    }

    fn entry(&mut self, text: &str, source: usize, index: usize) {
        let place = self.place(source, index);
        self.out.entries.push(entry(text, Some(place)));
    }

    /// The calls of a block in a scope.
    fn block(&mut self, source: usize, list: &[usize], scope: &Scope, depth: usize) {
        if depth > DEPTH {
            self.budget.steps(usize::MAX);
            return;
        }
        for index in list {
            if !self.budget.steps(1) {
                return;
            }
            self.call(source, *index, scope, depth);
        }
    }

    fn call(&mut self, source: usize, index: usize, scope: &Scope, depth: usize) {
        let call = &self.sources[source].file.calls[index];
        let inner = self.sources[source].children[index].clone();
        let (method, block, param) = (call.method.clone(), call.block, call.param.clone());
        let Some(args) = scope.options.of(call.receiver.as_deref(), &call.args) else {
            // A loop (`%w[a b].each do`) holds routes; another call with a
            // receiver adds none.
            self.block(source, &inner, scope, depth + 1);
            return;
        };
        if let Some(verb) = verbs::verb(&method) {
            self.verb(source, index, verb, &args, scope);
            return;
        }
        match method.as_str() {
            "root" => self.root(source, index, &args, scope),
            "resources" | "resource" => {
                self.resources(
                    source,
                    index,
                    method == "resources",
                    &args,
                    &inner,
                    scope,
                    depth,
                );
            }
            "namespace" | "scope" | "controller" | "constraints" | "defaults" | "nested"
            | "shallow" | "member" | "collection" => {
                let next = scope.enter(&method, &args);
                self.block(source, &inner, &next, depth + 1);
            }
            "with_options" => {
                let next = Scope {
                    options: scope.options.enter(param.as_deref(), args),
                    ..scope.clone()
                };
                self.block(source, &inner, &next, depth + 1);
            }
            "concern" => {}
            "concerns" => {
                for name in args.iter().flat_map(words) {
                    self.concern(&name, scope, depth);
                }
            }
            "mount" => self.mount(source, index, &args, scope),
            "draw" => {
                if let Some(name) = args.first().and_then(word)
                    && let Some(at) = self.named.get(&name).copied()
                {
                    let path = self.sources[at].path.to_owned();
                    if !self.open.contains(&path) {
                        self.open.push(path);
                        let roots = self.sources[at].roots.clone();
                        self.block(at, &roots, &without_options(scope), depth + 1);
                        self.open.pop();
                    }
                }
            }
            name if HELPERS.contains(&name) => {}
            _ if block => self.block(source, &inner, scope, depth + 1),
            _ => self.entry(GEM_ROUTES, source, index),
        }
    }

    /// The routes of a concern where a resource or `concerns` uses it.
    fn concern(&mut self, name: &str, scope: &Scope, depth: usize) {
        let Some((source, index)) = self.concerns.get(name).copied() else {
            return;
        };
        let key = format!("concern {name}");
        if self.open.contains(&key) {
            return;
        }
        self.open.push(key);
        let inner = self.sources[source].children[index].clone();
        self.block(source, &inner, &without_options(scope), depth + 1);
        self.open.pop();
    }

    /// The entry of a path with a part that is not fixed, one for each line.
    fn not_fixed(&mut self, path: &str, place: &Place) {
        if path.contains(HOLE) {
            let found = entry(PATH_NOT_FIXED, Some(place.clone()));
            if self.out.entries.last() != Some(&found) {
                self.out.entries.push(found);
            }
        }
    }

    fn push(&mut self, route: Route) {
        self.not_fixed(&route.path, &route.place);
        if self.budget.item(route.path.len() + route.method.len() + 1) {
            self.out.routes.push(route);
        }
    }
}

#[cfg(test)]
mod options_tests;
#[cfg(test)]
mod tests;
