//! "Addresses to check" of a page (09c, D791): the routes that use a file, so that an agent reads what to check before it changes the code.

use std::collections::{BTreeSet, HashMap, HashSet};

use ikarita_model::repo_path::folder_of;
use ikarita_model::{Map, Part, Role, STATIC_FOLDER, StableName, TEMPLATE_FOLDER};

use super::text::code_span;
use super::{Blocks, Pages};
use crate::reach::{Reach, Reached, routes};
use crate::request::app_of;

/// The most addresses of one file: a longer list helps no agent, and it
/// changes with each new route.
const MOST: usize = 16;

/// The section: for a file of code, for each file of a folder of templates
/// or of files for the browser, for each file of a package (33e), and on the page of an App for each file that is in no part (the templates of
/// a Rust app). A file whose only routes are its own entry points and pages
/// has none: they are above.
pub(super) fn to_check(pages: &Pages, part: &Part, blocks: &mut Blocks) {
    let mut lines: Vec<String> = Vec::new();
    if is_shown(part) {
        let folder = format!("{}/", part.name.key());
        let files = pages.reach.files.range(folder.clone()..);
        let files = files
            .take_while(|(path, _)| path.starts_with(&folder))
            .filter(|(path, _)| !in_a_part_inside(pages, part, path));
        lines.extend(files.map(|(path, reached)| line(pages, &path[folder.len()..], reached)));
    } else if let Some(folder) = package(part) {
        let files = pages.reach.files.iter();
        let files = files.filter(|(path, _)| folder_of(path) == folder);
        let files = files.filter(|(path, own)| !is_only_own(pages, part, path, own));
        lines.extend(
            files.map(|(path, own)| line(pages, path.rsplit('/').next().unwrap_or(path), own)),
        );
    } else if is_file(part) {
        // The file that starts an app has each of its routes.
        let is_start = part.role == Role::App && pages.has_items(&part.name);
        let reached = pages.reach.files.get(&part.code.path);
        let path = &part.code.path;
        let reached = reached
            .filter(|_| !is_start)
            .filter(|reached| !is_only_own(pages, part, path, reached));
        lines.extend(reached.map(|reached| format!("- {}", addresses(pages, reached))));
        for path in pages.loose.get(&part.name).into_iter().flatten() {
            if let Some(reached) = pages.reach.files.get(*path) {
                lines.push(line(pages, path, reached));
            }
        }
    }
    if !lines.is_empty() {
        blocks.push("## Addresses to check");
        blocks.lines(&lines);
    }
}

/// The folder of a part whose code is each file directly in it: a package
/// of Go. The files of a folder of PHP are parts of their own.
fn package(part: &Part) -> Option<&str> {
    let folder = folder_of(&part.code.path);
    let is_package = part.role.is_code()
        && part.role != Role::App
        && !part.is_route_part()
        && !part.is_folder_part()
        && part.name.key() == folder
        && part.files.contains(&part.code.path);
    is_package.then_some(folder)
}

/// True for a file whose only routes are its own entry points and pages.
fn is_only_own(pages: &Pages, part: &Part, path: &str, reached: &Reached) -> bool {
    let entries = part.entry_points.iter();
    let entries = entries.filter(|entry| package(part).is_none() || entry.place.path == path);
    // The page of another framework is the name of a template.
    let addresses_of_pages = part.pages.iter().map(|page| page.label.as_str());
    let own: BTreeSet<&str> = entries
        .map(|entry| entry.label.as_str())
        .chain(addresses_of_pages.filter(|label| label.starts_with('/')))
        .collect();
    let labels = reached.sure.iter().filter_map(|at| pages.route(*at));
    reached.approximate.is_empty() && labels.collect::<BTreeSet<&str>>() == own
}

fn line(pages: &Pages, name: &str, reached: &Reached) -> String {
    format!("- {}: {}", code_span(name), addresses(pages, reached))
}

/// The files that a route reaches and that are in no part, for each App
/// whose routes reach them.
pub(super) fn loose<'a>(map: &'a Map, reach: &'a Reach) -> HashMap<&'a StableName, Vec<&'a str>> {
    let codes: HashSet<&str> = map.parts.iter().map(|p| p.code.path.as_str()).collect();
    let folders: HashSet<&str> = map
        .parts
        .iter()
        .filter(|part| part.is_folder_part())
        .map(|part| part.name.key())
        .collect();
    let packages: HashSet<&str> = map.parts.iter().filter_map(package).collect();
    let in_part = |path: &str| {
        packages.contains(folder_of(path))
            || codes.contains(path)
            || path
                .match_indices('/')
                .any(|(at, _)| folders.contains(&path[..at]))
    };
    let apps: Vec<Option<&StableName>> = routes(map)
        .map(|(owner, _)| app_of(map, owner).map(|app| &app.name))
        .collect();
    let mut found: HashMap<&StableName, Vec<&str>> = HashMap::new();
    for (path, reached) in reach.files.iter().filter(|(path, _)| !in_part(path)) {
        let numbers = reached.sure.iter().chain(&reached.approximate);
        let own = numbers.filter_map(|at| *apps.get(usize::try_from(*at).ok()?)?);
        // A framework with fixed folders gives them their parts.
        let own = own.filter(|app| reach.can.contains(*app));
        for app in own.collect::<BTreeSet<_>>() {
            found.entry(app).or_default().push(path);
        }
    }
    found
}

/// The same words in the README: what the section says, and one time what it
/// leaves out, so that no page changes with it.
pub(super) fn about(pages: &Pages, blocks: &mut Blocks) {
    if pages.reach.files.is_empty() {
        return;
    }
    let limits = pages.reach.not_followed.iter();
    let apps = limits.clone().map(|limit| &limit.app);
    let is_one = apps.collect::<BTreeSet<_>>().len() == 1;
    let texts: BTreeSet<&str> = limits.clone().map(|own| own.text.as_str()).collect();
    let mut unread: Vec<String> = Vec::new();
    for limit in limits {
        // With two Apps, a person must see which one it is.
        let label = pages.parts.get(&limit.app).map(|app| code_span(&app.label));
        let place = label.filter(|_| !is_one);
        unread.extend(limit.unread_in(place.as_deref().unwrap_or("this app")));
    }
    let word = if pages.reach.can.is_empty() {
        "use"
    } else {
        "can use"
    };
    let first = format!(
        "A page with the section \"Addresses to check\" names the addresses that {word} its file: check them after a change of it."
    );
    let mut words = vec![first.as_str()];
    words.extend(texts);
    words.extend(unread.iter().map(String::as_str));
    blocks.push("## Addresses to check");
    blocks.push(words.join(" "));
}

/// A folder of files that a page shows or loads.
fn is_shown(part: &Part) -> bool {
    [TEMPLATE_FOLDER.value, STATIC_FOLDER.value].contains(&part.kind.as_str())
}

/// A part that is one file. The code of a folder is only its first file, and
/// a file of routes has them all.
fn is_file(part: &Part) -> bool {
    let inside = part.code.path.strip_prefix(part.name.key());
    let is_folder = inside.is_some_and(|rest| rest.starts_with('/'));
    part.role.is_code()
        && part.span.is_none()
        && !is_folder
        && !part.is_folder_part()
        && !part.is_route_part()
}

fn in_a_part_inside(pages: &Pages, part: &Part, path: &str) -> bool {
    let inside = pages.children.get(&part.name).into_iter().flatten();
    inside.filter(|child| is_shown(child)).any(|child| {
        let rest = path.strip_prefix(child.name.key());
        rest.is_some_and(|rest| rest.starts_with('/'))
    })
}

fn addresses(pages: &Pages, reached: &Reached) -> String {
    let of = |numbers: &[u32]| -> BTreeSet<&str> {
        let labels = numbers.iter().filter_map(|at| pages.route(*at));
        // The label of a page is only its address.
        labels
            .map(|label| label.split_once(' ').map_or(label, |own| own.1))
            .collect()
    };
    let sure = of(&reached.sure);
    let other: BTreeSet<&str> = of(&reached.approximate)
        .difference(&sure)
        .copied()
        .collect();
    listed(&sure, &other)
}

fn listed(sure: &BTreeSet<&str>, other: &BTreeSet<&str>) -> String {
    // Each list has its own limit: many approximate addresses never hide the
    // exact ones (D956).
    let list = |all: &BTreeSet<&str>, more: &str| {
        if all.len() > MOST {
            return format!("{more} than {MOST} routes");
        }
        let all: Vec<String> = all.iter().map(|address| code_span(address)).collect();
        all.join(", ")
    };
    match (sure.is_empty(), other.is_empty()) {
        (_, true) => list(sure, "More"),
        (true, false) => format!("approximate: {}", list(other, "more")),
        (false, false) => format!(
            "{}, approximate: {}",
            list(sure, "More"),
            list(other, "more")
        ),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::listed;

    /// Many approximate addresses do not hide the exact ones (D956).
    #[test]
    fn each_of_the_two_lists_has_its_own_limit() {
        let many: Vec<String> = (0..17).map(|at| format!("/{at}")).collect();
        let many: BTreeSet<&str> = many.iter().map(String::as_str).collect();
        let (one, none) = (BTreeSet::from(["/bikes"]), BTreeSet::new());
        for (sure, other, words) in [
            (&one, &none, "`/bikes`"),
            (&none, &one, "approximate: `/bikes`"),
            (&one, &many, "`/bikes`, approximate: more than 16 routes"),
            (&many, &one, "More than 16 routes, approximate: `/bikes`"),
            (&none, &many, "approximate: more than 16 routes"),
        ] {
            assert_eq!(listed(sure, other), words);
        }
    }
}
