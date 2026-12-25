//! The part that home has open (07b).

use std::collections::BTreeSet;

use ikarita_model::{FactKind, Map, Output, Relation, StableName};

use crate::build::CoreMap;
use crate::request::paths_by_app;

/// The part that home has open (07b, D42, D109): the one code part of
/// level 1 when it has a level, else `None`. The other roles do not count.
#[must_use]
pub fn home_open(map: &Map) -> Option<StableName> {
    let mut code = map
        .parts
        .iter()
        .filter(|part| part.parent.is_none() && part.role.is_code());
    let only = code.next()?;
    if code.next().is_some() {
        return None;
    }
    let has_level = map
        .parts
        .iter()
        .any(|part| part.parent.as_ref() == Some(&only.name));
    has_level.then(|| only.name.clone())
}

/// The part that the page has open at home: the only App of level 1, else the
/// only App whose picture follows a request (33a, 33c) when it is in the root
/// folder, or when it has the columns of 33c and each other part is a library
/// or a folder. A library, and an engine that another App mounts, do not count
/// (D899). When several Apps answer, it is the App in the root folder with
/// more than half of the addresses (D909). Else level 1 shows them all first.
#[must_use]
pub fn page_home(now: &CoreMap) -> Option<StableName> {
    if let Some(only) = home_open(&now.map) {
        return Some(only);
    }
    let answers = crate::request::apps_that_answer(&now.map);
    let flows = now.flows.iter().map(|flow| &flow.app);
    let all: BTreeSet<&StableName> = flows.chain(answers).collect();
    // An engine that an App mounts, or a library, answers only inside an App.
    let is_whole = |app: &&StableName| {
        let mut parts = now.map.parts.iter();
        let is_library = parts.any(|part| part.name == **app && part.outputs == [Output::Library]);
        let mounts = |relation: &Relation| {
            let mut found = relation.found.iter();
            relation.to == **app
                && all.contains(&relation.from)
                && found.any(|found| found.fact == FactKind::PackageDependency)
        };
        !is_library && !now.map.relations.iter().any(mounts)
    };
    let whole: BTreeSet<&StableName> = all.iter().copied().filter(is_whole).collect();
    let inside: BTreeSet<&StableName> = all.difference(&whole).copied().collect();
    let all = if whole.is_empty() { all } else { whole };
    let in_root = |app: &StableName| now.tree.folders.get(app).is_some_and(|path| path == ".");
    if all.len() > 1 {
        let paths = paths_by_app(&now.map);
        let own = paths.iter().filter(|(app, _)| !inside.contains(*app));
        let total: usize = own.map(|(_, paths)| paths.len()).sum();
        let mut roots = all.into_iter().filter(|app| in_root(app));
        let main = roots.find(|app| paths.get(app).is_some_and(|own| 2 * own.len() > total));
        return main.cloned();
    }
    let app = all.first()?;
    let is_root = in_root(app);
    let is_flow = now.flows.iter().any(|flow| &flow.app == *app);
    let others = now.map.parts.iter().all(|part| {
        part.parent.is_some()
            || !part.role.is_code()
            || part.name == **app
            || part.is_folder_part()
            || part.outputs == [Output::Library]
    });
    (is_root || (is_flow && others)).then(|| (*app).clone())
}
