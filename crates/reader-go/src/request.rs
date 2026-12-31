//! The path of a request in a Go app (33e): the routes of the Go libraries
//! with their joined prefixes, and the steps from each handler to the
//! functions, the templates, the scripts and the tables that it can reach.

use std::cell::OnceCell;
use std::collections::BTreeSet;

use ikarita_model::{
    EntryPoint, Interface, NotFollowed, NotLookedFor, Place, RouteGap, RouteStart, ServedFact,
    StableName, StepFact, TableFact,
};

mod folder_texts;
mod gorm;
mod handlers;
mod helpers;
mod index;
mod outline;
mod reach;
mod routers;
mod templates;
mod texts;
mod values;
mod words;

pub(crate) use folder_texts::open_texts;
pub(crate) use outline::{Outline, outline};

use crate::package::ReadPackage;
use handlers::Answer;
use helpers::test_helpers;
use index::Index;
use reach::Reach;
use routers::Routers;
use templates::{Files, Templates};
use values::Values;

/// The entry of a file with more steps than the outline keeps.
const OVER_STEPS: &str = "Go files with functions over the limit of the map";

/// The entry of a table whose name is not fixed.
const OPEN_TABLE: &str = "SQL with a table name that is not a fixed text";

/// The entry of a template whose name is not fixed.
const OPEN_TEMPLATE: &str = "Go templates whose name is not a fixed text";

/// The entry of the routes on a router type that the App makes itself.
const OWN_ROUTER: &str = "Go routes on a router type of the app";

/// The entry of the functions that a router runs around its routes.
const MIDDLEWARE: &str = "Go middleware that a router runs for a group of routes";

/// What the path of a request gives.
#[derive(Debug, Default)]
pub(crate) struct RequestFacts {
    pub starts: Vec<RouteStart>,
    pub steps: Vec<StepFact>,
    pub tables: Vec<TableFact>,
    pub all_tables: Vec<String>,
    pub entries: Vec<NotLookedFor>,
    /// What the list of the addresses of a file can miss.
    pub can_miss: Option<String>,
    /// The files with a route on a router type of the App (33e).
    pub unread: Vec<String>,
    pub helpers: Vec<StableName>,
}

impl RequestFacts {
    /// The sentence for each module with code that a request passes (D875).
    /// `modules` are the names of the modules with their files. A module
    /// names only the routes of its own packages.
    pub(crate) fn not_followed(
        &self,
        packages: &[ReadPackage],
        modules: impl Iterator<Item = (StableName, BTreeSet<String>)>,
    ) -> Vec<NotFollowed> {
        let Some(text) = &self.can_miss else {
            return Vec::new();
        };
        let starts = self.starts.iter().map(|own| own.place.path.as_str());
        let steps = self.steps.iter();
        let steps = steps.flat_map(|own| [own.from.path.as_str(), own.to.path.as_str()]);
        let passed: BTreeSet<&str> = starts.chain(steps).collect();
        let is_passed = |files: &BTreeSet<String>| files.iter().any(|own| passed.contains(&**own));
        modules
            .filter(|(_, files)| is_passed(files))
            .map(|(app, files)| {
                let own = packages.iter().filter(|package| {
                    let mut content = package.content.iter();
                    content.any(|(path, _)| files.contains(path))
                });
                let routers = other_routers(own);
                let mut gaps = Vec::new();
                if self.unread.iter().any(|path| files.contains(path)) {
                    gaps.push(RouteGap::Call);
                }
                let mut text = text.clone();
                if !routers.is_empty() {
                    text.push_str(&format!(
                        " The map does not read the routes of {}: many addresses can be missing.",
                        routers.join(" and ")
                    ));
                    gaps.push(RouteGap::Libraries(routers));
                }
                if gaps.contains(&RouteGap::Call) {
                    text.push_str(
                        " It does not read the routes on a router type that the app makes itself.",
                    );
                }
                NotFollowed {
                    app,
                    ending: ".go".to_owned(),
                    text,
                    gaps,
                    unread: Vec::new(),
                }
            })
            .collect()
    }
}

/// The router libraries of these packages that the reader does not read.
fn other_routers<'p>(packages: impl Iterator<Item = &'p ReadPackage>) -> Vec<String> {
    let used = not_followed(packages).into_iter();
    used.filter_map(|own| own.strip_prefix("routes of "))
        .map(str::to_owned)
        .collect()
}

/// What the list of the addresses of a file can miss, in short sentences.
fn can_miss(middleware: bool) -> String {
    let around = if middleware {
        "the middleware of a router, "
    } else {
        ""
    };
    format!(
        "This list can miss an address. The map does not follow a call through {around}an interface of a library, a field or a list. It also does not follow a function that a library or a template calls, or a job or a goroutine that starts outside the request."
    )
}

/// The path of the requests. It also gives each route to its part as an
/// entry point.
pub(crate) fn request_facts(
    packages: &mut [ReadPackage],
    files: &[String],
    read: &dyn Fn(&str) -> Option<String>,
    served: &[ServedFact],
    folders: &[&str],
) -> RequestFacts {
    let mut facts = RequestFacts::default();
    let helpers = test_helpers(packages);
    let names = helpers.iter().map(|&at| packages[at].part.name.clone());
    facts.helpers = names.collect();
    let mut points: Vec<(usize, EntryPoint)> = Vec::new();
    let middleware;
    {
        let index = Index::new(packages);
        let values = Values::new(&index);
        let mut found = Routers::found(&values);
        // The routes of the server of a test are no routes of the App.
        let is_helper = |file: usize| helpers.contains(&index.files[file].package);
        found.routes.retain(|route| !is_helper(route.file));
        found.unread.retain(|file| !is_helper(*file));
        let unread = found.unread.iter();
        facts.unread = unread
            .map(|file| index.files[*file].path.to_owned())
            .collect();
        let own_types = facts.unread.iter();
        facts
            .entries
            .extend(own_types.map(|path| entry(OWN_ROUTER, Place::file(path))));
        let all: BTreeSet<&str> = files.iter().map(String::as_str).collect();
        let files = Files { all: &all, read };
        let templates = Templates::new(&files);
        let reach = Reach {
            values: &values,
            files: &files,
            templates: &templates,
            schema: OnceCell::new(),
            migrated: OnceCell::new(),
        };
        let mut answers: Vec<Answer> = Vec::new();
        for route in found.routes {
            let package = index.files[route.file].package;
            points.push((
                package,
                EntryPoint {
                    page: None,
                    interface: Interface::Rest,
                    label: route.label.clone(),
                    pattern: route.routes.pattern().to_owned(),
                    place: route.place.clone(),
                },
            ));
            facts.starts.push(RouteStart {
                owner: packages[package].part.name.clone(),
                label: route.label,
                way_in: route.way_in,
                through: route.through,
                place: route.place,
                to: route.answer.as_ref().map(|answer| reach.stop(answer.unit)),
            });
            answers.extend(route.answer);
        }
        let entries = found.entries.into_iter();
        facts
            .entries
            .extend(entries.map(|(text, place)| entry(text, place)));
        facts.entries.extend(found.over);
        if found.middleware && !answers.is_empty() {
            facts.entries.push(NotLookedFor {
                text: MIDDLEWARE.to_owned(),
                place: None,
            });
        }
        middleware = found.middleware;
        let pages = reach.reach(answers, &mut facts);
        let mut steps: BTreeSet<StepFact> = facts.steps.drain(..).collect();
        templates.steps(pages, served, folders, &mut steps);
        facts.steps = steps.into_iter().collect();
    }
    for package in packages.iter() {
        for (path, file) in &package.content {
            if file.outline.over {
                facts.entries.push(entry(OVER_STEPS, Place::file(path)));
            }
        }
    }
    if !facts.starts.is_empty() {
        facts.can_miss = Some(can_miss(middleware));
    }
    for (package, point) in points {
        packages[package].part.entry_points.push(point);
    }
    facts
}

/// Each fixed text that the path of a request can give.
pub(crate) fn texts() -> impl Iterator<Item = &'static str> {
    let routes = words::Routes::ALL
        .into_iter()
        .map(words::Routes::unreadable);
    let limits = words::NOT_FOLLOWED.iter().map(|own| own.1);
    [
        OVER_STEPS,
        OPEN_TABLE,
        OPEN_TEMPLATE,
        OWN_ROUTER,
        MIDDLEWARE,
    ]
    .into_iter()
    .chain(routes)
    .chain(limits)
}

/// The patterns of the routes (05c).
pub(crate) fn patterns() -> impl Iterator<Item = &'static str> {
    words::Routes::ALL.into_iter().map(words::Routes::pattern)
}

/// The entries of the libraries that the reader does not follow.
pub(crate) fn not_followed<'p>(
    packages: impl IntoIterator<Item = &'p ReadPackage>,
) -> Vec<&'static str> {
    let packages = packages.into_iter();
    let files = packages.flat_map(|package| &package.content);
    let imports = files.flat_map(|(_, file)| &file.imports);
    let paths: BTreeSet<&str> = imports.filter_map(|own| own.path.as_deref()).collect();
    let is_used = |library: &str| {
        let mut paths = paths.iter();
        paths.any(|path| crate::tags::is_in_family(path, library))
    };
    let own = words::NOT_FOLLOWED.iter();
    own.filter(|own| is_used(own.0)).map(|own| own.1).collect()
}

fn entry(text: &str, place: Place) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place: Some(place),
    }
}

#[cfg(test)]
mod tests;
