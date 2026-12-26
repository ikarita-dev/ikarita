//! The move of an entry with its part (29a, "Moves and removals"; D522, D549): when git renames the file of a part, or an App gets a new name in its manifest, the entry goes to the new stable name; the entry of a part that the change removes goes. A text of a part that `HEAD` never had stays. While a file that says which parts there are cannot be read, no entry goes (D985).

use std::collections::BTreeSet;

use ikarita_model::{Map, Part, Unread};

use super::{EntryFiles, Homes};

/// The commit before the change: its map, and the renames of git from it,
/// from the old path to the new path.
pub struct Head {
    pub map: Map,
    pub renames: Vec<(String, String)>,
    /// True when a manifest of that commit cannot be read, or a file that
    /// changed since then has conflict marks of git.
    pub unread: bool,
}

/// What `settle` did with one entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Moved {
    /// The entry follows its part to a new stable name.
    To { from: String, to: String },
    /// The part is gone, so its entry is gone.
    Removed { from: String },
}

/// The tree of now: its map, and what the readers could not read of it.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    pub map: &'a Map,
    /// The files that say which parts there are and that cannot be read.
    pub unread: &'a [Unread],
    /// The files of the tree.
    pub files: &'a [String],
}

/// What happens to the entry of a part that is gone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gone {
    Remove,
    Keep,
}

/// The files of the code that the map reads only in part, or not at all
/// (the entries of the readers): each part that only this file shows is
/// missing, for example a service.
#[must_use]
pub fn partly_read(map: &Map) -> BTreeSet<&str> {
    map.not_looked_for
        .iter()
        .filter(|entry| is_partly(&entry.text))
        .filter_map(|entry| Some(entry.place.as_ref()?.path.as_str()))
        .collect()
}

/// True for the text of an entry of a code file that a reader read only in
/// part or not at all.
#[must_use]
pub fn is_partly(text: &str) -> bool {
    text.ends_with(" that the map reads only in part")
        || text == "files with a syntax error"
        || text == "files too large or too deeply nested to read"
}

/// True when a part that is not on the map of now is perhaps not gone
/// (D985): a manifest cannot be read, now or at `HEAD`, or a code file is
/// read only in part and it was not so at `HEAD`.
fn perhaps_there(now: Now, head: &Head) -> bool {
    let before = partly_read(&head.map);
    !now.unread.is_empty()
        || head.unread
        || partly_read(now.map)
            .iter()
            .any(|path| !before.contains(path))
}

/// Gives each entry its place for the map of now: the entry of a renamed
/// part goes to its new name, the entry of a removed part goes, and an
/// entry in the file of another App goes to the file of its App. `head`
/// is asked only when an entry is no part of the map.
pub fn settle<'h>(
    all: &mut EntryFiles,
    now: Now,
    gone: Gone,
    head: impl FnOnce() -> Option<&'h Head>,
) -> Vec<Moved> {
    let homes = Homes::of(now.map);
    let misplaced: Vec<String> = all
        .files
        .iter()
        .flat_map(|(path, file)| file.entries.keys().map(move |name| (path, name)))
        .filter(|(path, name)| homes.file(name).is_some_and(|home| home != path.as_str()))
        .map(|(_, name)| name.clone())
        .collect();
    for name in misplaced {
        if let Some(entry) = all.entry(&name, &homes).map(|(_, entry)| entry.clone()) {
            all.set(&name, entry, &homes);
        }
    }
    let orphans = all.orphans(now.map);
    if orphans.is_empty() {
        return Vec::new();
    }
    let Some(head) = head() else {
        return Vec::new();
    };
    let perhaps = perhaps_there(now, head);
    let mut done = Vec::new();
    for (from, _) in orphans {
        let Some(old) = head
            .map
            .parts
            .iter()
            .find(|part| part.name.as_str() == from)
        else {
            continue;
        };
        // Its code is still there: only the map does not show it.
        if perhaps && is_there(&old.code.path, now.files) {
            continue;
        }
        match new_parts(old, now.map, head, &all.names()).as_slice() {
            [] if perhaps || gone == Gone::Keep => {}
            [] => {
                all.remove(&from);
                done.push(Moved::Removed { from });
            }
            [part] => {
                let to = part.name.as_str().to_owned();
                if let Some(entry) = all.remove(&from) {
                    all.set(&to, entry, &homes);
                    done.push(Moved::To { from, to });
                }
            }
            // Two parts can be the new one: the text stays, as an orphan.
            _ => {}
        }
    }
    done
}

/// True when the path is a file of the tree, or a folder with one.
fn is_there(path: &str, files: &[String]) -> bool {
    let folder = format!("{}/", path.trim_end_matches('/'));
    path == "."
        || files
            .iter()
            .any(|file| file == path || file.starts_with(&folder))
}

/// The parts of now that can be the old part under a new name: new since
/// `HEAD`, with no entry, of the same kind, at the new path of its code. A
/// part that is not code (a data store) follows only a rename of its file.
fn new_parts<'m>(
    old: &Part,
    now: &'m Map,
    head: &Head,
    described: &BTreeSet<&str>,
) -> Vec<&'m Part> {
    let path = new_path(&old.code.path, now, head);
    if !old.role.is_code() && path == old.code.path {
        return Vec::new();
    }
    now.parts
        .iter()
        .filter(|part| {
            part.kind == old.kind
                && part.code.path == path
                && part.span.is_some() == old.span.is_some()
                && (part.span.is_none() && part.role.is_code() || part.label == old.label)
                && !described.contains(part.name.as_str())
                && !head.map.parts.iter().any(|known| known.name == part.name)
        })
        .collect()
}

/// The path of now of a path of `HEAD`: the rename of git, or, for a
/// folder, the new folder of the files that git renamed out of it.
fn new_path(path: &str, now: &Map, head: &Head) -> String {
    if let Some((_, new)) = head.renames.iter().find(|(old, _)| old == path) {
        return new.clone();
    }
    let stays = now
        .parts
        .iter()
        .any(|part| part.code.path == path || part.files.iter().any(|file| file == path));
    if stays {
        return path.to_owned();
    }
    let start = format!("{}/", path.trim_end_matches('/'));
    let folders: BTreeSet<&str> = head
        .renames
        .iter()
        .filter_map(|(old, new)| new.strip_suffix(old.strip_prefix(&start)?))
        .map(|folder| folder.trim_end_matches('/'))
        .collect();
    match folders.into_iter().collect::<Vec<_>>().as_slice() {
        [one] => (*one).to_owned(),
        _ => path.to_owned(),
    }
}

#[cfg(test)]
pub(super) mod tests;
