use std::collections::BTreeMap;

use ikarita_model::{Budget, NotLookedFor, Place};

use crate::entries::{PACKAGE_ROUTES, PATH_NOT_FIXED, entry};
use crate::look::{Look, Object};
use crate::parse::{Class, Expr, HOLE};

mod answers;
pub(crate) mod django;
pub(crate) mod drf;
mod lists;
mod rules;
mod starts;
mod views;
pub(crate) mod web;

/// One route (32f, D631).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Route {
    /// `GET`, `WS`, or `ANY` for each method.
    pub method: String,
    /// The path as the framework writes it, with `…` for each part that is
    /// not a fixed text (D650).
    pub path: String,
    pub pattern: &'static str,
    /// The line of the code that answers it.
    pub place: Place,
    /// Where the code adds it to an app or to a router (33k).
    pub added: Option<Added>,
    /// The files of routes that Django goes through, from the one that the
    /// settings name (33m).
    pub files: Vec<String>,
    /// The class of the view, when a class answers it (33m).
    pub view: Option<Seen>,
}

/// The class of a view, and the action of the REST framework that the address
/// has: `list`, `archive`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    pub class: Place,
    pub action: Option<String>,
}

/// One call on an app or on a router: `app.get(…)`, `app.include_router(…)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Added {
    /// The app or the router.
    pub to: Object,
    /// Its name at the call.
    pub name: String,
    pub path: String,
    pub line: u32,
}

/// A router that a call puts in an app or in another router.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Included {
    pub router: Object,
    pub call: Added,
}

/// The routes of a run, with one budget for each App.
#[derive(Default)]
pub(crate) struct Drawn {
    pub routes: Vec<Route>,
    pub entries: Vec<NotLookedFor>,
    pub included: Vec<Included>,
    /// The files of routes that the walk of Django is in.
    pub files: Vec<String>,
    /// The class of the view of the next route.
    pub view: Option<Seen>,
    pub budgets: BTreeMap<(usize, &'static str), Budget>,
}

impl Drawn {
    pub(crate) fn budget(&mut self, app: usize, pattern: &'static str) -> &mut Budget {
        self.budgets.entry((app, pattern)).or_default()
    }

    /// The entry of a text with a part that is not fixed, one time for each
    /// line that has it: a prefix gives one entry, not one for each of its
    /// routes (D670).
    pub(crate) fn check(&mut self, text: &str, place: Place) {
        if text.contains(HOLE) {
            self.entries.push(entry(PATH_NOT_FIXED, Some(place)));
        }
    }

    /// Adds a route for each method.
    pub(crate) fn route(
        &mut self,
        app: usize,
        pattern: &'static str,
        methods: &[String],
        path: &str,
        place: &Place,
        added: Option<&Added>,
    ) {
        for method in methods {
            let cost = method.len() + path.len() + 1;
            if !self.budget(app, pattern).item(cost) {
                return;
            }
            self.routes.push(Route {
                method: method.clone(),
                path: path.to_owned(),
                pattern,
                place: place.clone(),
                added: added.cloned(),
                files: self.files.clone(),
                view: self.view.clone(),
            });
        }
    }

    pub(crate) fn package(&mut self, place: Place) {
        self.entries.push(entry(PACKAGE_ROUTES, Some(place)));
    }
}

/// The methods of a list in the code: `…` when the text does not say them.
pub(crate) fn methods(look: &Look<'_>, path: &str, value: &Expr, line: u32) -> Vec<String> {
    if let Expr::Name(name) = value
        && let Some((to, set)) = look.value(path, name, line)
        && let Expr::List(_) = &set.value
    {
        return methods(look, &to, &set.value, set.line);
    }
    let mut found: Vec<String> = Vec::new();
    for item in value.items() {
        let method = look.text(path, item, line).to_ascii_uppercase();
        if !found.contains(&method) {
            found.push(method);
        }
    }
    found
}

/// The methods that a class declares itself, each with its line.
pub(crate) fn own_methods(class: &Class) -> Vec<(String, u32)> {
    class
        .methods
        .iter()
        .filter(|method| {
            matches!(
                method.name.as_str(),
                "get" | "post" | "put" | "patch" | "delete"
            )
        })
        .map(|method| (method.name.to_ascii_uppercase(), method.line))
        .collect()
}

#[cfg(test)]
mod django_tests;
#[cfg(test)]
mod list_tests;
#[cfg(test)]
pub(crate) mod tests;
