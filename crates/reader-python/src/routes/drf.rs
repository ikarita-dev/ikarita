use std::collections::BTreeMap;

use ikarita_model::Place;

use super::Seen;
use super::django::Walk;
use super::methods;
use super::rules::clean;
use super::views::{allowed, family};
use crate::entries::{NOT_ON_MAP, entry};
use crate::look::{Look, Object};
use crate::parse::{Call, Class, Expr, Function};

pub(crate) const DRF: &str = "drf-route";

/// The actions of the framework: the name, the method, and if the path has
/// the key of one item.
const ACTIONS: [(&str, &str, bool); 6] = [
    ("list", "GET", false),
    ("create", "POST", false),
    ("retrieve", "GET", true),
    ("update", "PUT", true),
    ("partial_update", "PATCH", true),
    ("destroy", "DELETE", true),
];

/// One `router.register("orders", OrderViewSet)`.
struct Registered<'r> {
    path: &'r str,
    call: &'r Call,
}

/// The routers of a run, each with what the code registers.
#[derive(Default)]
pub(crate) struct Routers<'r> {
    of: BTreeMap<Object, Vec<Registered<'r>>>,
    /// `router.registry.extend(orders.router.registry)`.
    more: BTreeMap<Object, Vec<Object>>,
}

/// True for a call that makes a router of the REST framework, also of a
/// class of the app with such a base (D672).
pub(super) fn is_router(look: &Look<'_>, path: &str, call: &Call) -> bool {
    let of = |name: &str| {
        matches!(
            name.rsplit('.').next(),
            Some("DefaultRouter" | "SimpleRouter")
        )
    };
    call.last().starts_with(|c: char| c.is_ascii_uppercase())
        && (of(&call.name) || look.roots(path, &call.name).iter().any(|root| of(root)))
}

impl<'r> Routers<'r> {
    pub(crate) fn new(look: &Look<'r>, kept: &[&'r str]) -> Self {
        let is = |path: &str, call: &Call| is_router(look, path, call);
        let mut routers = Routers::default();
        for path in kept {
            let acts = look.file(path).map_or(&[][..], |file| &file.web.acts);
            for act in acts {
                let call = &act.call;
                let objects = |name: &str| {
                    let name = Expr::Name(name.to_owned());
                    look.objects(path, &name, call.line, &is)
                };
                if call.last() == "register" && call.args.len() + call.named.len() > 1 {
                    for router in objects(call.object()) {
                        let list = routers.of.entry(router).or_default();
                        list.push(Registered { path, call });
                    }
                } else if let Some(object) = call.object().strip_suffix(".registry")
                    && let Some(Expr::Name(other)) = call.args.first()
                    && let Some(other) = other.strip_suffix(".registry")
                {
                    let others = objects(other);
                    for router in objects(object) {
                        let list = routers.more.entry(router).or_default();
                        list.extend(others.iter().cloned());
                    }
                }
            }
        }
        routers
    }

    /// The routers of the files of one App.
    pub(super) fn of_app(&self, look: &Look<'_>, app: usize) -> Vec<&Object> {
        let routers = self.of.keys();
        routers
            .filter(|router| look.app(&router.path) == app)
            .collect()
    }
}

/// The routes of one router below a prefix.
pub(super) fn draw_router(walk: &mut Walk<'_, '_, '_>, router: &Object, prefix: &str) {
    let mut todo = vec![router.clone()];
    let mut done: Vec<Object> = Vec::new();
    // `trailing_slash=False` of the router that has the address.
    let maker = walk.look.maker(router);
    let slash = match maker.and_then(|call| call.at(0, &["trailing_slash"])) {
        Some(Expr::Name(value)) if value == "False" => "",
        _ => "/",
    };
    // A router of the app itself can add routes of its own.
    let own = maker.and_then(|call| walk.look.class(&router.path, &call.name));
    if own.is_some_and(|(_, class)| !class.methods.is_empty()) {
        let place = Place::line(&router.path, router.line);
        walk.drawn.package(place);
    }
    while let Some(router) = todo.pop() {
        if done.contains(&router) {
            continue;
        }
        walk.drawn_routers.insert(router.clone());
        let routers = walk.routers;
        todo.extend(routers.more.get(&router).into_iter().flatten().cloned());
        for one in routers.of.get(&router).into_iter().flatten() {
            register(walk, one, prefix, slash);
        }
        done.push(router);
    }
}

fn register(walk: &mut Walk<'_, '_, '_>, one: &Registered<'_>, prefix: &str, slash: &str) {
    let look = walk.look;
    let (path, call) = (one.path, one.call);
    let from = Place::line(path, call.line);
    let rule = call
        .at(0, &["prefix"])
        .map_or_else(String::new, |rule| clean(&look.text(path, rule, call.line)));
    walk.drawn.check(&rule, from.clone());
    let class = match call.at(1, &["viewset"]) {
        Some(Expr::Name(name)) => look.class(path, name),
        _ => None,
    };
    let Some((to, class)) = class else {
        walk.drawn.entries.push(entry(NOT_ON_MAP, Some(from)));
        return;
    };
    let list = if rule.is_empty() {
        format!("/{}", prefix.trim_end_matches('/'))
    } else {
        format!("/{prefix}{rule}")
    };
    for route in routes(look, &to, class) {
        let whole = format!("{}{}{slash}", list.trim_end_matches('/'), route.path);
        let methods = std::slice::from_ref(&route.method);
        walk.drawn.view = Some(Seen {
            class: Place::line(&to, class.line),
            action: Some(route.action),
        });
        walk.drawn
            .route(walk.app, DRF, methods, &whole, &route.place, None);
    }
    walk.drawn.view = None;
}

/// One route of a view set, below the address that the router gives it.
struct Below {
    method: String,
    path: String,
    place: Place,
    action: String,
}

/// The routes of a view set: the actions that it declares, that a class of
/// the app gives it, or that a base of the framework gives.
fn routes(look: &Look<'_>, path: &str, class: &Class) -> Vec<Below> {
    let (family, outside) = family(look, path, class);
    let here = Place::line(path, class.line);
    let place = |from: &str, line: u32| {
        if from == path {
            Place::line(path, line)
        } else {
            here.clone()
        }
    };
    let key = lookup(look, &family);
    let mut found: Vec<Below> = Vec::new();
    for (action, method, one) in ACTIONS {
        let own = family.iter().find_map(|(from, class)| {
            let method = class.methods.iter().find(|m| m.name == action)?;
            Some(place(from, method.line))
        });
        let given = || {
            let gives = outside.iter().any(|base| gives(base, action));
            gives.then(|| here.clone())
        };
        if let Some(place) = own.or_else(given) {
            found.push(Below {
                method: method.to_owned(),
                path: if one {
                    format!("/{{{key}}}")
                } else {
                    String::new()
                },
                place,
                action: action.to_owned(),
            });
        }
    }
    for (from, class) in &family {
        for method in &class.methods {
            for route in more(look, from, class, method, &key) {
                let known = |other: &Below| other.method == route.0 && other.path == route.1;
                if !found.iter().any(known) {
                    found.push(Below {
                        method: route.0,
                        path: route.1,
                        place: place(from, method.line),
                        action: method.name.clone(),
                    });
                }
            }
        }
    }
    if let Some(allowed) = allowed(look, &family) {
        found.retain(|route| allowed.contains(&route.method));
    }
    found
}

/// The name of the key in the path of one item.
fn lookup(look: &Look<'_>, family: &[(String, &Class)]) -> String {
    let of = |name: &str| {
        family.iter().find_map(|(path, class)| {
            let field = class.fields.iter().find(|(field, _)| field == name);
            field.map(|(_, value)| look.text(path, value, class.line))
        })
    };
    of("lookup_url_kwarg")
        .or_else(|| of("lookup_field"))
        .unwrap_or_else(|| "pk".to_owned())
}

/// True when a class of the framework has an action.
fn gives(base: &str, action: &str) -> bool {
    match base.rsplit('.').next().unwrap_or_default() {
        "ModelViewSet" => true,
        "ReadOnlyModelViewSet" => matches!(action, "list" | "retrieve"),
        "ListModelMixin" => action == "list",
        "CreateModelMixin" => action == "create",
        "RetrieveModelMixin" => action == "retrieve",
        "UpdateModelMixin" => matches!(action, "update" | "partial_update"),
        "DestroyModelMixin" => action == "destroy",
        _ => false,
    }
}

/// The methods and the paths that `@action` gives a method, and
/// `@close.mapping.delete` with the path of the action `close`.
fn more(
    look: &Look<'_>,
    path: &str,
    class: &Class,
    method: &Function,
    key: &str,
) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for decorator in &method.decorators {
        if decorator.last() == "action" {
            let list = match decorator.at(0, &["methods"]) {
                Some(list) => methods(look, path, list, decorator.line),
                None => vec!["GET".to_owned()],
            };
            let whole = action_path(look, path, method, decorator, key);
            found.extend(list.into_iter().map(|verb| (verb, whole.clone())));
        } else if let Some((action, verb)) = decorator.name.split_once(".mapping.")
            && let Some(of) = class.methods.iter().find(|m| m.name == action)
            && let Some(call) = of.decorators.iter().find(|d| d.last() == "action")
        {
            let whole = action_path(look, path, of, call, key);
            found.push((verb.to_ascii_uppercase(), whole));
        }
    }
    found
}

/// The path of an action below its view set.
fn action_path(
    look: &Look<'_>,
    path: &str,
    method: &Function,
    decorator: &Call,
    key: &str,
) -> String {
    let last = decorator.of(&["url_path"]).map_or_else(
        || method.name.clone(),
        |value| clean(&look.text(path, value, decorator.line)),
    );
    let detail = decorator.at(1, &["detail"]);
    if matches!(detail, Some(Expr::Name(value)) if value == "True") {
        format!("/{{{key}}}/{last}")
    } else {
        format!("/{last}")
    }
}
