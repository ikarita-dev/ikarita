//! The URLs of a map (33a): the number of each way in counts only the ones
//! that its own files declare.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Fact, FactName, Interface, Map, Part, Role, RouteStart, StableName, Station};

use crate::run::ReaderFacts;

/// The start of the paths that is worth a number: at least this many
/// routes, and at least a fifth of all.
const GROUP: usize = 3;

/// The path of a route: its label with no method.
pub(crate) fn path_of(label: &str) -> &str {
    label.split_once(' ').map_or(label, |(_, path)| path)
}

/// The first piece of a path, when it is a fixed text: `/admins`.
pub(super) fn first_piece(path: &str) -> Option<&str> {
    let rest = path.strip_prefix('/')?;
    let end = rest.find('/').unwrap_or(rest.len());
    let fixed = end > 0 && !rest[..end].contains(['{', ':', '*', '…', '[', '<']);
    fixed.then(|| &path[..=end])
}

/// The paths of the routes of a part.
pub(super) fn routes(part: &Part) -> impl Iterator<Item = &str> {
    part.entry_points
        .iter()
        .filter(|entry| entry.interface == Interface::Rest)
        .map(|entry| path_of(&entry.label))
}

/// The largest group of paths with the same first piece, when it says
/// something: it is not all of them.
pub(super) fn group<'a>(paths: &BTreeSet<&'a str>) -> Option<(&'a str, usize)> {
    let mut groups: BTreeMap<&str, usize> = BTreeMap::new();
    for path in paths {
        if let Some(piece) = first_piece(path) {
            *groups.entry(piece).or_default() += 1;
        }
    }
    let (piece, count) = groups
        .into_iter()
        .max_by_key(|(piece, count)| (*count, std::cmp::Reverse(*piece)))?;
    (count >= GROUP && count * 5 >= paths.len() && count < paths.len()).then_some((piece, count))
}

/// The App that holds each part, by the nearest one above it.
pub(super) fn app_of<'a>(
    parts: &HashMap<&'a StableName, &'a Part>,
    part: &'a Part,
) -> Option<&'a StableName> {
    let mut up = part;
    for _ in 0..=parts.len() {
        if up.role == Role::App {
            return Some(&up.name);
        }
        up = parts.get(up.parent.as_ref()?)?;
    }
    None
}

/// The paths of the routes of each App.
pub(crate) fn paths_by_app(map: &Map) -> HashMap<&StableName, BTreeSet<&str>> {
    let parts: HashMap<&StableName, &Part> =
        map.parts.iter().map(|part| (&part.name, part)).collect();
    let mut paths: HashMap<&StableName, BTreeSet<&str>> = HashMap::new();
    for part in &map.parts {
        if let Some(app) = app_of(&parts, part) {
            let own = paths.entry(app).or_default();
            own.extend(routes(part));
            // The page of another framework is the name of a template.
            if part.name.as_str().starts_with("js-") {
                own.extend(part.pages.iter().map(|page| page.label.as_str()));
            }
        }
    }
    paths
}

/// The files that declare each route of a map (33a): by the part that has
/// the route and its label.
pub(crate) struct Declared<'a>(HashMap<(&'a StableName, &'a str), BTreeSet<&'a str>>);

impl<'a> Declared<'a> {
    pub(crate) fn new(starts: impl Iterator<Item = &'a RouteStart>) -> Self {
        let mut all: HashMap<_, BTreeSet<&str>> = HashMap::new();
        for start in starts {
            let own = all.entry((&start.owner, start.label.as_str())).or_default();
            own.insert(&start.way_in);
        }
        Declared(all)
    }

    /// The paths that this way in declares. A route of an App with no known
    /// file belongs to its way in, but a route of the reader of JavaScript is
    /// in the file of its part.
    fn at(
        &self,
        map: &'a Map,
        way_in: &Part,
        app: &StableName,
        apps: &Apps<'a>,
    ) -> BTreeSet<&'a str> {
        let mut paths = BTreeSet::new();
        for part in &map.parts {
            let in_app = || apps.get(&part.name).is_some_and(|own| *own == app);
            let is_js = part.name.as_str().starts_with("js-");
            for entry in part
                .entry_points
                .iter()
                .filter(|own| own.interface == Interface::Rest)
            {
                let is_here = match self.0.get(&(&part.name, entry.label.as_str())) {
                    Some(files) => files.iter().any(|file| holds(way_in, file)),
                    None => in_app() && (!is_js || holds(way_in, &part.code.path)),
                };
                if is_here {
                    paths.insert(path_of(&entry.label));
                }
            }
            if is_js && in_app() && holds(way_in, &part.code.path) {
                paths.extend(part.pages.iter().map(|page| page.label.as_str()));
            }
        }
        paths
    }
}

/// The App of each part that is in one.
type Apps<'a> = HashMap<&'a StableName, &'a StableName>;

/// True for a file of a part: in its folder, or one of its own files.
fn holds(part: &Part, path: &str) -> bool {
    let rest = path.strip_prefix(part.name.key());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        || part.files.iter().any(|own| own == path)
}

/// Gives each way in its fact `urls`: the paths that its own files declare.
/// The ones of a plugin, a package or an engine are not in this number.
pub(crate) fn add_urls(map: &mut Map, declared: &Declared<'_>) {
    let is_way_in = |part: &Part| part.stations.contains(&Station::WayIn);
    if !map.parts.iter().any(is_way_in) {
        return;
    }
    let facts: Vec<(usize, String)> = {
        let parts: HashMap<&StableName, &Part> =
            map.parts.iter().map(|part| (&part.name, part)).collect();
        let apps: Apps = map
            .parts
            .iter()
            .filter_map(|part| Some((&part.name, app_of(&parts, part)?)))
            .collect();
        map.parts
            .iter()
            .enumerate()
            .filter(|(_, part)| is_way_in(part))
            // The code before the routes knows no URL.
            .filter(|(_, part)| part.stations.len() > 1 || !has_whole(&parts, part))
            .filter_map(|(at, part)| {
                let app = apps.get(&part.name)?;
                Some((at, urls(&declared.at(map, part, app, &apps))))
            })
            .collect()
    };
    for (at, value) in facts {
        map.parts[at].facts.push(Fact {
            name: FactName::Urls,
            value,
        });
    }
}

/// The paths that each file declares, for the Apps whose picture shows the
/// folders at the top (33a): the box of `plugins/` has the number of its own.
pub(crate) fn urls_of_files(all: &[ReaderFacts]) -> BTreeMap<String, BTreeSet<String>> {
    let mut files: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    // The picture of 33c says itself what is in these folders.
    let readers = all.iter().filter(|reader| !reader.facts.can_reach);
    let starts = readers.flat_map(|reader| &reader.facts.starts);
    // A file of Next.js is the route itself, and it has its box.
    for start in starts.filter(|start| start.owner.key() != start.way_in) {
        let own = files.entry(start.way_in.clone()).or_default();
        own.insert(path_of(&start.label).to_owned());
    }
    files
}

/// True when the App of a part has a folder that is its own routes.
fn has_whole(parts: &HashMap<&StableName, &Part>, part: &Part) -> bool {
    let app = app_of(parts, part);
    let whole = [Station::WayIn, Station::Answer, Station::Page];
    let mut own = parts.values().filter(|own| own.stations == whole);
    own.any(|own| app_of(parts, own) == app)
}

/// `153, 118 of them under /admins`.
fn urls(paths: &BTreeSet<&str>) -> String {
    let all = paths.len().to_string();
    match group(paths) {
        Some((piece, some)) => format!("{all}, {some} of them under {piece}"),
        None => all,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{first_piece, group, urls};

    #[test]
    fn the_first_piece_of_a_path_is_a_fixed_text() {
        assert_eq!(first_piece("/admins/users/{id}"), Some("/admins"));
        assert_eq!(first_piece("/admins"), Some("/admins"));
        for path in ["/", "/{id}", "/*", "/…/beds", "admins"] {
            assert_eq!(first_piece(path), None, "{path}");
        }
    }

    #[test]
    fn a_group_of_the_paths_must_say_something() {
        let set = |list: &[&'static str]| list.iter().copied().collect::<BTreeSet<&str>>();
        let some = set(&["/", "/a/1", "/a/2", "/a/3", "/b"]);
        assert_eq!(group(&some), Some(("/a", 3)));
        assert_eq!(urls(&some), "5, 3 of them under /a");
        assert_eq!(group(&set(&["/a/1", "/a/2", "/a/3"])), None);
        assert_eq!(group(&set(&["/a/1", "/b/2", "/c/3"])), None);
        assert_eq!(urls(&set(&["/"])), "1");
    }
}
