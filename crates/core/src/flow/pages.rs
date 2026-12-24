//! The folder of the pages with its rows, and the folder of the files for the
//! browser (33c).

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{FactName, Part};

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
    let mut rows: BTreeMap<(bool, String), usize> = BTreeMap::new();
    for file in files {
        let Some(rest) = file
            .strip_prefix(&path)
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
    Some(Pages {
        name: format!("{top}/"),
        path,
        rows: rows.into_iter().map(row).collect(),
    })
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
