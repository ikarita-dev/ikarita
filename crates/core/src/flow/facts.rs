//! The flow of each App from the steps of its reader (33c): what the
//! requests reach in each folder and file of `src/`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{
    FactKind, Map, Part, Role, RouteStart, StableName, Stop, TableAccess, is_browser_file,
    is_query_file,
};

use super::Flow;
use super::asks::{Graph, asked_for};
use super::boxes::{Child, boxes, first_file, part};
use super::browser::for_browser;
use super::module::{add_users, ending_of, frame_name, held, other_apps, pages_of_module};
use super::outside::sends_mail;
use super::pages::pages;
use super::source::{OTHERS, Source, inside, joined};
use super::texts::{path_of, store_word, summary, tops};
use super::ways::{answered, main_folder, name_ways, other_programs, ways};
use crate::request::{app_of, names_type, type_lines};
use crate::run::ReaderFacts;
use crate::tree::{Reason, TreeFacts};

/// The flow of one App; `None` when no folder has its code.
pub(super) fn flow(
    map: &Map,
    reader: &ReaderFacts,
    listed: &TreeFacts,
    graph: &Graph,
    app: &StableName,
    starts: &[&RouteStart],
) -> Option<Flow> {
    let app = part(map, app)?;
    let own = |part: &&Part| app_of(map, &part.name).is_some_and(|own| own.name == app.name);
    let path = app.code.path.as_str();
    let folder = path.rsplit_once('/').map_or(".", |(folder, _)| folder);
    let home = listed.folders.get(&app.name).map_or(".", String::as_str);
    let ending = ending_of(&starts.first()?.way_in);
    // The App is its manifest, and its code is in several folders (33e).
    let is_module = ending_of(path) != ending;
    if home == folder && !is_module {
        // No folder for the code.
        return None;
    }
    // A reader that knows the ways in: the folder with the code of the main
    // one (33k).
    let inner = main_folder(&app.name, &reader.facts.ways_in, starts, graph);
    let inner = inner.filter(|own| is_module && inside(folder, own).is_some());
    let is_inner = inner.is_some();
    let folder = inner.as_deref().unwrap_or(folder);
    let is_code = |path: &str| ending_of(path) == ending;
    let below = |path: &str, folder: &str| inside(folder, path).is_some();
    let files: Vec<&str> = listed.reasons.keys().map(String::as_str).collect();
    // 1. What the requests of the App reach.
    let handlers: BTreeSet<&Stop> = starts
        .iter()
        .filter_map(|start| start.to.as_ref())
        .collect();
    let reached = graph.reached(handlers.iter().copied());
    let tables = &reader.facts.tables;
    let tables = tables.iter().filter(|table| reached.contains(&table.from));
    let uses: Vec<&Stop> = tables.clone().map(|table| &table.from).collect();

    // 2. The folders and the files of `src/`, or of the module.
    let others = if is_module {
        other_apps(map, listed, home)
    } else {
        Vec::new()
    };
    let is_left = |path: &str| matches!(listed.reasons.get(path), Some(Reason::Left(_)));
    let is_own = |path: &&&str| {
        below(path, folder)
            && is_code(path)
            && !is_left(path)
            && !others.iter().any(|other| below(path, other))
    };
    let code: Vec<&str> = files.iter().filter(is_own).copied().collect();
    let source = if is_module {
        let mut on_path: BTreeSet<&str> = reached.iter().map(|stop| stop.path.as_str()).collect();
        on_path.extend(starts.iter().map(|start| start.way_in.as_str()));
        Source::of_module(folder, &code, |path| on_path.contains(path))
    } else {
        Source::new(folder, &files)
    };
    let mut children: BTreeMap<String, Child> = BTreeMap::new();
    for name in code.iter().filter_map(|path| source.child(path)) {
        children.entry(name).or_default().files += 1;
    }
    let mut homes: BTreeMap<StableName, String> = BTreeMap::new();
    let mut split = None;
    for part in map
        .parts
        .iter()
        .filter(own)
        .filter(|part| part.name != app.name)
    {
        if source.is_split(part) {
            split = Some(part);
            continue;
        }
        let Some(name) = source.child(&part.code.path) else {
            continue;
        };
        if source.is_module() && !children.contains_key(&name) {
            continue;
        }
        let child = children.entry(name.clone()).or_default();
        if source.is_box(part, &name) {
            child.part = Some(part);
        }
        child.see(part, folder, &name);
        homes.insert(part.name.clone(), name);
    }
    for start in starts {
        let answer = start.to.as_ref().map_or(&start.place.path, |to| &to.path);
        if let Some(child) = source
            .child(answer)
            .and_then(|name| children.get_mut(&name))
        {
            child.urls.insert(path_of(&start.label));
        }
    }
    let ways = ways(&app.name, &reader.facts.ways_in, starts, &source);
    let way_in = &ways.first()?.name;
    let is_alone = !map
        .parts
        .iter()
        .any(|part| part.parent.as_ref() == Some(&app.name));
    let own_box = match split {
        Some(part) => first_file(&children, way_in).map(|name| (part, name)),
        None if is_alone => source.child(path).map(|name| (app, name)),
        None => None,
    };
    // The box of the module, or of the App when no part is inside: it has
    // the card and the mark of this part.
    if let Some((part, name)) = own_box.filter(|(_, name)| children.contains_key(name)) {
        homes.insert(part.name.clone(), name.clone());
        children.entry(name).or_default().part = Some(part);
    }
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

    // The SQL of a reader does not say which App has a table: two Apps with
    // requests have no number of all tables.
    let is_only = starts.len() == reader.facts.starts.len();
    let all = reader.facts.all_tables.iter().filter(|_| is_only);
    let all = all.chain(all_tables.iter().copied());
    let all = all.collect::<BTreeSet<_>>().len();

    // 3. The pages and the files for the browser.
    let served = |part: &Part| {
        let mut served = reader.facts.served.iter();
        part.is_folder_part() && served.any(|served| served.to_path == part.name.key())
    };
    let statics: Vec<&Part> = map
        .parts
        .iter()
        .filter(|part| own(part) && served(part))
        .collect();
    let in_static = |path: &str| statics.iter().any(|part| below(path, part.name.key()));
    let others = reached.iter().map(|stop| stop.path.as_str());
    let (loaded, shown): (BTreeSet<&str>, BTreeSet<&str>) = others
        .filter(|path| !is_code(path) && !is_query_file(path))
        .partition(|path| in_static(path) || is_browser_file(path));
    // The folders that the picture shows with their code.
    let mut taken: Vec<String> = if is_module {
        let folders = children.keys().filter_map(|name| name.strip_suffix('/'));
        folders.map(|name| joined(folder, name)).collect()
    } else {
        vec![folder.to_owned()]
    };
    let pages = if is_module {
        let statics = statics.iter().map(|part| part.name.key().to_owned());
        let boxes: Vec<String> = taken.iter().cloned().chain(statics).collect();
        pages_of_module(&shown, &files, home, &boxes)
    } else {
        pages(&shown, &files, home, folder)
    };
    taken.extend(pages.iter().map(|pages| pages.path.clone()));
    let browsers = for_browser(&loaded, &statics, &files, home, &taken);
    for (from, to) in graph.steps() {
        if shown.contains(to.path.as_str())
            && is_code(&from.path)
            && reached.contains(from)
            && let Some(child) = source
                .child(&from.path)
                .and_then(|name| children.get_mut(&name))
        {
            child.pages.insert(&to.path);
        }
    }
    // Not a layout or a part of a page.
    let direct: BTreeSet<&str> = children
        .values()
        .flat_map(|child| &child.pages)
        .copied()
        .collect();
    if is_module {
        // A page can be in a folder with code: `internal/views/a.templ`.
        for path in &shown {
            let own = source.child(path);
            if let Some(child) = own.and_then(|own| children.get_mut(&own)) {
                child.pages.insert(path);
            }
        }
    }

    // 4. Who uses and who asks whom.
    let types = type_lines(reader);
    for relation in &map.relations {
        let is_split = |name: &StableName| split.is_some_and(|part| part.name == *name);
        let home = |name: &StableName, path: &str| match homes.get(name) {
            Some(home) if !is_split(name) => Some(home.clone()),
            _ if *name == app.name || is_split(name) => source.child(path),
            _ => None,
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
                && !names_type(&types, found)
                && let Some(child) = children.get_mut(&from)
            {
                let mail = found.fact == FactKind::SendsMail || sends_mail(&to.word);
                child.services.insert((&to.label, mail));
            }
        }
    }
    if is_module {
        add_users(&mut children, graph, &reached, &source);
    }
    let mut made = boxes(&children, folder, &ways);
    let columns: HashMap<&str, _> = made
        .iter()
        .map(|(name, item)| (name.as_str(), item.column))
        .collect();
    let found = asked_for(graph, &reached, &uses, &source, &columns);
    let mut asks: BTreeSet<(String, String)> = found.pairs;
    asks.extend(answered(&made, &ways, starts, &source));
    super::boxes::name_askers(&mut made, &asks);

    // 5. The words of the folders at the top.
    let outside = found.outside.into_iter().filter(|(path, _)| is_code(path));
    let mut tops = tops(outside, home);
    if is_inner {
        tops.extend(other_programs(starts, home, folder));
    }
    let limits = reader.facts.not_followed.iter();
    let mut limits = limits.filter(|own| own.app == app.name);
    let unread: BTreeSet<&String> = limits.clone().flat_map(|own| &own.unread).collect();
    let has_gap = limits.any(|own| !own.gaps.is_empty());
    let summary = summary(starts, has_gap, all_tables.len(), &unread, direct.len());
    name_ways(&mut made, &ways, starts, &source, has_gap);
    let part_of = |name: &String| made.get(name).map(|item| item.part.clone());
    let mut homes: BTreeMap<StableName, StableName> = homes
        .iter()
        .filter_map(|(part, name)| Some((part.clone(), made.get(name)?.part.clone())))
        .collect();
    // The code of the App itself, by its file.
    for (name, item) in made.iter().filter(|(name, _)| !name.ends_with('/')) {
        homes.insert(
            StableName::from_text(&format!("file:{}", joined(folder, name))),
            item.part.clone(),
        );
    }
    if let Some(item) = made.get(OTHERS) {
        let is_other = |path: &&&str| source.child(path).as_deref() == Some(OTHERS);
        let others = code.iter().filter(is_other);
        let name = |path: &&str| StableName::from_text(&format!("file:{path}"));
        homes.extend(others.map(|path| (name(path), item.part.clone())));
    }
    // A static folder deeper in the folder of the files for the browser.
    for browser in &browsers {
        let held = |part: &&&Part| below(part.name.key(), &browser.path);
        let held = statics.iter().filter(held);
        homes.extend(held.map(|part| (part.name.clone(), browser.part.clone())));
    }
    let (name, held) = if is_inner {
        let seen = files.iter().copied().filter(|path| !is_left(path));
        let held = held(seen, home, [].iter(), |path| below(path, folder));
        (format!("{}/", inside(home, folder).unwrap_or(folder)), held)
    } else if is_module {
        taken.extend(browsers.iter().map(|own| own.path.clone()));
        let is_drawn = |path: &str| {
            taken.iter().any(|own| below(path, own)) || code.binary_search(&path).is_ok()
        };
        let seen = files.iter().copied().filter(|path| !is_left(path));
        let held = held(seen, home, made.keys(), is_drawn);
        let coded = map.parts.iter().filter(own);
        let coded = coded.filter(|part| is_code(&part.code.path));
        (frame_name(coded), held)
    } else {
        let name = folder.rsplit('/').next().unwrap_or_default();
        (format!("{name}/"), BTreeSet::new())
    };
    Some(Flow {
        app: app.name.clone(),
        source: folder.to_owned(),
        name,
        held,
        split: split.map(|part| part.name.clone()),
        files: if is_module {
            code.len()
        } else {
            files.iter().filter(|path| below(path, folder)).count()
        },
        homes,
        asks: asks
            .iter()
            .filter_map(|(a, b)| Some((part_of(a)?, part_of(b)?)))
            .collect(),
        pages,
        browsers,
        tables: all_tables.len(),
        all_tables: all,
        types,
        store_word: store_word(reads, writes).map(str::to_owned),
        tops,
        summary: summary.join(" · "),
        boxes: made.into_values().collect(),
    })
}
