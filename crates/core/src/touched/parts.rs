//! The changed parts (D1043): each changed file that counts, in the part that holds it, and the URLs that use it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Map, Part, Role, StableName};

use super::files::{is_document, is_manifest, is_test};
use super::urls::{Routes, Url};
use super::{Found, Points};
use crate::build::CoreMap;
use crate::pages::map_folder;
use crate::reach::Reached;
use crate::request::app_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartState {
    New,
    Changed,
    Removed,
}

/// One changed part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TouchedPart {
    /// None for a changed file that a request uses and that is in no part.
    pub part: Option<StableName>,
    /// The file, or the folder of a part with more changed files.
    pub path: String,
    pub description: Option<String>,
    pub state: PartState,
    /// The URLs that use one of its changed files.
    pub urls: BTreeSet<Url>,
    /// True for a part whose changed files only list URLs: the router of a
    /// Rails, a Go or an Axum app. Each URL would "use" it.
    pub lists: bool,
}

/// The kind of a folder of content that the code reads: its documents are a
/// part of the app.
const CONTENT: &str = "content-folder";

/// The part that holds each file: the smallest one, for example a module and
/// not its crate.
struct Holders<'m>(HashMap<&'m str, &'m Part>);

impl<'m> Holders<'m> {
    fn of(map: &'m Map) -> Self {
        let mut found: HashMap<&str, &Part> = HashMap::new();
        let is_code = |part: &&Part| {
            let is_file = part.span.is_none();
            is_file
                && (matches!(part.role, Role::App | Role::Inside) || part.kind.as_str() == CONTENT)
        };
        for part in map.parts.iter().filter(is_code) {
            for path in part.files.iter().chain([&part.code.path]) {
                let own = found.entry(path).or_insert(part);
                if part.files.len() < own.files.len() {
                    *own = part;
                }
            }
        }
        Holders(found)
    }

    fn get(&self, path: &str) -> Option<&'m Part> {
        self.0.get(path).copied()
    }
}

/// The changed files of one part.
struct Changed<'m> {
    part: Option<&'m Part>,
    state: PartState,
    files: Vec<&'m str>,
    urls: BTreeSet<Url>,
    lists: bool,
}

/// The changed parts, the most used first, and the URLs of all of them.
pub(super) fn parts(
    points: &Points,
    routes: &Routes,
    routes_before: &Routes,
) -> (Vec<TouchedPart>, Found) {
    let (now, before) = (
        Holders::of(&points.now.map),
        Holders::of(&points.before.map),
    );
    let names = |map: &CoreMap| -> BTreeSet<StableName> {
        map.map.parts.iter().map(|part| part.name.clone()).collect()
    };
    let (names_now, names_before) = (names(points.now), names(points.before));
    let mut found = Found::default();
    let mut all: BTreeMap<String, Changed> = BTreeMap::new();
    let map_folder = format!("{}/", map_folder());
    for (letter, path) in points.files {
        if path.starts_with(&map_folder) || is_test(path) || is_manifest(path) {
            continue;
        }
        let is_removed = *letter == 'D';
        let (map, holders, routes_there) = if is_removed {
            (points.before, &before, routes_before)
        } else {
            (points.now, &now, routes)
        };
        let (part, reached) = (holders.get(path), map.reach.files.get(path));
        let is_content = part.is_some_and(|part| part.kind.as_str() == CONTENT);
        if (part.is_none() && reached.is_none())
            || (is_document(path) && !is_content && reached.is_none())
        {
            continue;
        }
        let uses = Uses::of(reached, routes_there, is_removed.then_some(routes));
        for url in &uses.sure {
            *found.sure.entry(url.clone()).or_default() += 1;
        }
        found.unsure.extend(uses.unsure);
        let app = part.and_then(|part| app_of(&map.map, &part.name));
        found.apps.extend(app.map(|app| app.name.clone()));
        let state = match part {
            Some(part) if is_removed && !names_now.contains(&part.name) => PartState::Removed,
            Some(part) if !is_removed && !names_before.contains(&part.name) => PartState::New,
            Some(_) => PartState::Changed,
            None if is_removed => PartState::Removed,
            None if *letter == 'A' => PartState::New,
            None => PartState::Changed,
        };
        let key = part.map_or(path.as_str(), |part| part.name.as_str());
        let own = all.entry(key.to_owned()).or_insert(Changed {
            part,
            state,
            files: Vec::new(),
            urls: BTreeSet::new(),
            lists: true,
        });
        own.files.push(path);
        own.urls.extend(uses.sure);
        own.lists &= uses.lists;
    }
    let mut parts: Vec<TouchedPart> = all.into_values().map(touched_part).collect();
    parts.sort_by(|a, b| {
        let key = |part: &TouchedPart| (part.state == PartState::Removed, part.lists);
        let used = b.urls.len().cmp(&a.urls.len());
        used.then(key(a).cmp(&key(b))).then(a.path.cmp(&b.path))
    });
    (parts, found)
}

fn touched_part(own: Changed) -> TouchedPart {
    let is_folder = own.part.is_some_and(|part| is_one_folder(part, &own.files));
    let path = match own.files.as_slice() {
        [file] if !is_folder => (*file).to_owned(),
        files => common_folder(files).unwrap_or_else(|| {
            let label = own.part.map(|part| part.label.clone());
            label.unwrap_or_else(|| files.concat())
        }),
    };
    let description = own.part.and_then(|part| part.description.as_ref());
    TouchedPart {
        part: own.part.map(|part| part.name.clone()),
        path,
        description: description.map(|own| own.summary.clone()),
        state: own.state,
        urls: own.urls,
        lists: own.lists,
    }
}

/// True for a part inside an App that is the folder of its files, as a
/// package of Go: the person knows it by the folder.
fn is_one_folder(part: &Part, files: &[&str]) -> bool {
    let name = part.name.as_str().split_once(':').map(|(_, name)| name);
    part.role == Role::Inside
        && files.iter().all(|file| {
            let folder = file.rsplit_once('/').map_or(".", |(folder, _)| folder);
            name == Some(folder)
        })
}

/// The deepest folder that holds all these files; none for the top folder.
fn common_folder(files: &[&str]) -> Option<String> {
    let folder = |file: &str| file.rsplit_once('/').map(|(folder, _)| folder.to_owned());
    let mut common = folder(files.first()?)?;
    for file in files {
        let own = folder(file)?;
        while own != common && !own.starts_with(&format!("{common}/")) {
            common = folder(&common)?;
        }
    }
    Some(common)
}

/// The URLs that use one file.
struct Uses {
    sure: Vec<Url>,
    unsure: Vec<Url>,
    /// True when routes name the file and no request runs its code.
    lists: bool,
}

impl Uses {
    /// `now` has the routes of now for a removed file: a URL that is gone
    /// too is in another list.
    fn of(reached: Option<&Reached>, routes: &Routes, now: Option<&Routes>) -> Self {
        let Some(reached) = reached else {
            return Uses {
                sure: Vec::new(),
                unsure: Vec::new(),
                lists: false,
            };
        };
        let listed: BTreeSet<&u32> = reached.listed.iter().collect();
        let urls = |numbers: &[u32]| -> Vec<Url> {
            let numbers = numbers.iter().filter(|number| !listed.contains(number));
            let urls = numbers.filter_map(|number| routes.get(*number));
            let urls = urls.filter_map(|(_, url)| match now {
                Some(now) => now.same(url),
                None => Some(url),
            });
            let urls: BTreeSet<&Url> = urls.collect();
            urls.into_iter().cloned().collect()
        };
        let (sure, unsure) = (urls(&reached.sure), urls(&reached.approximate));
        let is_all = reached.sure.iter().all(|number| listed.contains(number));
        Uses {
            lists: !listed.is_empty() && is_all && reached.approximate.is_empty(),
            sure,
            unsure,
        }
    }
}
