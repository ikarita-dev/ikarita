//! The path of a request in a FastAPI app (33k): the steps from each route to
//! the functions and the tables that it can reach.

use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{
    FunctionLines, NotFollowed, NotLookedFor, OpenQuery, Place, RouteStart, StableName, StepFact,
    TableFact, TableMade, WayInFact, WayLimits, sql,
};

mod code;
mod depends;
mod limits;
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
    web::{FASTAPI, only_apps},
};
use code::{Code, Id};
use orm::Tables;
use outline::Ex;
use reach::Reach;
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
    pub functions: Vec<FunctionLines>,
    pub entries: Vec<NotLookedFor>,
    pub not_followed: Vec<NotFollowed>,
    pub way_limits: Option<WayLimits>,
}

fn entry(text: &str, place: Place) -> NotLookedFor {
    own_entry(text, Some(place))
}

/// The files of the repository, and how to read one.
pub(crate) struct Files<'a> {
    pub all: &'a [String],
    pub read: &'a dyn Fn(&str) -> Option<String>,
}

/// The path of the requests of the routes of FastAPI. `app_of` gives the name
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
        .filter(|(_, route)| route.pattern == FASTAPI)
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
    };
    let orm = Tables::new(&code);
    let reach = Reach {
        code: &code,
        orm: &orm,
        kept: RefCell::default(),
        schema: OnceCell::new(),
        made: &|| schema::schema(&code, &orm, files.all, files.read),
    };
    let started: Vec<Vec<&str>> = ways
        .started(files.all, files.read)
        .into_iter()
        .map(|files| files.into_iter().map(|own| code.paths[own]).collect())
        .collect();
    let is_started = |path: &str| started.iter().any(|own| own.contains(&path));

    let answers = Answers::new(&code, &calls, &reach, included);
    let mut around: BTreeMap<Id, BTreeSet<Id>> = BTreeMap::new();
    // The ways in of each App, with the place of an app that they hold.
    let mut apps: BTreeMap<StableName, BTreeMap<String, Place>> = BTreeMap::new();
    let mut with_routes: BTreeSet<StableName> = BTreeSet::new();
    for (owner, route) in routes {
        let Some(added) = &route.added else {
            continue;
        };
        let mut way = ways.way(added);
        let way_in = way.files.iter().find(|own| is_started(own));
        let way_in = way_in.or(way.files.first()).unwrap_or(&added.path);
        let way_in = way_in.clone();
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
    let (seen, missing) = reach.reach(around, &mut facts);
    let unreached = limits::unreached(&code, &orm, &facts, &with_routes, app_of);
    let (words, limits) = limits::limits(&code, &orm, &unreached, &with_routes, app_of);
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
    facts.tables_made = schema::tables_made(&facts.tables, reach.schema());
    if !facts.tables.is_empty() {
        facts.all_tables = reach.schema().names();
    }
    let paths = files.all.iter().map(String::as_str);
    let missing = sql::not_made(missing, "pyproject.toml", paths, files.read);
    facts.entries.extend(missing);
    facts
}

/// The functions that answer the routes.
struct Answers<'c, 'r> {
    code: &'c Code<'r>,
    calls: &'c Calls<'r>,
    reach: &'c Reach<'c, 'r>,
    included: &'c [Included],
    /// Each function by the line of its name.
    by_line: HashMap<(usize, u32), Id>,
}

impl<'c, 'r> Answers<'c, 'r> {
    fn new(
        code: &'c Code<'r>,
        calls: &'c Calls<'r>,
        reach: &'c Reach<'c, 'r>,
        included: &'c [Included],
    ) -> Self {
        let all = code.functions().filter(|id| id.at > 0);
        Answers {
            code,
            calls,
            reach,
            included,
            by_line: all
                .map(|id| ((id.file, code.function(id).line), id))
                .collect(),
        }
    }

    fn of(&self, route: &Route) -> Option<Id> {
        let file = self.code.file(&route.place.path)?;
        let line = route.place.line?;
        if let Some(id) = self.by_line.get(&(file, line)) {
            return Some(*id);
        }
        // `app.add_api_route("/a", show)` with a function that is near.
        self.calls.at(file, line).iter().find_map(|(scope, call)| {
            let answer = call.at(1, "endpoint")?;
            match self.code.value(answer, *scope, 0)? {
                code::Value::Function(id) => Some(id),
                _ => None,
            }
        })
    }

    /// The functions of the `dependencies` of the route, of its router and of
    /// each router around it.
    fn around(&self, route: &Route) -> BTreeSet<Id> {
        let mut found = BTreeSet::new();
        let mut front: Vec<_> = route.added.iter().collect();
        let mut seen = Vec::new();
        while let Some(added) = front.pop() {
            if seen.contains(&added) {
                continue;
            }
            seen.push(added);
            self.dependencies(&added.path, added.line, &mut found);
            self.dependencies(&added.to.path, added.to.line, &mut found);
            let above = self.included.iter().filter(|own| own.router == added.to);
            front.extend(above.map(|own| &own.call));
        }
        found
    }

    fn dependencies(&self, path: &str, line: u32, found: &mut BTreeSet<Id>) {
        let Some(file) = self.code.file(path) else {
            return;
        };
        for (scope, call) in self.calls.at(file, line) {
            let list = call.of("dependencies").map_or_else(Vec::new, Ex::inner);
            for ex in list {
                found.extend(self.reach.given_by(ex, *scope));
            }
        }
    }
}

#[cfg(test)]
mod tests;
