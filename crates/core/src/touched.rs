//! What a change of files touches, for a person who reads a pull request (37a): the changed parts, the URLs that use each one, and the URLs to check first.
//!
//! It works for each reader that gives the steps of a request: nothing here
//! knows a language or a framework.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{Output, Role, RouteGap, StableName, Unread};

use crate::build::CoreMap;
use crate::differs::{Addresses, Differs, Used, differs};
use crate::request::app_of;

mod files;
mod parts;
mod urls;

#[cfg(test)]
mod tests;

pub use parts::{PartState, TouchedPart};
use urls::Routes;
pub use urls::Url;

/// The two points of the code and what git says between them.
pub struct Points<'a> {
    pub now: &'a CoreMap,
    pub before: &'a CoreMap,
    /// Each changed file, with the letter of git: `D` for a removed one.
    pub files: &'a [(char, String)],
    pub ways_now: &'a Addresses,
    pub ways_before: &'a Addresses,
}

/// A URL with its methods: none for a page, which has no method.
pub type WithMethods = (Url, Vec<String>);

/// The same difference of some URLs, each as the code writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub labels: Vec<String>,
    pub new: Vec<Used>,
    pub no_longer: Vec<Used>,
}

/// What the map knows about the URLs of the changed Apps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known {
    /// The map follows the requests of an App with a changed part.
    Follows,
    /// It does not follow them, or an App has routes that it does not read.
    No(BTreeSet<RouteGap>),
    /// It found no URL in the changed Apps.
    NoUrl,
}

/// What a change touches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touched {
    /// The most used first.
    pub parts: Vec<TouchedPart>,
    /// The URLs that use the change, the ones to check first at the start.
    pub urls: Vec<Url>,
    /// True when each of `urls` runs a changed function; false when the map
    /// knows only that it uses a changed part.
    pub runs: bool,
    /// How many of the first `urls` run a changed function or use another
    /// table, service or page than before.
    pub first: usize,
    /// True when the first of `urls` use more changed files than the last.
    pub ranked: bool,
    /// With `runs`, the URLs that use a changed file and no changed function.
    pub others: Vec<Url>,
    /// The code does not say for sure that these use the change.
    pub perhaps: Vec<Url>,
    /// All URLs of the Apps of `urls`.
    pub total: usize,
    pub new: Vec<WithMethods>,
    /// The map can have lost one that the app still answers.
    pub lost: Vec<WithMethods>,
    /// The most URLs first.
    pub differences: Vec<Difference>,
    pub known: Known,
    /// The router libraries that the map does not read in the changed Apps,
    /// also when it found URLs.
    pub gaps: BTreeSet<RouteGap>,
    /// The files that only the map of before could not read.
    pub unread_before: Vec<Unread>,
    /// The files that only the map of now could not read.
    pub unread_after: Vec<Unread>,
}

/// What the change between the two points touches.
#[must_use]
pub fn touched(points: &Points) -> Touched {
    let routes = Routes::of(points.now);
    let routes_before = Routes::of(points.before);
    let (parts, found) = parts::parts(points, &routes, &routes_before);
    let different = differs(points.ways_before, points.ways_now);
    let compared = |app: &StableName| {
        let limits = points.now.reach.way_limits.get(app);
        limits.is_some_and(|own| own.start.is_none())
    };
    // A person who reads `GET /a` in one list and `/a` in the other one must
    // see one URL.
    let strong: BTreeSet<Url> = different
        .changed
        .iter()
        .chain(&different.same_way)
        .map(|own| Url::of(&own.app, &own.label).1)
        .filter(|url| compared(&url.app))
        .collect();
    let used: BTreeSet<&Url> = found.sure.keys().chain(&strong).collect();
    let runs = !strong.is_empty() && used.iter().all(|url| compared(&url.app));
    let count = |url: &Url| found.sure.get(url).copied().unwrap_or_default();
    let mut urls: Vec<Url> = used
        .iter()
        .filter(|url| !runs || strong.contains(**url))
        .map(|url| (*url).clone())
        .collect();
    urls.sort_by_key(|url| {
        let more = std::cmp::Reverse(count(url));
        (!strong.contains(url), more, url.path.clone())
    });
    let others = used.iter().filter(|url| runs && !strong.contains(**url));
    let others = others.map(|url| (*url).clone()).collect();
    let perhaps = found.unsure.iter().filter(|url| !used.contains(url));
    let perhaps: Vec<Url> = perhaps.cloned().collect();
    let apps: BTreeSet<&StableName> = used
        .iter()
        .map(|url| &url.app)
        .chain(perhaps.iter().map(|url| &url.app))
        .collect();
    let (known, gaps) = known(points.now, &found.apps, &routes);
    let (new, lost) = new_and_lost(&different, &routes, &routes_before);
    let ranked = match (urls.first(), urls.last()) {
        (Some(first), Some(last)) => count(first) > count(last),
        _ => false,
    };
    Touched {
        ranked,
        first: urls.iter().filter(|url| strong.contains(url)).count(),
        total: routes.urls_of(&apps),
        runs,
        others,
        perhaps,
        urls,
        parts,
        new,
        lost,
        differences: differences(&different),
        known,
        gaps,
        unread_before: different.unread_before,
        unread_after: different.unread_after,
    }
}

/// The URLs that only one of the maps has. A map with a file that it could
/// not read proves nothing about them (D1013).
fn new_and_lost(
    different: &Differs,
    now: &Routes,
    before: &Routes,
) -> (Vec<WithMethods>, Vec<WithMethods>) {
    let only = |own: &Routes, other: &Routes, is_known: bool| {
        if is_known {
            own.only(other)
        } else {
            Vec::new()
        }
    };
    (
        only(now, before, different.unread_before.is_empty()),
        only(before, now, different.unread_after.is_empty()),
    )
}

/// The URLs with the same difference are together.
fn differences(different: &Differs) -> Vec<Difference> {
    let mut found: Vec<Difference> = Vec::new();
    for own in &different.changed {
        let is_same = |all: &&mut Difference| all.new == own.new && all.no_longer == own.no_longer;
        match found.iter_mut().find(is_same) {
            Some(all) => all.labels.push(own.label.clone()),
            None => found.push(Difference {
                labels: vec![own.label.clone()],
                new: own.new.clone(),
                no_longer: own.no_longer.clone(),
            }),
        }
    }
    found.sort_by_key(|own| std::cmp::Reverse(own.labels.len()));
    found
}

/// What the map knows about the URLs of these Apps.
fn known(
    now: &CoreMap,
    apps: &BTreeSet<StableName>,
    routes: &Routes,
) -> (Known, BTreeSet<RouteGap>) {
    let reach = &now.reach;
    let gaps: BTreeSet<RouteGap> = apps
        .iter()
        .filter_map(|app| reach.route_gaps.get(app))
        .flatten()
        .cloned()
        .collect();
    let followed: BTreeSet<&StableName> = reach
        .files
        .values()
        .flat_map(|own| own.sure.iter().chain(&own.approximate))
        .filter_map(|number| routes.get(*number))
        .map(|(_, url)| &url.app)
        .collect();
    let language = |name: &StableName| name.as_str().split(':').next().map(str::to_owned);
    let state = |app: &StableName| -> Option<bool> {
        let part = app_of(&now.map, app)?;
        if part.role != Role::App {
            return None;
        }
        if followed.contains(app) {
            return Some(true);
        }
        if routes.has(app) || part.outputs.contains(&Output::Website) {
            return Some(false);
        }
        // The code of a library is followed from the Apps of its language
        // that can reach it (33c).
        let is_library = part.outputs.contains(&Output::Library);
        let mut can = reach.can.iter();
        (is_library && can.any(|own| language(own) == language(app))).then_some(true)
    };
    let states: Vec<bool> = apps.iter().filter_map(state).collect();
    let known = if states.contains(&false) || !gaps.is_empty() {
        Known::No(gaps.clone())
    } else if states.contains(&true) {
        Known::Follows
    } else {
        Known::NoUrl
    };
    (known, gaps)
}

/// The URLs that use the changed files.
#[derive(Default)]
struct Found {
    /// With the number of the changed files that each one uses.
    sure: BTreeMap<Url, usize>,
    unsure: BTreeSet<Url>,
    /// The Apps of the changed parts.
    apps: BTreeSet<StableName>,
}
