use ikarita_model::{Place, ReaderError};

use super::super::{ViewName, methods};
use super::scope::{Scope, joined};
use super::{Laravel, Target, plain_parameters, resources, slashed};
use crate::entries::PACKAGE_ROUTES;
use crate::parse::{Base, HOLE, Link, Value};

/// The verbs of the class `Route` with a path and a target.
const VERBS: [&str; 7] = ["get", "post", "put", "patch", "delete", "options", "query"];
/// The calls that change the routes around them.
const ATTRIBUTES: [&str; 3] = ["prefix", "namespace", "controller"];
/// The calls of the class `Route` that add no route.
const HELPERS: [&str; 33] = [
    "as",
    "can",
    "domain",
    "middleware",
    "missing",
    "name",
    "scopeBindings",
    "where",
    "withoutMiddleware",
    "withoutScopedBindings",
    "whereNumber",
    "whereAlpha",
    "whereAlphaNumeric",
    "whereUuid",
    "whereUlid",
    "whereIn",
    "redirect",
    "permanentRedirect",
    "pattern",
    "patterns",
    "model",
    "bind",
    "macro",
    "aliasMiddleware",
    "middlewareGroup",
    "pushMiddlewareToGroup",
    "prependMiddlewareToGroup",
    "resourceVerbs",
    "singularResourceParameters",
    "resourceParameters",
    "has",
    "is",
    "current",
];

impl Laravel<'_> {
    /// The calls of the class `Route`: its attributes, then a group, a verb
    /// or a resource.
    pub(super) fn registrar(
        &mut self,
        file: &str,
        links: &[Link],
        scope: &Scope,
    ) -> Result<(), ReaderError> {
        // The attributes before a group. Before a verb, `prefix` goes in
        // front of the prefix of the group, as in Laravel; before a resource
        // it does nothing.
        let mut inner = scope.clone();
        let mut front = String::new();
        for (at, link) in links.iter().enumerate() {
            let place = Place::line(file, link.line);
            let name = link.name.as_str();
            let after = &links[at + 1..];
            if ATTRIBUTES.contains(&name) {
                if let Some(value) = link.arg(0, "value").or_else(|| link.arg(0, name)) {
                    inner.with(name, value);
                    if name == "prefix" {
                        front = value.open();
                    }
                }
                continue;
            }
            if name == "group" {
                let (attributes, body) = match link.args.as_slice() {
                    [only] => (None, &only.value),
                    [attributes, body, ..] => (Some(&attributes.value), &body.value),
                    [] => return Ok(()),
                };
                for name in ATTRIBUTES {
                    if let Some(value) = attributes.and_then(|list| list.key(name)) {
                        inner.with(name, value);
                    }
                }
                self.load(file, body, &inner)?;
                return Ok(());
            }
            let verb = VERBS.contains(&name);
            if verb
                || matches!(
                    name,
                    "any" | "match" | "view" | "inertia" | "livewire" | "fallback"
                )
            {
                let shift = usize::from(name == "match");
                let list = match name {
                    "any" => methods(None),
                    "match" => methods(link.arg(0, "methods")),
                    _ if verb => vec![name.to_ascii_uppercase()],
                    _ => vec!["GET".to_owned()],
                };
                let mut path = if name == "fallback" {
                    "*".to_owned()
                } else {
                    link.arg(shift, "uri").map_or(HOLE.to_string(), Value::open)
                };
                let last = if name == "fallback" { 0 } else { shift + 1 };
                let action = link.arg(last, "action");
                let target = match name {
                    "livewire" => component(action),
                    "view" | "inertia" => Target::App,
                    _ => {
                        let uses = after.iter().find(|link| link.is("uses"));
                        inner.target(uses.and_then(|link| link.arg(0, "action")).or(action))
                    }
                };
                self.views(name, action, &place);
                path = joined(&scope.prefix, &path);
                path = joined(&front, &path);
                for later in after.iter().filter(|link| link.is("prefix")) {
                    path = joined(
                        &later.arg(0, "prefix").map_or(HOLE.to_string(), Value::open),
                        &path,
                    );
                }
                self.add(&list, &path, &target, &place);
                return Ok(());
            }
            if resources::is_resource(name) {
                self.resource(link, after, &place, scope);
                return Ok(());
            }
            if HELPERS.contains(&name) {
                if name.to_ascii_lowercase().ends_with("redirect") {
                    return Ok(());
                }
                continue;
            }
            // A macro, for example of a package.
            if at == 0 && name.to_ascii_lowercase().ends_with("routes") {
                self.entry(PACKAGE_ROUTES, place);
            }
            return Ok(());
        }
        Ok(())
    }

    /// The views that a route shows with no controller.
    fn views(&mut self, name: &str, action: Option<&Value>, place: &Place) {
        let mut add = |view| self.out.views.push((view, place.clone()));
        match (name, action) {
            ("view", Some(view)) => {
                view.text()
                    .map(|t| ViewName::Blade(t.to_owned()))
                    .into_iter()
                    .for_each(add);
            }
            ("inertia", Some(page)) => {
                page.text()
                    .map(|t| ViewName::Inertia(t.to_owned()))
                    .into_iter()
                    .for_each(add);
            }
            (_, Some(Value::Closure(body))) => {
                for value in body {
                    let Value::Chain(chain) = value else { continue };
                    let Some(first) = chain.links.first() else {
                        continue;
                    };
                    let Some(text) = first.arg(0, "view").and_then(Value::text) else {
                        continue;
                    };
                    let class = match &chain.base {
                        Base::Class(name) => name.rsplit('\\').next().unwrap_or(name),
                        _ => "",
                    };
                    let view = match (class, first.name.as_str()) {
                        ("", "view") | ("View", "make") => ViewName::Blade(text.to_owned()),
                        ("", "inertia") | ("Inertia", "render") => {
                            ViewName::Inertia(text.to_owned())
                        }
                        _ => continue,
                    };
                    add(view);
                }
            }
            _ => {}
        }
    }

    pub(super) fn add(&mut self, list: &[String], path: &str, target: &Target, place: &Place) {
        let path = plain_parameters(&slashed(path));
        self.out.route(list, &path, target, place);
    }
}

/// The target of `Route::livewire` and of `Volt::route`.
pub(super) fn component(action: Option<&Value>) -> Target {
    match action {
        Some(Value::Class(class)) => Target::Class(class.clone(), None),
        Some(action) => action
            .text()
            .map_or(Target::App, |name| Target::Component(name.to_owned())),
        None => Target::App,
    }
}
