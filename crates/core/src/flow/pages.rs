//! The folder of the pages with its rows, and the folder of the files for the
//! browser (33c).

use std::collections::{BTreeMap, BTreeSet, HashSet};

use ikarita_model::{FactName, Part, Stop};

use super::texts::count;
use super::{Browser, Pages};
use crate::request::{Row, kinds_of_files};

/// The folder at the top with the most pages that a request shows, with the
/// folders and the files directly in it.
pub(super) fn pages(
    shown: &BTreeSet<&str>,
    files: &[&str],
    home: &str,
    source: &str,
) -> Option<Pages> {
    let above = if home == "." {
        String::new()
    } else {
        format!("{home}/")
    };
    let mut tops: BTreeMap<&str, usize> = BTreeMap::new();
    for path in shown {
        if let Some((top, _)) = path
            .strip_prefix(&above)
            .and_then(|own| own.split_once('/'))
        {
            *tops.entry(top).or_default() += 1;
        }
    }
    let (top, _) = tops
        .into_iter()
        .max_by_key(|(top, count)| (*count, std::cmp::Reverse(*top)))?;
    let path = format!("{above}{top}");
    if source == path || source.starts_with(&format!("{path}/")) {
        return None;
    }
    Some(Pages {
        name: format!("{top}/"),
        rows: rows(files, &path),
        path,
    })
}

/// The folders and the files directly in a folder.
pub(super) fn rows(files: &[&str], path: &str) -> Vec<Row> {
    let mut rows: BTreeMap<(bool, String), usize> = BTreeMap::new();
    for file in files {
        let Some(rest) = file
            .strip_prefix(path)
            .and_then(|rest| rest.strip_prefix('/'))
        else {
            continue;
        };
        let row = match rest.split_once('/') {
            Some((folder, _)) => (false, format!("{folder}/")),
            None => (true, rest.to_owned()),
        };
        *rows.entry(row).or_default() += 1;
    }
    let row = |((is_file, name), files): ((bool, String), usize)| Row {
        note: (!is_file).then(|| count(files, "file", "files")),
        name,
    };
    rows.into_iter().map(row).collect()
}

/// The folder of the files for the browser, with the kinds of its files.
pub(super) fn for_browser(part: &Part, loads: Option<&str>) -> Browser {
    Browser {
        part: part.name.clone(),
        name: format!(
            "{}/",
            part.name.key().rsplit('/').next().unwrap_or_default()
        ),
        kind: part.word.clone(),
        lines: part
            .facts
            .iter()
            .filter(|fact| fact.name == FactName::Files)
            .map(|fact| kinds_of_files(&fact.value))
            .collect(),
        loads: loads.map(str::to_owned),
    }
}

/// The word of the line from the pages to the files for the browser.
pub(super) fn loads(
    reached: &HashSet<&Stop>,
    in_browser: impl Fn(&str) -> bool,
) -> Option<&'static str> {
    let paths = reached.iter().map(|stop| stop.path.as_str());
    let mut loaded = paths.filter(|path| in_browser(path)).peekable();
    loaded.peek()?;
    Some(if loaded.any(|path| path.ends_with("js")) {
        "loads scripts"
    } else {
        "loads styles"
    })
}
