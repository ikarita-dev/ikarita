use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{NotLookedFor, Place};

use super::answers::answers;
use super::{Added, Drawn, Included};
use crate::entries::{NOT_ON_MAP, PATH_NOT_FIXED, entry};
use crate::look::{Look, Object};
use crate::parse::{Act, Call, Expr, HOLE};

pub(crate) const FASTAPI: &str = "fastapi-route";
pub(crate) const FLASK: &str = "flask-route";

/// The most prefixes of one router: a router that many calls include.
const PREFIXES: usize = 200;

/// The objects that hold routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    FastApi,
    Router,
    Flask,
    Blueprint,
}

impl Kind {
    fn is_app(self) -> bool {
        matches!(self, Kind::FastApi | Kind::Flask)
    }

    fn pattern(self) -> &'static str {
        match self {
            Kind::FastApi | Kind::Router => FASTAPI,
            Kind::Flask | Kind::Blueprint => FLASK,
        }
    }

    /// The path of two parts: FastAPI writes them side by side, and Flask
    /// puts one `/` between them.
    fn join(self, prefix: &str, path: &str) -> String {
        match self {
            Kind::FastApi | Kind::Router => format!("{prefix}{path}"),
            Kind::Flask | Kind::Blueprint if prefix.is_empty() => path.to_owned(),
            Kind::Flask | Kind::Blueprint if path.is_empty() => prefix.to_owned(),
            Kind::Flask | Kind::Blueprint => format!(
                "{}/{}",
                prefix.trim_end_matches('/'),
                path.trim_start_matches('/')
            ),
        }
    }
}

/// What a call makes; `None` for each other call. A class of the app with
/// such a base counts.
pub(crate) fn kind(look: &Look<'_>, path: &str, call: &Call) -> Option<Kind> {
    let of = |name: &str| match name.rsplit('.').next().unwrap_or_default() {
        "FastAPI" => Some(Kind::FastApi),
        "APIRouter" => Some(Kind::Router),
        "Flask" => Some(Kind::Flask),
        "Blueprint" | "APIBlueprint" => Some(Kind::Blueprint),
        _ => None,
    };
    let last = call.last();
    if !last.starts_with(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    of(last).or_else(|| {
        let roots = look.roots(path, &call.name);
        roots.iter().find_map(|root| of(root))
    })
}

/// One call that puts a router or a blueprint in an app or in another one.
struct Link {
    parent: Object,
    /// The prefix that the call gives.
    prefix: Option<String>,
    place: Place,
}

/// The apps, the routers and the blueprints of a run, and how they hang
/// together.
struct Graph<'l, 'r> {
    look: &'l Look<'r>,
    links: BTreeMap<Object, Vec<Link>>,
    memory: HashMap<Object, Vec<String>>,
    /// The entries of the prefixes that are not fixed texts.
    entries: Vec<NotLookedFor>,
}

impl Graph<'_, '_> {
    fn kind(&self, object: &Object) -> Option<Kind> {
        kind(self.look, &object.path, self.look.maker(object)?)
    }

    /// The prefix that an object gives to its own routes.
    fn own(&self, object: &Object) -> String {
        let maker = self.look.maker(object);
        let prefix = maker.and_then(|call| call.of(&["prefix", "url_prefix"]));
        prefix.map_or_else(String::new, |prefix| {
            self.look.text(&object.path, prefix, object.line)
        })
    }

    /// Each start of the path of the routes of an object.
    fn prefixes(&mut self, object: &Object) -> Vec<String> {
        if let Some(found) = self.memory.get(object) {
            return found.clone();
        }
        // A cycle of routers finds this answer.
        self.memory.insert(object.clone(), Vec::new());
        let Some(kind) = self.kind(object) else {
            return Vec::new();
        };
        let own = self.own(object);
        let links = self.links.remove(object).unwrap_or_default();
        let mut found: Vec<String> = Vec::new();
        for link in &links {
            if link.prefix.as_ref().is_some_and(|text| text.contains(HOLE)) {
                let place = link.place.clone();
                self.entries.push(entry(PATH_NOT_FIXED, Some(place)));
            }
            for start in self.prefixes(&link.parent) {
                let path = match kind {
                    // The prefix of the call wins over the own one.
                    Kind::Blueprint => {
                        let prefix = link.prefix.as_deref().unwrap_or(&own);
                        kind.join(&start, prefix)
                    }
                    _ => format!("{start}{}{own}", link.prefix.as_deref().unwrap_or("")),
                };
                if found.len() < PREFIXES && !found.contains(&path) {
                    found.push(path);
                }
            }
        }
        if own.contains(HOLE) || (links.is_empty() && !kind.is_app()) {
            let place = Place::line(&object.path, object.line);
            self.entries.push(entry(PATH_NOT_FIXED, Some(place)));
        }
        if links.is_empty() {
            found.push(if kind.is_app() {
                own
            } else {
                format!("/{HOLE}{own}")
            });
        }
        self.memory.insert(object.clone(), found.clone());
        found
    }
}

/// For each App and framework, its app when it has only one.
pub(crate) type OnlyApps = HashMap<(usize, &'static str), Option<Object>>;

pub(crate) fn only_apps(look: &Look<'_>, kept: &[&str]) -> OnlyApps {
    let mut found = OnlyApps::new();
    for path in kept {
        for set in look.file(path).map_or(&[][..], |file| &file.web.sets) {
            // A parameter is no app of its own.
            if let Expr::Call(call) = &set.value
                && (!set.choice || !call.args.is_empty())
                && let Some(kind) = kind(look, path, call).filter(|kind| kind.is_app())
            {
                let object = Object {
                    path: (*path).to_owned(),
                    name: set.name.clone(),
                    line: set.line,
                };
                found
                    .entry((look.app(path), kind.pattern()))
                    .and_modify(|only| *only = None)
                    .or_insert(Some(object));
            }
        }
    }
    found
}

/// The routes of FastAPI and Flask of the kept files.
pub(crate) fn draw(look: &Look<'_>, kept: &[&str], drawn: &mut Drawn) {
    let mut graph = Graph {
        look,
        links: BTreeMap::new(),
        memory: HashMap::new(),
        entries: Vec::new(),
    };
    let is = |path: &str, call: &Call| kind(look, path, call).is_some();
    let acts = || {
        kept.iter().flat_map(|path| {
            let acts = look.file(path).map_or(&[][..], |file| &file.web.acts);
            acts.iter().map(move |act| (*path, act))
        })
    };
    let only = only_apps(look, kept);
    // `def init_app(app):` says no type: it is the one app of the App.
    let objects = |path: &str, call: &Call, kind: Kind| {
        let object = Expr::Name(call.object().to_owned());
        let found = look.objects(path, &object, call.line, &is);
        if found.is_empty() && matches!(call.object(), "app" | "application" | "self.app") {
            let only = only.get(&(look.app(path), kind.pattern()));
            return only.and_then(Clone::clone).into_iter().collect();
        }
        found
    };
    for (path, Act { call, .. }) in acts() {
        let (child, prefix, kind) = match call.last() {
            "include_router" => (call.at(0, &["router"]), call.of(&["prefix"]), Kind::FastApi),
            "register_blueprint" => (
                call.at(0, &["blueprint"]),
                call.of(&["url_prefix"]),
                Kind::Flask,
            ),
            "mount" => (call.at(1, &["app"]), call.at(0, &["path"]), Kind::FastApi),
            _ => continue,
        };
        let parents = objects(path, call, kind);
        let Some(child) = child.filter(|_| !parents.is_empty()) else {
            continue;
        };
        let children = look.objects(path, child, call.line, &is);
        // A static folder is a part of its own (32b), and an app of another
        // library has no route that the map reads.
        if children.is_empty() && call.last() != "mount" {
            drawn.package(Place::line(path, call.line));
        }
        for parent in &parents {
            for child in &children {
                if child == parent {
                    continue;
                }
                drawn.included.push(Included {
                    router: child.clone(),
                    call: added_to(parent, path, call),
                });
                graph.links.entry(child.clone()).or_default().push(Link {
                    parent: parent.clone(),
                    prefix: prefix.map(|prefix| look.text(path, prefix, call.line)),
                    place: Place::line(path, call.line),
                });
            }
        }
    }
    let mut added = BTreeSet::new();
    for (path, act) in acts() {
        let call = &act.call;
        if is_of_package(act) && added.insert(path) {
            drawn.package(Place::line(path, call.line));
        }
        if !is_route(call.last()) {
            continue;
        }
        // Only Flask has these two names.
        let kind = match call.last() {
            "route" | "add_url_rule" => Kind::Flask,
            _ => Kind::FastApi,
        };
        for object in objects(path, call, kind) {
            let Some(kind) = graph.kind(&object) else {
                continue;
            };
            let starts = graph.prefixes(&object);
            let from = Place::line(path, call.line);
            let rule = call.at(0, &["path", "rule"]);
            let rule = rule.map_or_else(String::new, |rule| look.text(path, rule, call.line));
            drawn.check(&rule, from.clone());
            drawn.entries.append(&mut graph.entries);
            let answers = answers(look, path, act, kind);
            if answers.is_empty() {
                drawn.entries.push(entry(NOT_ON_MAP, Some(from)));
                continue;
            }
            let app = look.app(path);
            let to = added_to(&object, path, call);
            for start in &starts {
                let mut whole = kind.join(start, &rule);
                if !whole.starts_with('/') {
                    whole.insert(0, '/');
                }
                for (method, place) in &answers {
                    let methods = std::slice::from_ref(method);
                    drawn.route(app, kind.pattern(), methods, &whole, place, Some(&to));
                }
            }
        }
    }
}

fn added_to(to: &Object, path: &str, call: &Call) -> Added {
    Added {
        to: to.clone(),
        name: call.object().to_owned(),
        path: path.to_owned(),
        line: call.line,
    }
}

/// True for a route that Flask-RESTful or Flask-AppBuilder adds: its path is
/// in the code, but the package gives the rest.
fn is_of_package(act: &Act) -> bool {
    let call = &act.call;
    match call.last() {
        "expose" => act.def.is_some(),
        last if last.ends_with("_resource") => {
            matches!(call.args.as_slice(), [Expr::Name(_), Expr::Text(_), ..])
        }
        _ => false,
    }
}

fn is_route(last: &str) -> bool {
    matches!(
        last,
        "get"
            | "post"
            | "put"
            | "patch"
            | "delete"
            | "options"
            | "head"
            | "trace"
            | "api_route"
            | "route"
            | "websocket"
            | "add_api_route"
            | "add_api_websocket_route"
            | "add_url_rule"
    )
}
