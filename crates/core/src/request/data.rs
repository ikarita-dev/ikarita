//! The tables of the models and the words outside an App in the picture of a
//! request (33f): the names on the box of the models, their number on the
//! database, and what the App does with each service.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{CONFIG_FOLDER, Map, Part, Role, StableName, Station};

use super::level::shown_lines;
use super::{Item, Request, app_of};
use crate::flow::{main_tables, notes, service_word};
use crate::levels::{Band, Level, PictureBox};
use crate::run::ReaderFacts;
use crate::served::at_or_above;

/// The tables of the models of each App: the ones that the most parts use
/// are first.
pub(crate) type Tables = BTreeMap<StableName, Vec<String>>;

/// True for an App whose picture has these words. The pictures of CakePHP
/// and Laravel get them in a step of their own (33f).
pub(super) fn says_more(kind: &str) -> bool {
    kind.starts_with("ruby-") || kind.starts_with("js-")
}

fn find<'a>(map: &'a Map, name: &StableName) -> Option<&'a Part> {
    let at = map.parts.binary_search_by(|part| part.name.cmp(name));
    at.ok().map(|at| &map.parts[at])
}

/// The tables of each App, from the facts of its reader.
pub(crate) fn tables(map: &Map, all: &[ReaderFacts]) -> Tables {
    let mut facts = all
        .iter()
        .flat_map(|reader| &reader.facts.tables)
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
    let mut found: BTreeMap<&StableName, BTreeMap<&str, usize>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for fact in facts.filter(|fact| fact.sure) {
        // A schema that is no part: its tables are of the App around it.
        let around = |path: &str| {
            let apps = map.parts.iter().filter(|part| part.role == Role::App);
            apps.filter(|app| at_or_above(app.name.key(), path))
                .max_by_key(|app| app.name.key().len())
        };
        let path = fact.from.path.as_str();
        let Some(part) = parts.get(path).copied().or_else(|| around(path)) else {
            continue;
        };
        let app = app_of(map, &part.name).filter(|app| says_more(app.kind.as_str()));
        if let Some(app) = app
            && seen.insert((&part.name, &fact.table))
        {
            let own = found.entry(&app.name).or_default();
            let users = users.get(&part.name).filter(|_| part.role != Role::App);
            *own.entry(&fact.table).or_default() += users.copied().unwrap_or(0);
        }
    }
    let in_order = |own: BTreeMap<&str, usize>| {
        let mut own: Vec<(&str, usize)> = own.into_iter().collect();
        own.sort_by_key(|(name, users)| (Reverse(*users), *name));
        own.into_iter().map(|(name, _)| name.to_owned()).collect()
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
    notes(map, &ends, tables)
}

fn add(level: &mut Level, map: &Map, app: &Part, tables: &[String]) {
    let Some(request) = &mut level.request else {
        return;
    };
    if !tables.is_empty() {
        name_tables(&mut request.items, &words(tables));
    }
    request.notes = notes_of(map, app, &level.boxes, tables.len());
    let lines: Vec<(&StableName, &StableName)> = level
        .lines
        .iter()
        .map(|line| (&line.from, &line.to))
        .collect();
    name_services(request, &lines, map);
    level.facts.relations = shown_lines(&level.lines, &request.lines);
}

/// `7 tables: repairs, bikes, customers +4`.
fn words(tables: &[String]) -> String {
    let count = super::numbers::count(tables.len(), "table", "tables");
    match main_tables(tables) {
        Some(names) => format!("{count}: {names}"),
        None => count,
    }
}

fn name_tables(items: &mut [Item], words: &str) {
    for item in items {
        name_tables(&mut item.items, words);
        if item.look == super::Look::Large && item.stations.first() == Some(&Station::Data) {
            item.text = Some(words.to_owned());
        }
    }
}

/// The words of the lines to the services. The settings of a service are
/// not the code that calls it: their line shows only when no other box has
/// one.
fn name_services(request: &mut Request, lines: &[(&StableName, &StableName)], map: &Map) {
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
        } else if !look.quiet && look.word.is_none() {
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
