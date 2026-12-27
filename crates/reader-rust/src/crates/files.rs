//! The files that a crate needs, before its walk (04b, "The files of a
//! crate, ahead"; D1100).

use std::collections::BTreeSet;
use std::ops::Bound;

use super::Crate;
use crate::resolve::parent;

/// The folders of cargo for targets that the walk does not enter.
const NOT_WALKED: [&str; 3] = ["benches", "examples", "tests"];

/// The Rust files that the walk of the crate can need: those below the
/// folder of a root file, without the ones of another crate. The walk alone
/// says which of them the crate has.
pub(crate) fn source_files<'s>(
    item: &Crate,
    set: &'s BTreeSet<String>,
    folders: &BTreeSet<&str>,
) -> BTreeSet<&'s str> {
    let mut found = BTreeSet::new();
    let roots: BTreeSet<String> = item
        .targets
        .iter()
        .map(|target| parent(&target.root))
        .collect();
    let mut last: Option<String> = None;
    for root in roots {
        let folder = if root.is_empty() {
            root
        } else {
            format!("{root}/")
        };
        // The folder of an earlier target holds this one.
        if last
            .as_ref()
            .is_some_and(|last| folder.starts_with(last.as_str()))
        {
            continue;
        }
        let below = set.range::<str, _>((Bound::Included(folder.as_str()), Bound::Unbounded));
        found.extend(
            below
                .take_while(|path| path.starts_with(&folder))
                .map(String::as_str)
                .filter(|path| path.ends_with(".rs") && is_own(item, path, folders)),
        );
        last = Some(folder);
    }
    found
}

/// True when no other crate and no folder of cargo is between the folder of
/// the crate and the file. A root file outside of the folder has no check.
fn is_own(item: &Crate, path: &str, folders: &BTreeSet<&str>) -> bool {
    let inside = if item.folder.is_empty() {
        Some(path)
    } else {
        path.strip_prefix(item.folder.as_str())
            .and_then(|rest| rest.strip_prefix('/'))
    };
    let Some(inside) = inside else {
        return true;
    };
    if NOT_WALKED.contains(&inside.split('/').next().unwrap_or_default()) {
        return false;
    }
    let mut folder = parent(path);
    while folder.len() > item.folder.len() {
        if folders.contains(folder.as_str()) {
            return false;
        }
        folder = parent(&folder);
    }
    true
}
