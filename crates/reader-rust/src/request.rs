//! The path of a request in a Rust app (33d): the routes of axum, and the
//! steps from each handler to the functions, the templates, the scripts
//! and the tables that it can reach.

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap};

use ikarita_model::repo_path::folders_below;
use ikarita_model::{
    Budget, EntryPoint, Interface, NotFollowed, NotLookedFor, PartFact, Place, ReadFact,
    RouteStart, ServedFact, StableName, StepFact, Stop, TableFact,
};

mod follow;
mod outline;
mod reach;
mod sql;
mod templates;
mod words;

pub(crate) use outline::{Outline, outline};

use crate::crates::Crate;
use crate::dependencies::crate_folders;
use crate::module_ids::ROOT;
use crate::parts::CrateCode;
use crate::patterns::Owners;
use crate::uses::lookup;
use follow::{Answer, AxumRoute, Follower, Index, Routers};
use outline::Step;
use reach::reach;
use sql::Schema;
use templates::Templates;

pub(crate) use follow::{NOT_LITERAL, UNREADABLE};

/// The pattern of the entry points (04d).
pub(crate) const PATTERN: &str = "axum-route";

/// The entry of a file with more steps than the outline keeps.
pub(crate) const OVER_STEPS: &str = "Rust files with functions over the limit of the map";

/// The entry of an SQL text whose table is not fixed.
pub(crate) const OPEN_TABLE: &str = "SQL with a table name that is not a fixed text";

/// What the list of the addresses of a file can miss (33c).
const NOT_FOLLOWED: &str = "An address that uses it only through a layer, a job, a function that a template calls or a trait of a library is not in this list.";

/// The files of the tree.
pub(crate) struct Files<'a> {
    pub set: &'a BTreeSet<String>,
    pub read: &'a dyn Fn(&str) -> Option<String>,
}

/// What the path of a request gives.
#[derive(Debug, Default)]
pub(crate) struct RequestFacts {
    pub starts: Vec<RouteStart>,
    pub steps: Vec<StepFact>,
    pub tables: Vec<TableFact>,
    pub entries: Vec<NotLookedFor>,
    pub not_followed: Vec<NotFollowed>,
}

/// The crates that the reader follows: each one that uses axum, and the
/// ones of the repository that they use.
pub(crate) fn followed(crates: &[Crate]) -> Vec<bool> {
    let by_folder = crate_folders(crates);
    let mut followed = vec![false; crates.len()];
    let with_axum = |(at, item): (usize, &Crate)| item.normal.contains("axum").then_some(at);
    let mut front: Vec<usize> = crates.iter().enumerate().filter_map(with_axum).collect();
    while let Some(at) = front.pop() {
        if std::mem::replace(&mut followed[at], true) {
            continue;
        }
        let used = crates[at].path_dependencies.iter();
        front.extend(used.filter_map(|own| by_folder.get(own.folder.as_str()).copied()));
    }
    followed
}

/// The parts of the reader, and where the ones of each crate are.
pub(crate) struct Parts<'a> {
    pub all: &'a mut [PartFact],
    /// The first part and the part after the last one of each crate.
    pub crates: &'a [(usize, usize)],
}

/// The path of the requests. It also gives each route to its part as an
/// entry point.
pub(crate) fn request_facts(
    crates: &[Crate],
    codes: &[CrateCode],
    outlines: &HashMap<String, Outline>,
    files: &Files<'_>,
    (served, reads): (&[ServedFact], &[ReadFact]),
    mut parts: Parts<'_>,
) -> RequestFacts {
    let mut facts = RequestFacts::default();
    if outlines.is_empty() {
        return facts;
    }
    for (path, _) in outlines.iter().filter(|(_, own)| own.over) {
        facts.entries.push(entry(OVER_STEPS, Place::file(path)));
    }
    let lookup = lookup(crates, codes);
    let index = Index::new(&lookup, codes, outlines);
    let made = OnceCell::new();
    let schema = || made.get_or_init(|| schema(files, outlines));
    let folders = crates.iter().map(|item| item.folder.as_str()).collect();
    let follower = Follower::new(&index, &schema, folders, files.read);
    let mut routers = Routers::new(&follower);
    let mut front: Vec<Answer> = Vec::new();
    for (krate, item) in crates.iter().enumerate() {
        if !item.normal.contains("axum") {
            continue;
        }
        let own = |function: &usize| {
            let module = index.functions[*function].module;
            index.modules[module].krate == krate
        };
        let functions: Vec<usize> = (0..index.functions.len()).filter(own).collect();
        let mut budget = Budget::default();
        let found = routers.routes(&functions, &mut budget);
        let entries = found.entries.into_iter();
        facts
            .entries
            .extend(entries.map(|(text, place)| entry(text, place)));
        let unit = parts
            .crates
            .get(krate)
            .and_then(|(from, _)| parts.all.get(*from));
        let unit = Place::file(unit.map_or("", |part| part.code.path.as_str()));
        facts.entries.extend(budget.entry(PATTERN, unit));
        front.extend(found.routes.iter().filter_map(|(route, _)| route.answer));
        let to =
            |(route, _): &(AxumRoute, Vec<usize>)| module_part(&index, codes, krate, route.answer);
        let to: Vec<Option<StableName>> = found.routes.iter().map(to).collect();
        give(
            &index,
            found.routes,
            to,
            krate,
            &mut parts,
            &mut facts.starts,
        );
    }
    if !facts.starts.is_empty() {
        let all = codes.iter().zip(followed(crates));
        let all = all.filter(|(_, followed)| *followed);
        facts.not_followed = all
            .map(|(code, _)| NotFollowed {
                app: code.name.clone(),
                ending: ".rs".to_owned(),
                text: NOT_FOLLOWED.to_owned(),
            })
            .collect();
    }
    let reached = reach(&follower, front, &mut facts);
    let mut steps: BTreeSet<StepFact> = facts.steps.drain(..).collect();
    let mut templates = Templates::new(files, served, reads);
    let mut shown = BTreeSet::new();
    for (function, ty) in reached {
        let source = &index.types[ty];
        let Some(path) = &source.item.template else {
            continue;
        };
        let krate = &crates[index.modules[source.module].krate].folder;
        if let Some(file) = templates.file(krate, path) {
            steps.insert(StepFact {
                from: stop(&index, function),
                to: Stop::file(&file),
                sure: true,
            });
            shown.insert((krate.clone(), file));
        }
    }
    templates.steps(shown, &mut steps);
    facts.steps = steps.into_iter().collect();
    facts
}

/// The place of a function on the path of a request.
fn stop(index: &Index<'_>, function: usize) -> Stop {
    Stop::member(index.functions[function].file, &index.member(function))
}

/// The module of the handler of a route, when it is a module of the same
/// crate: it owns the route (04d, D365).
fn module_part(
    index: &Index<'_>,
    codes: &[CrateCode],
    krate: usize,
    answer: Option<Answer>,
) -> Option<StableName> {
    let answer = answer.filter(|answer| !answer.closure)?;
    let module = &index.modules[index.functions[answer.function].module];
    if module.krate != krate || module.node == ROOT {
        return None;
    }
    let target = codes.get(krate)?.targets.get(module.target)?;
    target.modules.get(&module.node).cloned()
}

/// Gives each route to its part, and its start to the facts.
fn give(
    index: &Index<'_>,
    routes: Vec<(AxumRoute, Vec<usize>)>,
    to: Vec<Option<StableName>>,
    krate: usize,
    parts: &mut Parts<'_>,
    starts: &mut Vec<RouteStart>,
) {
    let Some(&(from, end)) = parts.crates.get(krate) else {
        return;
    };
    let Some(own) = parts.all.get_mut(from..end) else {
        return;
    };
    let owners = Owners::new(own);
    let places: Vec<Place> = routes
        .iter()
        .map(|(route, _)| route.place.clone())
        .collect();
    let at = owners.owners(&places);
    let names: HashMap<StableName, usize> = own
        .iter()
        .enumerate()
        .map(|(at, part)| (part.name.clone(), at))
        .collect();
    for (((route, through), to), at) in routes.into_iter().zip(to).zip(at) {
        let at = to.and_then(|to| names.get(&to).copied()).unwrap_or(at);
        let Some(part) = own.get_mut(at) else {
            continue;
        };
        part.entry_points.push(EntryPoint {
            page: None,
            interface: Interface::Rest,
            label: route.label.clone(),
            pattern: PATTERN.to_owned(),
            place: route.place.clone(),
        });
        let mut through = through.iter().map(|own| index.functions[*own].file);
        let way_in = through.next().unwrap_or(&route.place.path).to_owned();
        let through: BTreeSet<&str> = through.filter(|own| *own != way_in).collect();
        starts.push(RouteStart {
            owner: part.name.clone(),
            label: route.label,
            place: route.place,
            way_in,
            through: through.into_iter().map(str::to_owned).collect(),
            to: route.answer.map(|answer| stop(index, answer.function)),
        });
    }
}

/// The folders whose SQL is not the one of the app.
const NOT_SCHEMA: [&str; 6] = ["tests", "test", "fixtures", "examples", "target", "vendor"];

/// The tables that the repository makes: first the `.sql` files in the
/// order of their paths, then the texts of the code.
fn schema(files: &Files<'_>, outlines: &HashMap<String, Outline>) -> Schema {
    let mut schema = Schema::default();
    let sql = files.set.iter().filter(|path| {
        path.ends_with(".sql")
            && !path.ends_with(".down.sql")
            && !path.ends_with("/down.sql")
            && !folders_below(".", path)
                .iter()
                .any(|name| NOT_SCHEMA.contains(name))
    });
    for path in sql {
        if let Some(text) = (files.read)(path).filter(|text| sql::makes_tables(text)) {
            schema.read(&text);
        }
    }
    let mut paths: Vec<&String> = outlines.keys().collect();
    paths.sort();
    for outline in paths.into_iter().filter_map(|path| outlines.get(path)) {
        let constants = outline.constants.iter().map(|own| &own.text);
        let steps = outline.functions.iter().flat_map(|own| &own.steps);
        let steps = steps.filter_map(|step| match step {
            Step::Text(text, _) => Some(text),
            _ => None,
        });
        for part in constants.chain(steps).flatten() {
            if let outline::TextPart::Fixed(text) = part
                && sql::makes_tables(text)
            {
                schema.read(text);
            }
        }
    }
    schema
}

fn entry(text: &str, place: Place) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place: Some(place),
    }
}

/// The path from a folder of the tree, with `.` and `..` read; `None` for a
/// path that leaves the tree or that starts at the root of the disk.
pub(crate) fn joined(folder: &str, path: &str) -> Option<String> {
    let folder = if folder.is_empty() { "." } else { folder };
    let inside = !path.starts_with('/');
    inside.then(|| ikarita_model::repo_path::join(folder, path))?
}

#[cfg(test)]
mod tests;
