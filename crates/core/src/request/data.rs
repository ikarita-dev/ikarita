//! The tables of the models and the words outside an App in the picture of a
//! request (33f): the names on the box of the models, their number on the
//! database, and what the App does with each service.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{CONFIG_FOLDER, Map, Part, Role, StableName, Station};

use super::level::shown_lines;
use super::{Item, Request, alone, app_of};
use crate::flow::{main_tables, notes, service_word, table_words};
use crate::levels::{Band, Level, PictureBox};
use crate::run::ReaderFacts;
use crate::served::at_or_above;

/// The tables of the models of each App: the ones that the most parts use
/// are first.
pub(crate) type Tables = BTreeMap<StableName, Vec<Table>>;

/// One table, with its models.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub name: String,
    pub models: BTreeSet<StableName>,
}

/// True for an App whose picture has these words: Rails, CakePHP, Laravel
/// (33f) and Next.js (33g).
pub(super) fn says_more(kind: &str) -> bool {
    ["ruby-", "php-", "js-"]
        .iter()
        .any(|own| kind.starts_with(own))
}

pub(super) fn find<'a>(map: &'a Map, name: &StableName) -> Option<&'a Part> {
    let at = map.parts.binary_search_by(|part| part.name.cmp(name));
    at.ok().map(|at| &map.parts[at])
}

/// True for an App whose reader names a table with no class too: the pictures
/// of its folders have it.
fn names_all_tables(app: &Part) -> bool {
    super::work::PHP_STACKS.contains(&app.word.as_str())
}

/// The tables of each App, from the facts of its reader.
pub(crate) fn tables(map: &Map, all: &[ReaderFacts]) -> Tables {
    let mut facts = all
        .iter()
        .flat_map(|reader| &reader.facts.model_tables)
        .peekable();
    if facts.peek().is_none() {
        return Tables::new();
    }
    let parts: HashMap<&str, &Part> = map
        .parts
        .iter()
        .filter(|part| part.name.key() == part.code.path)
        .map(|part| (part.code.path.as_str(), part))
        .collect();
    let mut users: HashMap<&StableName, usize> = HashMap::new();
    for relation in &map.relations {
        *users.entry(&relation.to).or_default() += 1;
    }
    let mut found: BTreeMap<&StableName, BTreeMap<&str, BTreeSet<&StableName>>> = BTreeMap::new();
    for fact in facts {
        // A schema that is no part: its tables are of the App around it.
        let around = |path: &str| {
            let apps = map.parts.iter().filter(|part| part.role == Role::App);
            apps.filter(|app| at_or_above(app.name.key(), path))
                .max_by_key(|app| app.name.key().len())
        };
        let path = fact.path.as_str();
        let Some(part) = parts.get(path).copied().or_else(|| around(path)) else {
            continue;
        };
        let app = app_of(map, &part.name).filter(|app| says_more(app.kind.as_str()));
        if let Some(app) = app {
            let own = found.entry(&app.name).or_default();
            own.entry(&fact.table).or_default().insert(&part.name);
        }
    }
    // A table with no class in the code, for example one of a package: the
    // pictures of the folders name it, so each number counts it.
    for fact in all.iter().flat_map(|reader| &reader.facts.tables) {
        let part = parts.get(fact.from.path.as_str());
        let app = part.and_then(|part| app_of(map, &part.name));
        if let Some(app) = app.filter(|app| names_all_tables(app)) {
            found
                .entry(&app.name)
                .or_default()
                .entry(&fact.table)
                .or_default();
        }
    }
    let in_order = |own: BTreeMap<&str, BTreeSet<&StableName>>| {
        let mut own: Vec<(&str, BTreeSet<&StableName>)> = own.into_iter().collect();
        let count = |models: &BTreeSet<&StableName>| -> usize {
            models.iter().filter_map(|model| users.get(model)).sum()
        };
        own.sort_by_key(|(name, models)| (Reverse(count(models)), *name));
        own.into_iter()
            .map(|(name, models)| Table {
                name: name.to_owned(),
                models: models.into_iter().cloned().collect(),
            })
            .collect()
    };
    found
        .into_iter()
        .map(|(app, own)| (app.clone(), in_order(own)))
        .collect()
}

/// Gives the words to each picture of a request.
pub(crate) fn with_data(mut levels: Vec<Level>, map: &Map, tables: &Tables) -> Vec<Level> {
    for level in &mut levels {
        let app = level.open.as_ref().and_then(|open| find(map, open));
        let app = app.filter(|app| app.role == Role::App);
        let Some(app) = app.filter(|app| says_more(app.kind.as_str())) else {
            continue;
        };
        let own = tables.get(&app.name).map_or(&[][..], Vec::as_slice);
        add(level, map, app, own);
        if let Some(change) = level.in_change.as_deref_mut() {
            add(change, map, app, own);
        }
    }
    levels
}

/// The words on the boxes outside an App with this number of tables.
pub(super) fn notes_of(
    map: &Map,
    app: &Part,
    boxes: &[PictureBox],
    tables: usize,
) -> BTreeMap<StableName, String> {
    if !says_more(app.kind.as_str()) {
        return BTreeMap::new();
    }
    let ends = boxes
        .iter()
        .filter(|item| item.outside || item.band == Band::Store);
    let ends: Vec<StableName> = ends.map(|item| item.part.clone()).collect();
    notes(map, &ends, table_words(tables, tables))
}

fn add(level: &mut Level, map: &Map, app: &Part, tables: &[Table]) {
    let Some(request) = &mut level.request else {
        return;
    };
    name_tables(&mut request.items, map, tables);
    request.notes = notes_of(map, app, &level.boxes, tables.len());
    let lines: Vec<(&StableName, &StableName)> = level
        .lines
        .iter()
        .map(|line| (&line.from, &line.to))
        .collect();
    name_services(request, &lines, map);
    level.facts.relations = shown_lines(&level.lines, &request.lines);
    let uses = alone::uses(map, &app.name);
    let more = alone::notes(level, &uses);
    if let Some(request) = &mut level.request {
        for (name, words) in more {
            request.notes.entry(name).or_insert(words);
        }
    }
}

/// `7 tables: repairs, bikes, customers +4`.
fn words(tables: &[String]) -> String {
    let count = super::numbers::count(tables.len(), "table", "tables");
    match main_tables(tables) {
        Some(names) => format!("{count}: {names}"),
        None => count,
    }
}

/// The box of the models names the tables of the models in its folder.
fn name_tables(items: &mut [Item], map: &Map, tables: &[Table]) {
    for item in items {
        name_tables(&mut item.items, map, tables);
        if item.look != super::Look::Large || item.stations.first() != Some(&Station::Data) {
            continue;
        }
        let own = tables.iter().filter(|table| {
            let mut models = table.models.iter();
            models.any(|model| is_below(map, model, &item.part))
        });
        let own: Vec<String> = own.map(|table| table.name.clone()).collect();
        if !own.is_empty() {
            item.text = Some(words(&own));
        }
    }
}

/// True for a part in a folder, at any depth, and for the folder.
fn is_below(map: &Map, part: &StableName, folder: &StableName) -> bool {
    let above = |name: &StableName| find(map, name)?.parent.as_ref();
    std::iter::successors(Some(part), |name| above(name)).any(|name| name == folder)
}

/// The words of the lines to the services. The settings of a service are
/// not the code that calls it: their line shows only when no other box has
/// one.
fn name_services(request: &mut Request, lines: &[(&StableName, &StableName)], map: &Map) {
    // The words of a row say it already.
    let rows = super::work::rows(&request.items);
    let service = |name: &StableName| find(map, name).filter(|part| part.role == Role::Outside);
    let is_settings = |name: &StableName| {
        find(map, name).is_some_and(|part| part.kind.as_str() == CONFIG_FOLDER.value)
    };
    let from_code: BTreeMap<&StableName, usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, (from, to))| service(to).is_some() && !is_settings(from))
        .map(|(at, (_, to))| (*to, at))
        .collect();
    for (at, (from, to)) in lines.iter().enumerate() {
        let Some(part) = service(to) else { continue };
        let code = from_code.get(to).copied();
        let look = &mut request.lines[at];
        if is_settings(from) && code.is_some() {
            look.quiet = true;
            look.word = None;
        } else if !look.quiet && look.word.is_none() && !rows.contains(from) {
            look.word = service_word(&part.word).map(str::to_owned);
        }
    }
    // The line to the service says it: the one to the views says no more.
    let mail = service_word("e-mail server");
    let sends = |at: usize| request.lines[at].word.as_deref() == mail;
    let senders: BTreeSet<&StableName> = lines
        .iter()
        .enumerate()
        .filter(|(at, (_, to))| sends(*at) && service(to).is_some())
        .map(|(_, (from, _))| *from)
        .collect();
    let same: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(at, (from, to))| sends(*at) && service(to).is_none() && senders.contains(from))
        .map(|(at, _)| at)
        .collect();
    for at in same {
        request.lines[at].word = None;
        request.lines[at].quiet = true;
    }
    for (to, at) in from_code {
        let shows = lines
            .iter()
            .zip(&request.lines)
            .any(|((_, own), look)| *own == to && !look.quiet);
        if !shows && let Some(part) = service(to) {
            let look = &mut request.lines[at];
            look.quiet = false;
            look.word = service_word(&part.word).map(str::to_owned);
        }
    }
}
