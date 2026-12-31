//! The map data of one tree from the facts of the readers (07a): the
//! check, the join of the hosted Apps (D423), the join (07e), the join of the jobs (21c), the address join
//! (22a), the path join (22c), the catalog join (21a), the folders that the code reads (28a), the merge, the descriptions, the files and their hashes, what
//! the map did not look for, and the final sort.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{FORMAT, FromFiles, Map, Part, PartFact, StableName, TableMade, Tree};

use crate::addresses::address_join;
use crate::calls::calls_uses;
use crate::check::check_facts;
use crate::content::{PartContent, contents};
use crate::describe::description;
use crate::error::CoreError;
use crate::files::owned_files;
use crate::flow::{Flow, flows};
use crate::folder_parts;
use crate::hosted::join_hosted;
use crate::join::joined_uses;
use crate::merge::merge;
use crate::not_looked_for::not_looked_for;
use crate::not_read::{left_out, not_read};
use crate::reach::{self, Reach};
use crate::request::{Declared, add_urls, nest, shown};
use crate::run::ReaderFacts;
use crate::runs::runs_uses;
use crate::sentence::first_sentence;
use crate::served::served_uses;
use crate::services::catalog_join;
use crate::shown_at::add_shown_at;
use crate::source::FileBytes;
use crate::tree::{self, TreeFacts};

/// The map data of a tree, and the content of each part, which the core
/// keeps beside it (07a). The content is never in the map data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreMap {
    pub map: Map,
    /// One item for each part, sorted by `part`.
    pub contents: Vec<PartContent>,
    /// What the list "Parts" needs (33a).
    pub tree: TreeFacts,
    /// The routes that reach each file (33b); never in the map data.
    pub reach: Reach,
    /// The manifests that a reader read with no answer of the command of
    /// the language (05a); never in the map data.
    pub from_files: Vec<FromFiles>,
    /// The files that say which parts there are and that a reader could not
    /// read, or that are empty (29a, D985), in byte order; never in the map
    /// data.
    pub unread: Vec<ikarita_model::Unread>,
    /// The Apps whose picture has the columns of 33c; never in the map data.
    pub flows: Vec<Flow>,
    /// The tables of the models of each App (33f); never in the map data.
    pub tables: crate::request::Tables,
    /// Where the code makes each table of a request, by name (36b); never in
    /// the map data.
    pub tables_made: Vec<TableMade>,
    /// What the files of an App do (33g); never in the map data.
    pub work: crate::request::Work,
}

impl CoreMap {
    /// The map of an older commit, with only what the tool keeps of it.
    #[must_use]
    pub fn stored(map: Map, contents: Vec<PartContent>, tree: TreeFacts) -> Self {
        CoreMap {
            map,
            contents,
            tree,
            reach: Reach::default(),
            from_files: Vec::new(),
            unread: Vec::new(),
            flows: Vec::new(),
            tables: Default::default(),
            tables_made: Vec::new(),
            work: Default::default(),
        }
    }
}

/// Makes the map data from the facts of the readers that ran. `files`
/// gives the bytes of the files of the tree for the hashes of the contents;
/// with none, there is no hash.
///
/// # Errors
///
/// `Internal` for a failed check of the facts or map data that breaks a
/// rule of the model; `ReadFailed` for a file that cannot be read.
pub fn build_map(
    tree: &Tree,
    mut all: Vec<ReaderFacts>,
    files: Option<&dyn FileBytes>,
) -> Result<CoreMap, CoreError> {
    // Each step sorts what it uses, so the order in which the readers
    // finish does not count.
    all.sort_by_key(|facts| facts.reader);
    for facts in &mut all {
        facts.facts.sort();
    }
    check_facts(tree, &all)?;
    // The Apps that only build the code of another App go into it (D423).
    join_hosted(&mut all);
    crate::local::join_local(&mut all);
    folder_parts::add_served(&mut all, &tree.files);
    folder_parts::join_static(&mut all);
    nest(&mut all);
    // The pages of an App in the folder of another reader (33b).
    let pages = shown(&mut all);
    let (mut uses, mut joined) = joined_uses(&all, &tree.files);
    let (served, entries, servers) = served_uses(&all, &tree.files);
    uses.extend(pages);
    uses.extend(served);
    joined.extend(entries);
    // The line from a website to its API (22c).
    let (calls, entries) = calls_uses(&all, &servers);
    uses.extend(calls);
    joined.extend(entries);
    // The join of the jobs (21c).
    let (runs, entries) = runs_uses(&all, &tree.files);
    uses.extend(runs);
    joined.extend(entries);
    // The address join (22a), on the relations of the code, then the
    // catalog join (21a): the services, the databases and the web
    // addresses.
    let addresses = address_join(&all, &uses, &tree.files);
    let (services, packages) = catalog_join(&all, &addresses.services);
    uses.extend(packages);
    uses.extend(addresses.own);
    uses.extend(addresses.web_uses);
    // The folders that the code reads (28a).
    let reads = folder_parts::reads(&all, &tree.files);
    uses.extend(reads.uses);
    joined.extend(reads.entries);
    // The code that no manifest and no reader has (39d).
    joined.extend(crate::outside::outside(tree));
    let mut parts: Vec<&PartFact> = all
        .iter()
        .flat_map(|facts| &facts.facts.parts)
        .chain(&services)
        .chain(&addresses.web_parts)
        .chain(&reads.parts)
        .collect();
    let not_owned = not_owned(&all);
    let mut owned = owned_files(&tree.files, &parts, &not_owned);
    // A folder with nothing in it is no part, with no line (28a).
    let empty = folder_parts::empty(&parts, &owned);
    parts.retain(|part| !empty.contains(&part.name));
    uses.retain(|fact| !empty.contains(&fact.to));
    owned.retain(|name, _| !empty.contains(name));
    let parents: HashMap<StableName, Option<StableName>> = parts
        .iter()
        .map(|part| (part.name.clone(), part.parent.clone()))
        .collect();
    let relations = merge(uses, &parents);
    let contents = files.map_or(Ok(Vec::new()), |files| contents(&parts, &owned, files))?;
    let listed = tree::facts(tree, &all, &parts, &owned);
    let mut map = Map {
        format: FORMAT,
        parts: parts.iter().map(|part| map_part(part, &owned)).collect(),
        relations,
        not_looked_for: not_looked_for(&all, joined),
        left_out: left_out(&parts),
        not_read: not_read(&tree.files),
    };
    folder_parts::add_holders(&mut map);
    let starts = all.iter().flat_map(|facts| &facts.facts.starts);
    add_urls(&mut map, &Declared::new(starts));
    add_shown_at(&mut map);
    map.sort();
    map.check().map_err(|problem| CoreError::Internal {
        message: format!("the map data breaks a rule of the model: {problem}"),
    })?;
    let mut reach = reach::reach(&map, &all);
    let flows = flows(&map, &all, &listed);
    let tables = crate::request::tables(&map, &all);
    let tables_made = tables_made(&all);
    let mut work = crate::request::work(&all);
    work.onward = std::mem::take(&mut reach.onward);
    work.counts = tables
        .iter()
        .map(|(app, own)| (app.clone(), own.len()))
        .collect();
    // An App of Python has the number of the first picture.
    let python = flows.iter().filter(|own| own.app.is_python_app());
    let python = python.filter(|own| own.all_tables > 0);
    work.counts
        .extend(python.map(|own| (own.app.clone(), own.all_tables)));
    let unread = crate::unread::unread(tree, &all);
    Ok(CoreMap {
        map,
        contents,
        tree: listed,
        reach,
        from_files: all
            .into_iter()
            .flat_map(|facts| facts.facts.from_files)
            .collect(),
        unread,
        flows,
        tables,
        tables_made,
        work,
    })
}

/// The files that no part owns. A reader does not know the files of the other
/// ones: the `tests/` that a website leaves out can be a Go package.
fn not_owned(all: &[ReaderFacts]) -> HashSet<&str> {
    let mut found = HashSet::new();
    for (at, own) in all.iter().enumerate() {
        let others = all.iter().enumerate().filter(|(other, _)| *other != at);
        let parts = others.flat_map(|(_, other)| &other.facts.parts);
        let claimed: HashSet<&str> = parts
            .flat_map(|part| part.own_files.iter().map(String::as_str))
            .collect();
        let files = own.facts.not_owned.iter().map(String::as_str);
        found.extend(files.filter(|path| !claimed.contains(path)));
    }
    found
}

/// Where the code makes each table. Two languages can each have the table: a
/// person sees both places.
fn tables_made(all: &[ReaderFacts]) -> Vec<TableMade> {
    let mut found: BTreeMap<&str, TableMade> = BTreeMap::new();
    for own in all.iter().flat_map(|own| &own.facts.tables_made) {
        let made = found.entry(&own.table).or_insert_with(|| TableMade {
            places: Vec::new(),
            ..own.clone()
        });
        if made.columns != own.columns {
            // The code does not say which one runs.
            made.columns = made.columns.take().or_else(|| own.columns.clone());
            if let Some(columns) = &mut made.columns {
                columns.is_open = true;
            }
        }
        if made.relations != own.relations {
            made.relations = made.relations.take().or_else(|| own.relations.clone());
            if let Some(relations) = &mut made.relations {
                relations.is_open = true;
            }
        }
        for place in &own.places {
            if !made.places.contains(place) {
                made.places.push(place.clone());
            }
        }
        if made.words.is_none() {
            made.words.clone_from(&own.words);
        }
    }
    let mut found: Vec<TableMade> = found.into_values().collect();
    for own in &mut found {
        own.words = own.words.take().and_then(|mut words| {
            if words.in_class {
                words.text = first_sentence(&words.text)?;
            }
            Some(words)
        });
    }
    found
}

/// The `Part` of a `PartFact`: its fields, without `ownFiles`, `folder`
/// and `sharedNames`, with its description and its files. A folder part
/// gets its facts from its files (28a).
pub(crate) fn map_part(part: &PartFact, owned: &BTreeMap<StableName, Vec<String>>) -> Part {
    let mut made = Part {
        name: part.name.clone(),
        kind: part.kind.clone(),
        role: part.role,
        form: part.form,
        word: part.word.clone(),
        label: part.label.clone(),
        stations: part.stations.clone(),
        parent: part.parent.clone(),
        outputs: part.outputs.clone(),
        description: description(part),
        facts: part.facts.clone(),
        tags: part.tags.clone(),
        entry_points: part.entry_points.clone(),
        pages: part.pages.clone(),
        code: part.code.clone(),
        span: part.span.clone(),
        files: owned.get(&part.name).cloned().unwrap_or_default(),
    };
    folder_parts::describe(&mut made, part);
    made
}

#[cfg(test)]
mod tests;
