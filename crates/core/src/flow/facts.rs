//! The flow of each App from the steps of its reader (33c): what the
//! requests reach in each folder and file of `src/`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{FactKind, Map, Part, Role, RouteStart, StableName, Stop, TableAccess};

use super::Flow;
use super::asks::{Graph, asked_for};
use super::boxes::{Child, boxes};
use super::pages::{for_browser, pages};
use super::source::Source;
use super::texts::{count, path_of};
use crate::request::app_of;
use crate::run::ReaderFacts;
use crate::tree::{Reason, TreeFacts};

/// The flows of the Apps whose reader follows the code of a request with no
/// fixed names, by App.
pub(crate) fn flows(map: &Map, all: &[ReaderFacts], listed: &TreeFacts) -> Vec<Flow> {
    let mut flows = Vec::new();
    for reader in all.iter().filter(|reader| reader.facts.can_reach) {
        let mut starts: BTreeMap<&StableName, Vec<&RouteStart>> = BTreeMap::new();
        for start in &reader.facts.starts {
            if let Some(app) = app_of(map, &start.owner) {
                starts.entry(&app.name).or_default().push(start);
            }
        }
        let graph = Graph::new(&reader.facts.steps);
        for (app, starts) in starts {
            flows.extend(flow(map, reader, listed, &graph, app, &starts));
        }
    }
    flows
}

fn part<'a>(map: &'a Map, name: &StableName) -> Option<&'a Part> {
    let at = map.parts.binary_search_by(|part| part.name.cmp(name));
    at.ok().map(|at| &map.parts[at])
}

fn flow(
    map: &Map,
    reader: &ReaderFacts,
    listed: &TreeFacts,
    graph: &Graph,
    app: &StableName,
    starts: &[&RouteStart],
) -> Option<Flow> {
    let app = part(map, app)?;
    let own = |part: &&Part| app_of(map, &part.name).is_some_and(|own| own.name == app.name);
    let (folder, file) = app.code.path.rsplit_once('/')?;
    let home = listed.folders.get(&app.name).map_or(".", String::as_str);
    if home == folder {
        // The code is not in a folder of its own.
        return None;
    }
    let ending = file.rsplit_once('.').map_or("", |(_, ending)| ending);
    let is_code = |path: &str| path.rsplit_once('.').is_some_and(|(_, own)| own == ending);
    let below = |path: &str, folder: &str| {
        folder == "."
            || path
                .strip_prefix(folder)
                .is_some_and(|rest| rest.starts_with('/'))
    };
    let files: Vec<&str> = listed.reasons.keys().map(String::as_str).collect();
    let source = Source::new(folder, &files);

    // 1. What the requests of the App reach.
    let handlers: BTreeSet<&Stop> = starts
        .iter()
        .filter_map(|start| start.to.as_ref())
        .collect();
    let reached = graph.reached(handlers.iter().copied());
    let tables = &reader.facts.tables;
    let tables = tables.iter().filter(|table| reached.contains(&table.from));

    // 2. The folders and the files of `src/`.
    let mut children: BTreeMap<String, Child> = BTreeMap::new();
    for path in files.iter().filter(|path| is_code(path)) {
        let left = matches!(listed.reasons.get(*path), Some(Reason::Left(_)));
        if let Some(name) = source.child(path).filter(|_| !left) {
            children.entry(name).or_default();
        }
    }
    let mut homes: BTreeMap<StableName, String> = BTreeMap::new();
    for part in map
        .parts
        .iter()
        .filter(own)
        .filter(|part| part.name != app.name)
    {
        let Some(name) = source.child(&part.code.path) else {
            continue;
        };
        let child = children.entry(name.clone()).or_default();
        child.see(part, folder, &name);
        homes.insert(part.name.clone(), name);
    }
    let mut ways: BTreeMap<String, usize> = BTreeMap::new();
    let mut places: BTreeSet<&str> = BTreeSet::new();
    for start in starts {
        let answer = start.to.as_ref().map_or(&start.place.path, |to| &to.path);
        if let Some(child) = source
            .child(answer)
            .and_then(|name| children.get_mut(&name))
        {
            child.urls.insert(path_of(&start.label));
        }
        if let Some(name) = source.child(&start.way_in) {
            *ways.entry(name).or_default() += 1;
        }
        places.insert(&start.place.path);
    }
    let most = ways
        .iter()
        .max_by_key(|(name, count)| (**count, std::cmp::Reverse(*name)));
    let way_in = most.map(|(name, _)| name.clone())?;
    for stop in &reached {
        if let Some(child) = source
            .child(&stop.path)
            .and_then(|name| children.get_mut(&name))
        {
            child.reached = true;
        }
    }
    let (mut reads, mut writes) = (false, false);
    let mut all_tables = BTreeSet::new();
    for table in tables {
        reads |= table.access == TableAccess::Read;
        writes |= table.access == TableAccess::Write;
        all_tables.insert(&table.table);
        if let Some(child) = source
            .child(&table.from.path)
            .and_then(|name| children.get_mut(&name))
        {
            *child.tables.entry(&table.table).or_default() += 1;
        }
    }

    // 3. The pages and the files for the browser.
    let browser = map.parts.iter().filter(own).find(|part| {
        part.is_folder_part()
            && reader
                .facts
                .served
                .iter()
                .any(|served| served.to_path == part.name.key())
    });
    let in_browser = |path: &str| browser.is_some_and(|part| below(path, part.name.key()));
    let shown: BTreeSet<&str> = reached
        .iter()
        .map(|stop| stop.path.as_str())
        .filter(|path| !is_code(path) && !in_browser(path))
        .collect();
    for (from, to) in graph.steps() {
        if shown.contains(to.path.as_str())
            && reached.contains(from)
            && let Some(child) = source
                .child(&from.path)
                .and_then(|name| children.get_mut(&name))
        {
            child.pages.insert(&to.path);
        }
    }
    let loaded: Vec<&str> = reached
        .iter()
        .map(|stop| stop.path.as_str())
        .filter(|path| in_browser(path))
        .collect();
    let loads = if loaded.iter().any(|path| path.ends_with("js")) {
        Some("loads scripts")
    } else {
        (!loaded.is_empty()).then_some("loads styles")
    };

    // 4. Who uses and who asks whom.
    for relation in &map.relations {
        let home = |name: &StableName, path: &str| match homes.get(name) {
            Some(home) => Some(home.clone()),
            None => (*name == app.name).then(|| source.child(path)).flatten(),
        };
        for found in &relation.found {
            let Some(from) = home(&relation.from, &found.place.path) else {
                continue;
            };
            if let Some(to) = homes.get(&relation.to) {
                if *to != from
                    && let Some(child) = children.get_mut(to)
                {
                    child.users.insert(from);
                }
            } else if let Some(to) = part(map, &relation.to)
                && to.role == Role::Outside
                && let Some(child) = children.get_mut(&from)
            {
                child
                    .services
                    .insert((&to.label, found.fact == FactKind::SendsMail));
            }
        }
    }
    let mut made = boxes(&children, folder, &way_in);
    let columns: HashMap<&str, _> = made
        .iter()
        .map(|(name, item)| (name.as_str(), item.column))
        .collect();
    let found = asked_for(graph, &reached, &source, &columns);
    let mut asks: BTreeSet<(String, String)> = found.pairs;
    let answers = made
        .iter()
        .filter(|(_, item)| item.urls > 0 && item.column == super::Column::Answers);
    asks.extend(answers.map(|(name, _)| (way_in.clone(), name.clone())));
    super::boxes::name_askers(&mut made, &asks);

    // 5. The words of the folders at the top.
    let mut tops: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (path, from) in found.outside {
        let own = if home == "." {
            Some(path)
        } else {
            path.strip_prefix(home)
                .and_then(|rest| rest.strip_prefix('/'))
        };
        if let Some((top, _)) = own
            .filter(|_| is_code(path))
            .and_then(|own| own.split_once('/'))
        {
            tops.entry(top.to_owned()).or_default().insert(from);
        }
    }
    let paths: BTreeSet<&str> = starts.iter().map(|start| path_of(&start.label)).collect();
    let mut summary = vec![format!(
        "{} in {}",
        count(paths.len(), "URL", "URLs"),
        count(places.len(), "file", "files")
    )];
    if !all_tables.is_empty() {
        summary.push(format!(
            "a request can reach {}",
            count(all_tables.len(), "table", "tables")
        ));
    }
    // Not a layout or a part of a page.
    let direct: BTreeSet<&str> = children
        .values()
        .flat_map(|child| &child.pages)
        .copied()
        .collect();
    if !direct.is_empty() {
        summary.push(format!("{} shown", count(direct.len(), "page", "pages")));
    }
    let way = made.get_mut(&way_in)?;
    way.lines.insert(0, summary[0].clone());
    let part_of = |name: &String| made.get(name).map(|item| item.part.clone());
    let mut homes: BTreeMap<StableName, StableName> = homes
        .iter()
        .filter_map(|(part, name)| Some((part.clone(), made.get(name)?.part.clone())))
        .collect();
    // The code of the App itself, by its file.
    for (name, item) in made.iter().filter(|(name, _)| !name.ends_with('/')) {
        homes.insert(
            StableName::from_text(&format!("file:{folder}/{name}")),
            item.part.clone(),
        );
    }
    Some(Flow {
        app: app.name.clone(),
        source: folder.to_owned(),
        files: files.iter().filter(|path| below(path, folder)).count(),
        homes,
        asks: asks
            .iter()
            .filter_map(|(a, b)| Some((part_of(a)?, part_of(b)?)))
            .collect(),
        pages: pages(&shown, &files, home, folder),
        browser: browser.map(|part| for_browser(part, loads)),
        store_word: match (reads, writes) {
            (true, true) => Some("reads and writes"),
            (true, false) => Some("reads"),
            (false, true) => Some("writes"),
            (false, false) => None,
        }
        .map(str::to_owned),
        tops: tops
            .into_iter()
            .map(|(top, from)| (top, super::texts::for_whom(&from, 28)))
            .collect(),
        summary: summary.join(" · "),
        boxes: made.into_values().collect(),
    })
}
