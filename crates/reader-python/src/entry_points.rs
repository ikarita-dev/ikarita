use std::collections::{BTreeSet, HashMap};

use ikarita_model::{EntryPoint, Interface, NotLookedFor, PartFact, Place};

use crate::apps::PyFiles;
use crate::look::Look;
use crate::parts::Parts;
use crate::paths::Repo;
use crate::resolve::{Modules, Search};
use crate::routes::drf::Routers;
use crate::routes::{Drawn, django, web};
use crate::run::{Run, packages};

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
}

/// Adds the routes of the kept files to the parts that answer them (32f);
/// gives the entries.
pub(crate) fn add(
    repo: &Repo<'_>,
    run: &Run,
    kept: &[Vec<&str>],
    files: &PyFiles,
    parts: &mut Parts,
) -> Vec<NotLookedFor> {
    let modules = Modules::new(repo, &run.apps, packages(&run.apps));
    let look = Look {
        search: Search::new(&modules, files),
        files,
        run,
    };
    let all: Vec<&str> = kept.iter().flatten().copied().collect();
    let mut drawn = Drawn::default();
    web::draw(&look, &all, &mut drawn);
    let routers = Routers::new(&look, &all);
    for (at, mine) in kept.iter().enumerate() {
        django::draw(&look, at, mine, &routers, &mut drawn);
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
    for route in drawn.routes {
        let part = of_file.get(&route.place.path).map(|name| name.as_str());
        items.entry_point(
            part,
            EntryPoint {
                interface: Interface::Rest,
                label: format!("{} {}", route.method, route.path),
                pattern: route.pattern.to_owned(),
                place: route.place,
            },
        );
    }
    list.into_iter().collect()
}
