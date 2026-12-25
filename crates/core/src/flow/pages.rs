//! The folder of the pages with its rows (33c).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::Pages;
use super::texts::count;
use crate::request::Row;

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
        .max_by_key(|(top, count)| (*count, Reverse(*top)))?;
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
