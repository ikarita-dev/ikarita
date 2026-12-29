//! The path of a request in a Rust app (33d): the routes of axum, and the
//! steps from each handler to the functions, the templates, the scripts
//! and the tables that it can reach.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{
    Budget, EntryPoint, FunctionLines, Interface, NotFollowed, NotLookedFor, OpenQuery, PartFact,
    Place, ReadFact, RouteStart, ServedFact, StableName, StepFact, Stop, TableFact, TableMade,
    WayLimits,
};

mod follow;
mod functions;
mod not_followed;
mod outline;
mod reach;
mod schema;
mod templates;
mod way_limits;
mod words;

pub(crate) use outline::{Outline, outline};

use crate::crates::Crate;
use crate::dependencies::crate_folders;
use crate::module_ids::ROOT;
use crate::parts::CrateCode;
use crate::patterns::Owners;
use crate::uses::lookup;
use follow::{Answer, AxumRoute, Follower, Index, Libraries, Routers};
use not_followed::not_followed;
use reach::reach;
use schema::{not_made, schema, tables_made};
use templates::Templates;
use way_limits::way_limits;

pub(crate) use follow::{NOT_LITERAL, OTHER, PASSED, SWITCHED, UNREADABLE};

/// The pattern of the entry points (04d).
pub(crate) const PATTERN: &str = "axum-route";

/// The entry of a file with more steps than the outline keeps.
pub(crate) const OVER_STEPS: &str = "Rust files with functions over the limit of the map";

/// The entry of an SQL text whose table is not fixed.
pub(crate) const OPEN_TABLE: &str = "SQL with a table name that is not a fixed text";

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
    pub open_queries: Vec<OpenQuery>,
    /// The tables that no `CREATE TABLE` makes, with their first query (39d).
    pub missing: BTreeMap<String, Place>,
    pub tables_made: Vec<TableMade>,
    pub all_tables: Vec<String>,
    pub functions: Vec<FunctionLines>,
    pub entries: Vec<NotLookedFor>,
    pub not_followed: Vec<NotFollowed>,
    pub way_limits: Option<WayLimits>,
}

/// The crates that the reader follows: each one that uses axum, and the
/// ones of the repository that they use.
pub(crate) fn followed(crates: &[Crate]) -> Vec<bool> {
    let with_axum = |(at, item): (usize, &Crate)| item.normal.contains("axum").then_some(at);
    reached_from(
        crates,
        crates.iter().enumerate().filter_map(with_axum).collect(),
    )
}

/// These crates and the ones of the repository that they use, at any depth.
fn reached_from(crates: &[Crate], mut front: Vec<usize>) -> Vec<bool> {
    let by_folder = crate_folders(crates);
    let mut reached = vec![false; crates.len()];
    while let Some(at) = front.pop() {
        if std::mem::replace(&mut reached[at], true) {
            continue;
        }
        let used = crates[at].path_dependencies.iter();
        front.extend(used.filter_map(|own| by_folder.get(own.folder.as_str()).copied()));
    }
    reached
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
    let libraries = crates.iter().map(|item| Libraries::of(&item.normal));
    let follower = Follower::new(&index, &schema, (folders, libraries.collect()), files.read);
    let mut routers = Routers::new(&follower);
    let mut front: Vec<Answer> = Vec::new();
    // Each crate has its place, also one with no axum.
    let mut of_crates: Vec<Vec<usize>> = vec![Vec::new(); crates.len()];
    for (function, source) in index.functions.iter().enumerate() {
        let krate = index.modules[source.module].krate;
        let has_axum = crates
            .get(krate)
            .is_some_and(|own| own.normal.contains("axum"));
        if let Some(own) = of_crates.get_mut(krate).filter(|_| has_axum) {
            own.push(function);
        }
    }
    let mut budgets: Vec<Budget> = crates.iter().map(|_| Budget::default()).collect();
    let all = routers.routes(&of_crates, &mut budgets);
    for (krate, (found, budget)) in all.into_iter().zip(budgets).enumerate() {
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
        front.extend(found.routes.keys().filter_map(|route| route.answer));
        let to = |route: &AxumRoute| module_part(&index, codes, krate, route.answer);
        let to: Vec<Option<StableName>> = found.routes.keys().map(to).collect();
        give(
            &index,
            found.routes.into_iter().collect(),
            to,
            krate,
            &mut parts,
            &mut facts.starts,
        );
    }
    if !facts.starts.is_empty() {
        let other = facts.entries.iter().filter(|own| own.text == OTHER);
        let other = other.filter_map(|own| Some(own.place.as_ref()?.path.as_str()));
        let other = other.collect();
        facts.not_followed = not_followed(crates, codes, &other);
        facts.way_limits = Some(way_limits(crates));
    }
    let reached = reach(&follower, front, &mut facts);
    facts.tables_made = tables_made(&facts.tables, schema);
    if !facts.tables.is_empty() {
        facts.all_tables = schema().names();
    }
    let missing = std::mem::take(&mut facts.missing);
    facts.entries.extend(not_made(missing, files));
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

fn entry(text: &str, place: Place) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place: Some(place),
    }
}

#[cfg(test)]
mod tests;
