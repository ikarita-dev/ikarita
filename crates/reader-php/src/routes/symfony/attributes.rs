use ikarita_model::Place;

use super::config::paths;
use super::{Symfony, Target, below, methods};
use crate::entries::{COMMENT_ROUTES, PACKAGE_ROUTES};
use crate::parse::{Attribute, HOLE, REST_BUNDLE, Value, argument};
use crate::paths::at_or_below;

/// The full names of the attribute of a route.
const ROUTES: [&str; 3] = [
    "Symfony\\Component\\Routing\\Attribute\\Route",
    "Symfony\\Component\\Routing\\Annotation\\Route",
    "Sensio\\Bundle\\FrameworkExtraBundle\\Configuration\\Route",
];

/// The method in the name of an attribute of `FOSRestBundle`.
fn rest(attribute: &Attribute) -> Option<&str> {
    attribute.name.strip_prefix(REST_BUNDLE).filter(|name| {
        [
            "Get", "Post", "Put", "Patch", "Delete", "Head", "Options", "Route",
        ]
        .contains(name)
    })
}

fn is_route(attribute: &Attribute) -> bool {
    ROUTES.contains(&attribute.name.as_str()) || rest(attribute).is_some()
}

/// The paths of the attribute, one for each locale, with their locale.
fn located(attribute: Option<&Attribute>) -> Vec<(Option<String>, String)> {
    let path = attribute.and_then(|attribute| argument(&attribute.args, 0, "path"));
    match path {
        Some(Value::List(items)) => items
            .iter()
            .map(|item| (item.key.clone(), item.value.open()))
            .collect(),
        other => paths(other).into_iter().map(|path| (None, path)).collect(),
    }
}

impl Symfony<'_> {
    /// The routes of the attributes of the kept files (31e).
    pub(super) fn attributes(&mut self, mine: &[&str]) {
        let mut package = false;
        for path in mine {
            let comment = self.files.code(path).and_then(|file| file.comment_route);
            if let Some(line) = comment {
                self.entry(COMMENT_ROUTES, Place::line(path, line));
            }
            let Some(file) = self.files.code(path) else {
                continue;
            };
            let api = file.decls.iter().flat_map(|decl| &decl.attributes);
            let api = api
                .filter(|attribute| attribute.name.starts_with("ApiPlatform\\"))
                .map(|attribute| attribute.line)
                .next();
            // Symfony reads the first class of a file.
            let Some(decl) = file.decls.first().filter(|decl| !decl.is_abstract).cloned() else {
                continue;
            };
            if let Some(line) = api.filter(|_| !package) {
                package = true;
                self.entry(PACKAGE_ROUTES, Place::line(path, line));
            }
            let routes: Vec<&Attribute> = decl.attributes.iter().filter(|a| is_route(a)).collect();
            if routes.is_empty() {
                continue;
            }
            let class = routes.iter().find(|a| a.method.is_none()).copied();
            let mut on_methods: Vec<&Attribute> = routes
                .iter()
                .filter(|a| a.method.is_some())
                .copied()
                .collect();
            let mut outer = located(class);
            let mut around = class.and_then(|a| argument(&a.args, usize::MAX, "methods"));
            let action = decl.methods.iter().any(|method| method.name == "__invoke");
            if on_methods.is_empty() && action {
                // A class with one action: its attributes are its routes.
                on_methods = routes;
                outer = located(None);
                around = None;
            }
            let prefixes = self.prefixes(path);
            for route in on_methods {
                let own = argument(&route.args, usize::MAX, "methods");
                let mut list = match rest(route) {
                    Some(name) if name != "Route" => vec![name.to_ascii_uppercase()],
                    _ => methods(own.or(around)),
                };
                if let (Some(_), Some(more)) = (own, around) {
                    list.extend(methods(Some(more)));
                    list.sort();
                    list.dedup();
                }
                let target = Target::Class(decl.name.clone(), route.method.clone());
                let place = Place::line(path, route.line);
                for (locale, inner) in located(Some(route)) {
                    for (other, prefix) in &outer {
                        if locale.is_some() && other.is_some() && locale != *other {
                            continue;
                        }
                        for before in &prefixes {
                            let whole = below(before, &format!("{prefix}{inner}"));
                            self.out.route(&list, &whole, &target, &place);
                        }
                    }
                }
            }
        }
    }

    /// The prefixes that the configuration gives the controllers of a file:
    /// `…` for a file that no resource names, when there are resources
    /// (D652).
    fn prefixes(&self, path: &str) -> Vec<String> {
        let mut found: Vec<String> = self
            .resources
            .iter()
            .filter(|resource| {
                resource
                    .path
                    .as_deref()
                    .is_none_or(|folder| at_or_below(folder, path))
            })
            .flat_map(|resource| resource.prefixes.clone())
            .collect();
        found.sort();
        found.dedup();
        if found.is_empty() {
            let known = self.resources.is_empty() && !self.dynamic;
            found.push(if known {
                String::new()
            } else {
                HOLE.to_string()
            });
        }
        found
    }
}
