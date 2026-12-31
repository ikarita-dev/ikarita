//! The path of a request in a FastAPI app (33k): the steps from each route to
//! the functions and the tables that it can reach.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    FunctionLines, ModelTable, NotFollowed, NotLookedFor, Once, OpenQuery, Place, RoutePass,
    RouteStart, StableName, StepFact, TableFact, TableMade, WayInFact, WayLimits, sql,
};

mod answers;
mod code;
mod depends;
mod django;
mod limits;
mod names;
mod orm;
mod outline;
mod programs;
mod reach;
mod schema;
mod texts;
mod ways;

pub(crate) use outline::{Outline, outline};

use crate::entries::entry as own_entry;
use crate::look::Look;
use crate::routes::{
    Included, Route,
    django::DJANGO,
    drf::DRF,
    web::{FASTAPI, only_apps},
};
use answers::Answers;
use code::{Code, Id};
use django::{Base, Django};
use orm::Tables;
use reach::{Reach, View};
use ways::{Calls, Ways};

/// The entry of a file with more expressions than the outline keeps.
pub(crate) const OVER_STEPS: &str = "Python files with functions over the limit of the map";

/// The entry of an SQL text whose table is not fixed.
pub(crate) const OPEN_TABLE: &str = "SQL with a table name that is not a fixed text";

/// The entry of an app that no program of the repository starts.
pub(crate) const NO_PROGRAM: &str =
    "the program that starts a FastAPI app: no file of the repository names it";

/// The entry of an object whose class the code chooses when it starts.
pub(crate) const PROTOCOL: &str =
    "the objects that an app gets through a Protocol class: the map does not follow their methods";

/// The entry of a class whose `__tablename__` is made when the code runs.
pub(crate) const NO_NAME: &str = "tables whose name the code makes when it runs";

/// What the path of a request gives.
#[derive(Debug, Default)]
pub(crate) struct RequestFacts {
    pub starts: Vec<RouteStart>,
    pub ways_in: Vec<WayInFact>,
    pub steps: Vec<StepFact>,
    pub tables: Vec<TableFact>,
    pub open_queries: Vec<OpenQuery>,
    pub tables_made: Vec<TableMade>,
    pub all_tables: Vec<String>,
    pub model_tables: Vec<ModelTable>,
    pub only_types: Vec<Place>,
    pub passes: BTreeSet<RoutePass>,
    pub functions: Vec<FunctionLines>,
    pub entries: Vec<NotLookedFor>,
    pub not_followed: Vec<NotFollowed>,
    pub way_limits: Option<WayLimits>,
}

fn entry(text: &str, place: Place) -> NotLookedFor {
    own_entry(text, Some(place))
}

/// Adds the files that hand an address on, each one with the next.
fn pass<'p>(
    facts: &mut RequestFacts,
    pairs: impl Iterator<Item = (&'p String, &'p String)>,
    path: &str,
) {
    let pairs = pairs.filter(|(from, to)| from != to);
    facts.passes.extend(pairs.map(|(from, to)| RoutePass {
        from: from.clone(),
        to: to.clone(),
        path: path.to_owned(),
    }));
}

/// The files of the repository, and how to read one.
pub(crate) struct Files<'a> {
    pub all: &'a [String],
    pub read: &'a dyn Fn(&str) -> Option<String>,
}

/// The path of the requests of the routes of FastAPI and of Django. `app_of` gives the name
/// of the App of a file.
pub(crate) fn request_facts<'r>(
    look: &'r Look<'r>,
    kept: &[&'r str],
    routes: &[(StableName, Route)],
    included: &[Included],
    files: &Files<'_>,
    app_of: &dyn Fn(&str) -> Option<StableName>,
) -> RequestFacts {
    let mut facts = RequestFacts::default();
    let routes: Vec<_> = routes
        .iter()
        .filter(|(_, route)| [DJANGO, DRF, FASTAPI].contains(&route.pattern))
        .collect();
    if routes.is_empty() {
        return facts;
    }
    let code = Code::new(look, kept);
    for (path, outline) in code.paths.iter().zip(&code.outlines) {
        if outline.over {
            facts.entries.push(entry(OVER_STEPS, Place::file(path)));
        }
    }
    let calls = Calls::new(&code);
    let ways = Ways {
        code: &code,
        calls: &calls,
        included,
        only: only_apps(look, kept)
            .into_iter()
            .filter(|((_, pattern), _)| *pattern == FASTAPI)
            .map(|((app, _), only)| (app, only))
            .collect(),
        chains: Once::default(),
    };
    let orm = Tables::new(&code);
    let base = Base::new(&code);
    let django = Django::new(&code, &base);
    let reach = Reach {
        code: &code,
        orm: &orm,
        django: &django,
        addresses: OnceCell::new(),
        kept: RefCell::default(),
        schema: OnceCell::new(),
        made: &|| schema::schema(&code, &orm, &base.models, files.all, files.read),
    };
    let started: Vec<Vec<&str>> = ways
        .started(files.all, files.read)
        .into_iter()
        .map(|files| files.into_iter().map(|own| code.paths[own]).collect())
        .collect();
    let is_started = |path: &str| started.iter().any(|own| own.contains(&path));

    let mut views = BTreeMap::new();
    let answers = Answers::new(&code, &calls, &reach, included);
    let of_django = routes.iter().filter(|own| own.1.pattern == DJANGO);
    let addresses = of_django.filter_map(|own| answers.of(&own.1));
    reach.addresses.get_or_init(|| addresses.collect());
    let mut around: BTreeMap<Id, BTreeSet<Id>> = BTreeMap::new();
    // The ways in of each App, with the place of an app that they hold.
    let mut apps: BTreeMap<StableName, BTreeMap<String, Place>> = BTreeMap::new();
    let mut with_routes: BTreeSet<StableName> = BTreeSet::new();
    // The files that the settings of Django name.
    let mut roots: BTreeSet<(StableName, String)> = BTreeSet::new();
    for (owner, route) in routes {
        // The file of the settings, then each one that `include` names.
        if let Some((way_in, through)) = route.files.split_first() {
            let at = answers.view(route);
            let view = at.and_then(|at| {
                let own = views.entry(at.clone());
                let own = own.or_insert_with(|| reach.view(&at));
                match reach.alone(&at, own) {
                    Some(to) => {
                        around.entry(to).or_default();
                        Some(reach.stop(to))
                    }
                    // With no model, the method itself.
                    None if own.is_empty() && answers.of(route).is_some() => None,
                    None => Some(reach.view_stop(&at)),
                }
            });
            let to = view.or_else(|| {
                let to = answers.of(route)?;
                around.entry(to).or_default();
                Some(reach.stop(to))
            });
            if let Some(app) = app_of(way_in) {
                with_routes.insert(app.clone());
                roots.insert((app, way_in.clone()));
            }
            let mut files: Vec<&String> = route.files.iter().collect();
            files.push(&route.place.path);
            let pairs = files.windows(2).map(|own| (own[0], own[1]));
            pass(&mut facts, pairs, &route.path);
            facts.starts.push(RouteStart {
                owner: owner.clone(),
                label: format!("{} {}", route.method, route.path),
                place: route.place.clone(),
                way_in: way_in.clone(),
                through: through.to_vec(),
                to,
            });
            continue;
        }
        let Some(added) = &route.added else {
            continue;
        };
        let mut way = ways.way(added);
        let way_in = way.files.iter().find(|own| is_started(own));
        let way_in = way_in.or(way.files.first()).unwrap_or(&added.path);
        let way_in = way_in.clone();
        // The code that has the app and the address in one file hands nothing on.
        let is_one = way_in == route.place.path;
        let tops = way.tops.iter().map(|top| (&way_in, top));
        let last = [
            (&added.to.path, &added.path),
            (&added.path, &route.place.path),
        ];
        let pairs = way.holds.iter().map(|(from, to)| (from, to));
        let pairs = pairs.chain(tops).chain(last);
        let pairs = pairs.filter(|(_, to)| !is_one && **to != way_in);
        pass(&mut facts, pairs, &route.path);
        way.through.remove(&way_in);
        with_routes.extend(app_of(&way_in));
        if let Some(object) = way.app
            && let Some(app) = app_of(&way_in)
        {
            let own = apps.entry(app).or_default();
            let place = || Place::line(&object.path, object.line);
            own.entry(way_in.clone()).or_insert_with(place);
        }
        let to = answers.of(route);
        if let Some(to) = to {
            around.entry(to).or_default().extend(answers.around(route));
        }
        facts.starts.push(RouteStart {
            owner: owner.clone(),
            label: format!("{} {}", route.method, route.path),
            place: route.place.clone(),
            way_in,
            through: way.through.into_iter().collect(),
            to: to.map(|to| reach.stop(to)),
        });
    }
    facts
        .ways_in
        .extend(roots.into_iter().map(|(app, path)| WayInFact {
            app,
            path,
            runs: None,
        }));
    for (app, own) in apps {
        let is_known = own.keys().any(|path| is_started(path));
        for (path, place) in &own {
            if !is_started(path) {
                facts.entries.push(entry(NO_PROGRAM, place.clone()));
                if is_known {
                    continue;
                }
            }
            // The next way in that a program goes through.
            let runs = started.iter().find_map(|files| {
                let at = files.iter().position(|own| own == path)?;
                let mut rest = files[at + 1..].iter();
                rest.find(|next| **next != path.as_str() && own.contains_key(**next))
            });
            facts.ways_in.push(WayInFact {
                app: app.clone(),
                path: path.clone(),
                runs: runs.map(|own| (*own).to_owned()),
            });
        }
    }
    views.retain(|at: &View, own| !own.is_empty() && reach.alone(at, own).is_none());
    let views = views.into_iter().collect();
    let (seen, missing) = reach.reach(around, views, &mut facts);
    let unreached = limits::unreached(&code, &orm, &facts, &with_routes, app_of);
    let (words, limits) = limits::limits(
        &code,
        &orm,
        &unreached,
        &with_routes,
        app_of,
        !base.models.is_empty(),
    );
    facts.not_followed = words;
    facts.way_limits = Some(limits);
    if !orm.is_empty() {
        facts
            .entries
            .extend(limits::protocol(&code, &seen).map(|own| entry(PROTOCOL, own)));
    }
    for class in &orm.unnamed {
        let line = code.class(*class).line;
        let place = Place::line(code.paths[class.file], line);
        facts.entries.push(entry(NO_NAME, place));
    }
    facts.model_tables = names::model_tables(&code, &orm, &base.models);
    facts.only_types = names::only_types(&code, &facts.model_tables);
    facts.tables_made = schema::tables_made(&facts.tables, reach.schema());
    if !facts.tables.is_empty() {
        facts.all_tables = reach.schema().names();
    }
    let paths = files.all.iter().map(String::as_str);
    let missing = sql::not_made(missing, "pyproject.toml", paths, files.read);
    facts.entries.extend(missing);
    facts
}

#[cfg(test)]
mod tests;
