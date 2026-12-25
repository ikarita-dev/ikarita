//! The numbers on the boxes of a request (33a, "The three sizes of an
//! item"): each one comes from the map data.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{Fact, FactName, Interface, Map, Part, Role, StableName, Station};

/// The start of the paths that is worth a number: at least this many
/// routes, and at least a fifth of all.
const GROUP: usize = 3;

/// The path of a route: its label with no method.
pub(super) fn path_of(label: &str) -> &str {
    label.split_once(' ').map_or(label, |(_, path)| path)
}

/// The first piece of a path, when it is a fixed text: `/admins`.
fn first_piece(path: &str) -> Option<&str> {
    let rest = path.strip_prefix('/')?;
    let end = rest.find('/').unwrap_or(rest.len());
    let fixed = end > 0 && !rest[..end].contains(['{', ':', '*', '…', '[', '<']);
    fixed.then(|| &path[..=end])
}

/// The paths of the routes of a part.
fn routes(part: &Part) -> impl Iterator<Item = &str> {
    part.entry_points
        .iter()
        .filter(|entry| entry.interface == Interface::Rest)
        .map(|entry| path_of(&entry.label))
}

/// The largest group of paths with the same first piece, when it says
/// something: it is not all of them.
fn group<'a>(paths: &BTreeSet<&'a str>) -> Option<(&'a str, usize)> {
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

pub(super) fn count(number: usize, one: &str, many: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { many })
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

/// Gives each way in its fact `urls`: the paths of its App.
pub(crate) fn add_urls(map: &mut Map) {
    let is_way_in = |part: &Part| part.stations.contains(&Station::WayIn);
    if !map.parts.iter().any(is_way_in) {
        return;
    }
    let facts: Vec<(usize, String)> = {
        let parts: HashMap<&StableName, &Part> =
            map.parts.iter().map(|part| (&part.name, part)).collect();
        let paths = paths_by_app(map);
        map.parts
            .iter()
            .enumerate()
            .filter(|(_, part)| is_way_in(part))
            // The code before the routes knows no URL.
            .filter(|(_, part)| part.stations.len() > 1 || !has_whole(&parts, part))
            .filter_map(|(at, part)| Some((at, urls(paths.get(app_of(&parts, part)?)?))))
            .collect()
    };
    for (at, value) in facts {
        map.parts[at].facts.push(Fact {
            name: FactName::Urls,
            value,
        });
    }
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

/// The line of a station: numbers that help, each one from the map data.
/// `inside` are the parts inside it, at any depth.
pub(super) fn line_of(part: &Part, inside: &[&Part]) -> Option<String> {
    let value = |name: FactName| {
        let fact = part.facts.iter().find(|fact| fact.name == name)?;
        Some(fact.value.as_str())
    };
    if let Some(urls) = value(FactName::Urls) {
        let (all, rest) = urls.split_once(',').unwrap_or((urls, ""));
        let word = if all == "1" { "URL" } else { "URLs" };
        return Some(match rest.rsplit_once(' ') {
            Some((words, piece)) => format!("{all} {word},{words} `{piece}`"),
            None => format!("{all} {word}"),
        });
    }
    if part.stations == [Station::WayIn]
        && !part.is_folder_part()
        && part.name.as_str().starts_with("js-")
    {
        return Some("runs before the routes".to_owned());
    }
    if part.stations.contains(&Station::Answer) {
        return answer(part, inside);
    }
    if part.stations.contains(&Station::Data) {
        return data(part, inside);
    }
    if part.stations.contains(&Station::Page) {
        let files = inside.iter().filter(|own| own.name.key() == own.code.path);
        let (browser, all) = files.fold((0, 0), |(browser, all), own| {
            (browser + usize::from(own.runs_in_browser()), all + 1)
        });
        let all = count(all, "file", "files");
        return Some(match browser {
            0 => all,
            some => format!("{all}, {some} run in the browser"),
        });
    }
    if part.stations.contains(&Station::Browser) {
        // The code of the reader of JavaScript has a box for each file.
        let files_in = || {
            let is_file = |own: &&&Part| own.span.is_none() && own.name.key() == own.code.path;
            let number = inside.iter().filter(is_file).count();
            (number > 0).then(|| count(number, "file", "files"))
        };
        return value(FactName::Files).map(files).or_else(files_in);
    }
    None
}

/// `526 .svg, 79 .css, 102 other`: the two largest kinds of files.
pub(crate) fn files(all: &str) -> String {
    let groups: Vec<&str> = all.split(", ").collect();
    let [one, two, rest @ ..] = groups.as_slice() else {
        return all.to_owned();
    };
    let number = |group: &&str| group.split(' ').next()?.parse::<usize>().ok();
    match rest.iter().filter_map(number).sum::<usize>() {
        0 => all.to_owned(),
        other => format!("{one}, {two}, {other} other"),
    }
}

/// `25 files for /admins, 16 files for /`.
fn answer(part: &Part, inside: &[&Part]) -> Option<String> {
    let files: Vec<BTreeSet<&str>> = inside
        .iter()
        .chain([&part])
        .map(|part| routes(part).collect::<BTreeSet<&str>>())
        .filter(|paths| !paths.is_empty())
        .collect();
    let all: BTreeSet<&str> = files.iter().flatten().copied().collect();
    if files.is_empty() {
        return None;
    }
    let with = |piece: &str| {
        files
            .iter()
            .filter(|paths| {
                let under = paths
                    .iter()
                    .filter(|path| first_piece(path) == Some(piece))
                    .count();
                2 * under > paths.len()
            })
            .count()
    };
    let words = |number: usize| count(number, "file", "files");
    // One file of many says nothing.
    let least = if super::data::says_more(part.kind.as_str()) {
        2
    } else {
        1
    };
    Some(match group(&all).map(|(piece, _)| (piece, with(piece))) {
        Some((piece, some)) if some >= least && some < files.len() => format!(
            "{} for `{piece}`, {} for `/`",
            words(some),
            words(files.len() - some)
        ),
        _ => format!(
            "{} for {}",
            words(files.len()),
            count(all.len(), "URL", "URLs")
        ),
    })
}

/// `27 tables, 26 entities`: the folders directly in the models, the
/// largest first, by the last word of their kind; else the number of files.
fn data(part: &Part, inside: &[&Part]) -> Option<String> {
    let children: Vec<&&Part> = inside
        .iter()
        .filter(|child| child.parent.as_ref() == Some(&part.name))
        .collect();
    let is_parent = |name: &StableName| inside.iter().any(|p| p.parent.as_ref() == Some(name));
    let mut words: Vec<(usize, String)> = children
        .iter()
        .filter(|child| is_parent(&child.name))
        .map(|child| {
            let files = inside
                .iter()
                .filter(|file| file.parent.as_ref() == Some(&child.name) && !is_parent(&file.name))
                .count();
            // The files of a folder with only folders are deeper.
            let files = if files > 0 {
                files
            } else {
                let is_below = |file: &&&Part| {
                    let rest = file.code.path.strip_prefix(child.name.key());
                    !is_parent(&file.name) && rest.is_some_and(|rest| rest.starts_with('/'))
                };
                inside.iter().filter(is_below).count()
            };
            let known = child.word.rsplit_once(' ').map(|(_, last)| last);
            let text = match known {
                Some(word) if files != 1 => format!("{files} {word}"),
                _ => format!("{files} in `{}/`", child.label),
            };
            (files, text)
        })
        .collect();
    let files = children.len() - words.len();
    if files > 0 {
        let word = part
            .word
            .rsplit(' ')
            .next()
            .filter(|_| part.word.contains(' '));
        let text = match word {
            Some(word) if files != 1 => format!("{files} {word}"),
            _ => count(files, "file", "files"),
        };
        words.insert(0, (files, text));
    }
    words.sort_by_key(|(files, _)| std::cmp::Reverse(*files));
    words.truncate(3);
    let texts: Vec<String> = words.into_iter().map(|(_, text)| text).collect();
    (!texts.is_empty()).then(|| texts.join(", "))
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
