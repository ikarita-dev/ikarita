//! The map data of one tree from the facts of the readers (07a): the
//! check, the merge, the descriptions, the files and their hashes, what
//! the map did not look for, and the final sort.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{FORMAT, Map, Part, PartFact, Span, StableName, Tree, UsesTarget};

use crate::check::check_facts;
use crate::describe::description;
use crate::error::CoreError;
use crate::files::owned_files;
use crate::hash::{file_hash, span_hash};
use crate::merge::{Use, merge};
use crate::not_looked_for::not_looked_for;
use crate::run::ReaderFacts;
use crate::source::FileBytes;

/// The map data of a tree, and the content of each part, which the core
/// keeps beside it (07a). The content is never in the map data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoreMap {
    pub map: Map,
    /// One item for each part, sorted by `part`.
    pub contents: Vec<PartContent>,
}

/// The hashes of the content of one part (07a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartContent {
    pub part: StableName,
    /// One item for each path of `files` of the part, in the same order.
    pub files: Vec<FileHash>,
    /// The hash of the span, or `None` when the part has no span.
    pub span: Option<String>,
}

/// The hash of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileHash {
    pub path: String,
    pub sha256: String,
}

/// Makes the map data from the facts of the readers that ran. `files`
/// gives the bytes of the files of the tree.
///
/// # Errors
///
/// `Internal` for a failed check of the facts or map data that breaks a
/// rule of the model; `ReadFailed` for a file that cannot be read.
pub fn build_map(
    tree: &Tree,
    mut all: Vec<ReaderFacts>,
    files: &dyn FileBytes,
) -> Result<CoreMap, CoreError> {
    // Each step sorts what it uses, so the order in which the readers
    // finish does not count.
    all.sort_by_key(|facts| facts.reader);
    for facts in &mut all {
        facts.facts.sort();
    }
    check_facts(tree, &all)?;
    let parts: Vec<&PartFact> = all.iter().flat_map(|facts| &facts.facts.parts).collect();
    let parents: HashMap<StableName, Option<StableName>> = parts
        .iter()
        .map(|part| (part.name.clone(), part.parent.clone()))
        .collect();
    let relations = merge(joined_uses(&all), &parents);
    let not_owned: HashSet<&str> = all
        .iter()
        .flat_map(|facts| &facts.facts.not_owned)
        .map(String::as_str)
        .collect();
    let owned = owned_files(&tree.files, &parts, &not_owned);
    let contents = contents(&parts, &owned, files)?;
    let mut map = Map {
        format: FORMAT,
        parts: parts.iter().map(|part| map_part(part, &owned)).collect(),
        relations,
        not_looked_for: not_looked_for(&all, Vec::new()),
    };
    map.sort();
    map.check().map_err(|problem| CoreError::Internal {
        message: format!("the map data breaks a rule of the model: {problem}"),
    })?;
    Ok(CoreMap { map, contents })
}

/// The facts "uses" after the join. The join by a shared name (07e) is
/// build step 8: until then, each fact with `to` passes as it is, and a
/// fact with `toName` gives no relation.
fn joined_uses(all: &[ReaderFacts]) -> Vec<Use> {
    all.iter()
        .flat_map(|facts| &facts.facts.uses)
        .filter_map(|fact| match &fact.target {
            UsesTarget::Part(to) => Some(Use {
                from: fact.from.clone(),
                to: to.clone(),
                fact: fact.fact,
                place: fact.place.clone(),
                name: None,
            }),
            UsesTarget::Shared(_) => None,
        })
        .collect()
}

/// The `Part` of a `PartFact`: its fields, without `ownFiles`, `folder`
/// and `sharedNames`, with its description and its files.
fn map_part(part: &PartFact, owned: &BTreeMap<StableName, Vec<String>>) -> Part {
    Part {
        name: part.name.clone(),
        kind: part.kind,
        label: part.label.clone(),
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
    }
}

/// The content of each part, sorted by part: the hash of each of its
/// files, and the hash of its span.
fn contents(
    parts: &[&PartFact],
    owned: &BTreeMap<StableName, Vec<String>>,
    files: &dyn FileBytes,
) -> Result<Vec<PartContent>, CoreError> {
    let mut spans: HashMap<&str, Vec<(&StableName, &Span)>> = HashMap::new();
    for part in parts {
        if let Some(span) = &part.span {
            spans
                .entry(span.path.as_str())
                .or_default()
                .push((&part.name, span));
        }
    }
    let read = |path: &str| {
        files.bytes(path).map_err(|error| CoreError::ReadFailed {
            path: path.to_owned(),
            message: error.to_string(),
        })
    };
    let mut sorted: Vec<&PartFact> = parts.to_vec();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));
    let mut contents = Vec::with_capacity(sorted.len());
    for part in sorted {
        let mut hashes = Vec::new();
        for path in owned.get(&part.name).into_iter().flatten() {
            let in_file: Vec<&Span> = spans
                .get(path.as_str())
                .into_iter()
                .flatten()
                .map(|(_, span)| *span)
                .collect();
            hashes.push(FileHash {
                path: path.clone(),
                sha256: file_hash(&read(path)?, &in_file),
            });
        }
        let span = match &part.span {
            None => None,
            Some(span) => {
                let inner: Vec<&Span> = spans
                    .get(span.path.as_str())
                    .into_iter()
                    .flatten()
                    .filter(|(other, inside)| {
                        *other != &part.name
                            && inside.first_line >= span.first_line
                            && inside.last_line <= span.last_line
                    })
                    .map(|(_, inside)| *inside)
                    .collect();
                Some(span_hash(&read(&span.path)?, span, &inner))
            }
        };
        contents.push(PartContent {
            part: part.name.clone(),
            files: hashes,
            span,
        });
    }
    Ok(contents)
}

#[cfg(test)]
mod tests;
