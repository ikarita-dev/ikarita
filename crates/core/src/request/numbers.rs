//! The numbers on the boxes of a request (33a, "The three sizes of an
//! item"): each one comes from the map data.

use std::collections::BTreeSet;

use ikarita_model::{FactName, Part, StableName, Station};

use super::urls::{first_piece, group, routes};

pub(super) fn count(number: usize, one: &str, many: &str) -> String {
    format!("{number} {}", if number == 1 { one } else { many })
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
        return answer(part, inside).or_else(|| {
            // The components that only a page shows answer no URL.
            let files = inside.iter().filter(|own| own.name.key() == own.code.path);
            let files = files.count();
            (files > 0).then(|| count(files, "file", "files"))
        });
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
