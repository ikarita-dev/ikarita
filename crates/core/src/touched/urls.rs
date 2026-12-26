//! The URLs of a map by their numbers (33b): one URL is an App and a path, and its methods are together.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Interface, Part, StableName};

use super::WithMethods;
use crate::build::CoreMap;
use crate::differs::plain;
use crate::reach::routes;
use crate::request::app_of;

/// One URL of an App, as the code writes its path.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Url {
    pub app: StableName,
    pub path: String,
}

impl Url {
    /// The method and the URL of a label: `GET /books`, or `/books` for a
    /// page.
    pub(super) fn of(app: &StableName, label: &str) -> (Option<String>, Url) {
        let (method, path) = match label.split_once(' ') {
            Some((method, path)) if !label.starts_with('/') => (Some(method.to_owned()), path),
            _ => (None, label),
        };
        let url = Url {
            app: app.clone(),
            path: path.to_owned(),
        };
        (method, url)
    }
}

/// The routes of a map, in the order of their numbers.
pub(super) struct Routes(Vec<Option<(Option<String>, Url)>>);

impl Routes {
    pub(super) fn of(made: &CoreMap) -> Self {
        let map = &made.map;
        let parts: HashMap<&StableName, &Part> =
            map.parts.iter().map(|part| (&part.name, part)).collect();
        let entries = map.parts.iter().flat_map(|part| &part.entry_points);
        let rest = entries.filter(|entry| entry.interface == Interface::Rest);
        let rest = rest.count();
        // A page that no reader follows has a number and counts nowhere: the
        // numbers must be the ones of the picture.
        let is_followed = |owner: &StableName, at: usize| {
            let path = parts.get(owner).map(|part| &part.code.path);
            let own = path.and_then(|path| made.reach.files.get(path));
            let number = u32::try_from(at);
            own.is_some_and(|own| number.is_ok_and(|at| own.sure.binary_search(&at).is_ok()))
        };
        // One App has many routes, and each part is a search in the map.
        let mut apps: BTreeMap<&StableName, Option<&StableName>> = BTreeMap::new();
        let all = routes(map).enumerate().map(|(at, (owner, label))| {
            if at >= rest && !is_followed(owner, at) {
                return None;
            }
            let app = apps
                .entry(owner)
                .or_insert_with(|| app_of(map, owner).map(|app| &app.name));
            app.map(|app| Url::of(app, label))
        });
        Routes(all.collect())
    }

    pub(super) fn get(&self, number: u32) -> Option<&(Option<String>, Url)> {
        let at = usize::try_from(number).ok()?;
        self.0.get(at)?.as_ref()
    }

    fn all(&self) -> impl Iterator<Item = &(Option<String>, Url)> {
        self.0.iter().flatten()
    }

    /// The URL of this map that is the same as one of the other map: the
    /// names of its parameters can be different.
    pub(super) fn same(&self, other: &Url) -> Option<&Url> {
        let path = plain(&other.path);
        self.all()
            .map(|(_, url)| url)
            .find(|url| url.app == other.app && plain(&url.path) == path)
    }

    pub(super) fn has(&self, app: &StableName) -> bool {
        self.all().any(|(_, url)| url.app == *app)
    }

    /// The number of the URLs of these Apps.
    pub(super) fn urls_of(&self, apps: &BTreeSet<&StableName>) -> usize {
        let all = self.all().map(|(_, url)| url);
        let all: BTreeSet<&Url> = all.filter(|url| apps.contains(&url.app)).collect();
        all.len()
    }

    /// The URLs, each with its methods, that `other` does not have.
    pub(super) fn only(&self, other: &Routes) -> Vec<WithMethods> {
        let key = |(method, url): &(Option<String>, Url)| {
            (url.app.clone(), method.clone(), plain(&url.path))
        };
        let known: BTreeSet<_> = other.all().map(key).collect();
        let mut found: BTreeMap<&Url, BTreeSet<&String>> = BTreeMap::new();
        for own in self.all().filter(|own| !known.contains(&key(own))) {
            found.entry(&own.1).or_default().extend(&own.0);
        }
        let with = |(url, methods): (&Url, BTreeSet<&String>)| {
            (url.clone(), methods.into_iter().cloned().collect())
        };
        found.into_iter().map(with).collect()
    }
}
