use std::collections::{BTreeSet, HashMap};

use ikarita_model::{EntryPoint, Interface, NotLookedFor, Page, PartFact, Place, StableName};

use crate::commands::commands;
use crate::look::Look;
use crate::pages::Pages;
use crate::parts::Parts;
use crate::paths::Repo;
use crate::routes::drf::Routers;
use crate::routes::{Drawn, Included, Route, django, web};
use crate::tools::{TOOL, tools};

/// Adds each item one time to its part.
struct Items<'p> {
    parts: &'p mut [PartFact],
    at: HashMap<String, usize>,
    seen: BTreeSet<(usize, String)>,
}

impl Items<'_> {
    /// Adds an entry point to a part; false when the map has no such part.
    fn entry_point(&mut self, part: Option<&str>, point: EntryPoint) -> bool {
        let Some(at) = part.and_then(|part| self.at.get(part).copied()) else {
            return false;
        };
        if self.seen.insert((at, point.label.clone())) {
            self.parts[at].entry_points.push(point);
        }
        true
    }

    fn page(&mut self, part: Option<&str>, page: Page) {
        if let Some(at) = part.and_then(|part| self.at.get(part).copied())
            && self.seen.insert((at, format!("page {}", page.label)))
        {
            self.parts[at].pages.push(page);
        }
    }
}

/// Adds the routes of the kept files to the parts that answer them (32f);
/// gives the entries, and the routes for the path of a request.
pub(crate) fn add(
    repo: &Repo<'_>,
    look: &Look<'_>,
    kept: &[Vec<&str>],
    parts: &mut Parts,
) -> (Vec<NotLookedFor>, Vec<(StableName, Route)>, Vec<Included>) {
    let (run, files) = (look.run, look.files);
    let all: Vec<&str> = kept.iter().flatten().copied().collect();
    let mut drawn = Drawn::default();
    web::draw(look, &all, &mut drawn);
    let routers = Routers::new(look, &all);
    for (at, mine) in kept.iter().enumerate() {
        django::draw(look, at, mine, &routers, &mut drawn);
    }

    let mut list: BTreeSet<NotLookedFor> = drawn.entries.into_iter().collect();
    for ((app, pattern), budget) in &drawn.budgets {
        let folder = &run.apps.list[*app].folder;
        let manifest = run.apps.manifest(*app);
        let unit = manifest.map_or(folder, |manifest| &manifest.path);
        list.extend(budget.entry(pattern, Place::file(unit)));
    }
    let of_file = &parts.of_file;
    let mut items = Items {
        at: parts
            .list
            .iter()
            .enumerate()
            .map(|(at, part)| (part.name.as_str().to_owned(), at))
            .collect(),
        parts: &mut parts.list,
        seen: BTreeSet::new(),
    };
    let mut routes = Vec::new();
    for route in drawn.routes {
        let part = of_file.get(&route.place.path).map(|name| name.as_str());
        items.entry_point(
            part,
            EntryPoint {
                page: None,
                interface: Interface::Rest,
                label: format!("{} {}", route.method, route.path),
                pattern: route.pattern.to_owned(),
                place: route.place.clone(),
            },
        );
        routes.extend(
            of_file
                .get(&route.place.path)
                .map(|name| (name.clone(), route)),
        );
    }
    let found = tools(look, &all);
    list.extend(found.entries);
    for (label, place) in found.list {
        let part = of_file.get(&place.path).map(|name| name.as_str());
        items.entry_point(
            part,
            EntryPoint {
                page: None,
                interface: Interface::Mcp,
                label,
                pattern: TOOL.to_owned(),
                place,
            },
        );
    }
    for (at, mine) in kept.iter().enumerate() {
        let found = commands(look, at, mine);
        list.extend(found.entries);
        for command in found.list {
            let part = of_file.get(&command.place.path);
            items.entry_point(
                part.map(|name| name.as_str()),
                EntryPoint {
                    page: None,
                    interface: Interface::Cli,
                    label: command.label,
                    pattern: command.pattern.to_owned(),
                    place: command.place,
                },
            );
        }
        let pages = Pages::new(look, repo, at, mine);
        for path in mine {
            let Some(file) = files.code(path) else {
                continue;
            };
            let shows = pages.of_file(path, file);
            list.extend(shows.open);
            for (owner, page) in shows.pages {
                let part = of_file.get(&owner).map(|name| name.as_str());
                items.page(part, page);
            }
        }
    }
    (list.into_iter().collect(), routes, drawn.included)
}
