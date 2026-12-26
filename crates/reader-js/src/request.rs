//! The path of a request in an App whose folders are its routes: the folder of the routes, the code that runs before it, the folder that asks the database, the folder of the pieces of the pages, and the tables.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{
    Fact, FactKind, FactName, Facts, Place, ReaderError, StableName, Station, UsesFact, UsesTarget,
};

use crate::apps::Owner;
use crate::child::Read;
use crate::data_calls::Side;
use crate::entries::{NEXT_CALLS, entry};
use crate::kinds::{JS_FILE, JS_FOLDER};
use crate::parse::JsFile;
use crate::parts::AppFacts;
use crate::paths::{at_or_below, extension, folder_of, in_folder};
use crate::resolve::Target;
use crate::run::Run;
use crate::scan::Repo;

mod actions;
mod calls;
mod matcher;
mod steps;
mod tables;

/// The words of a file whose side its first line proves.
const BROWSER: &str = "browser";
const ACTIONS: &str = "server";

/// The code before the routes.
const BEFORE: [&str; 4] = ["middleware", "proxy", "src/middleware", "src/proxy"];

/// The packages that open a connection to a database.
const DRIVERS: [&str; 9] = [
    "@prisma/client",
    "postgres",
    "pg",
    "mysql2",
    "better-sqlite3",
    "@libsql/client",
    "@neondatabase/serverless",
    "@vercel/postgres",
    "@planetscale/database",
];

fn part(kind: &ikarita_model::PartKind, path: &str) -> Result<StableName, ReaderError> {
    StableName::of_path(kind, path).map_err(|error| ReaderError::Internal {
        message: error.to_string(),
    })
}

fn station(facts: &mut Facts, name: &StableName, own: &[Station]) {
    if let Some(part) = facts.parts.iter_mut().find(|part| &part.name == name) {
        part.stations.extend(own);
        part.stations.sort_unstable();
    }
}

/// Adds the stations, the tables and the sides of each App of Next.js.
pub(crate) fn add(
    repo: &Repo<'_>,
    run: &Run,
    kept: &BTreeSet<String>,
    set_ups: &crate::sign_in::SetUps<'_>,
    apps: &[AppFacts<'_>],
    facts: &mut Facts,
) -> Result<(), ReaderError> {
    let mut code = None;
    for (at, app) in run.apps.list.iter().enumerate() {
        if apps[at].words.word != "Next.js app" {
            continue;
        }
        let files: BTreeMap<&str, &JsFile> = kept
            .iter()
            .filter(|path| run.apps.owner(repo, path) == Owner::App(at))
            .filter_map(|path| match run.reads.get(path) {
                Some(Read::File { file, .. }) => Some((path.as_str(), &**file)),
                _ => None,
            })
            .collect();
        let roots: Vec<String> = ["app", "src/app", "pages", "src/pages"]
            .iter()
            .map(|name| in_folder(&app.folder, name))
            .filter(|root| has_route(facts, root))
            .collect();
        if roots.is_empty() {
            continue;
        }
        let in_routes = |path: &str| roots.iter().any(|root| at_or_below(root, path));
        for root in &roots {
            let stations = [Station::WayIn, Station::Answer, Station::Page];
            station(facts, &part(&JS_FOLDER, root)?, &stations);
        }
        for (path, file) in &files {
            let word = match file.side {
                Some(Side::Browser) => BROWSER,
                Some(Side::Actions) => ACTIONS,
                None => continue,
            };
            let name = part(&JS_FILE, path)?;
            if let Some(part) = facts.parts.iter_mut().find(|part| part.name == name) {
                part.facts.push(Fact {
                    name: FactName::RunsIn,
                    value: word.to_owned(),
                });
            }
        }
        before(&app.folder, &files, &roots, facts)?;
        let asks = tables::add(repo, run, &app.folder, &files, facts)?;
        // The folder with the most files that ask the database.
        let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
        for path in asks.iter().filter(|path| !in_routes(path)) {
            *folders.entry(folder_of(path)).or_default() += 1;
        }
        let most = folders
            .into_iter()
            .max_by_key(|(path, files)| (*files, std::cmp::Reverse(*path)));
        if let Some((folder, _)) = most.filter(|(folder, _)| *folder != app.folder) {
            station(facts, &part(&JS_FOLDER, folder)?, &[Station::Data]);
        }
        facts.not_looked_for.push(entry(NEXT_CALLS, None));
        pieces(run, &app.folder, &files, &in_routes, facts)?;
        let (asked, missed) = calls::add(&files, facts)?;
        actions::add(run, &files, facts)?;
        let own = part(&crate::kinds::JS_APP, &app.folder)?;
        let code = code.get_or_insert_with(|| steps::Code::new(repo, run, kept, set_ups));
        let place = steps::App {
            name: &own,
            folder: &app.folder,
            roots: &roots,
        };
        steps::add(code, &place, &asked, &missed, facts);
    }
    if let Some(code) = &code {
        steps::files(code, facts);
    }
    Ok(())
}

fn has_route(facts: &Facts, root: &str) -> bool {
    facts.parts.iter().any(|part| {
        at_or_below(root, part.name.key())
            && part.name.key() != root
            && !(part.pages.is_empty() && part.entry_points.is_empty())
    })
}

/// The file that runs before the routes.
fn before(
    folder: &str,
    files: &BTreeMap<&str, &JsFile>,
    roots: &[String],
    facts: &mut Facts,
) -> Result<(), ReaderError> {
    for name in BEFORE {
        for end in ["ts", "js"] {
            let path = in_folder(folder, &format!("{name}.{end}"));
            let Some(file) = files.get(path.as_str()) else {
                continue;
            };
            let from = part(&JS_FILE, &path)?;
            station(facts, &from, &[Station::WayIn]);
            // The word of Next.js for it.
            let word = match name.ends_with("proxy") {
                true => "Proxy",
                false => "Middleware",
            };
            if let Some(part) = facts.parts.iter_mut().find(|part| part.name == from) {
                word.clone_into(&mut part.word);
            }
            matcher::add(&path, file, roots, facts)?;
        }
    }
    Ok(())
}

/// The folder at the top with the pieces of the pages: most of its files are
/// JSX, and a page shows one of them.
fn pieces(
    run: &Run,
    folder: &str,
    files: &BTreeMap<&str, &JsFile>,
    in_routes: &dyn Fn(&str) -> bool,
    facts: &mut Facts,
) -> Result<(), ReaderError> {
    let is_view = |path: &str| matches!(extension(path), Some("tsx" | "jsx"));
    let top = |path: &str| {
        let own = path.strip_prefix(folder).map_or(path, |rest| rest);
        let own = own.trim_start_matches('/');
        let mut pieces = own.split('/');
        let first = pieces.next()?;
        let second = pieces.next()?;
        let name = match (first, pieces.next()) {
            ("src", Some(_)) => format!("src/{second}"),
            ("src", None) => return None,
            _ => first.to_owned(),
        };
        Some(in_folder(folder, &name))
    };
    let mut folders: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for path in files.keys().filter(|path| !in_routes(path)) {
        if let Some(name) = top(path) {
            let own = folders.entry(name).or_default();
            own.0 += usize::from(is_view(path));
            own.1 += 1;
        }
    }
    let mut shown = BTreeSet::new();
    for path in files.keys().filter(|path| in_routes(path) && is_view(path)) {
        for (target, line) in run.resolved.get(*path).into_iter().flatten() {
            let Target::File(to) = target else { continue };
            let Some(name) = top(to).filter(|_| is_view(to) && !in_routes(to)) else {
                continue;
            };
            if folders
                .get(&name)
                .is_none_or(|(views, all)| views * 2 <= *all)
            {
                continue;
            }
            shown.insert(name);
            facts.uses.push(UsesFact {
                from: part(&JS_FILE, path)?,
                target: UsesTarget::Part(part(&JS_FILE, to)?),
                fact: FactKind::ShowsPage,
                name: Some(to.clone()),
                place: Place::line(path, *line),
            });
        }
    }
    for name in shown {
        station(facts, &part(&JS_FOLDER, &name)?, &[Station::Page]);
    }
    Ok(())
}
