use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use ikarita_core::{
    CommentReader, CoreMap, DiskFiles, code_hashes, map_folder, page_paths, says_current,
};
use ikarita_git::Source;
use ikarita_model::{Part, Tree};

use super::{EntryFiles, FileEntry, Homes, Moved};
use crate::commands::{Run, code_map_of_tree, readme_path};
use crate::comment_reader::TreeComments;
use crate::folder::is_own;
use crate::repository::Repository;
use crate::version::{Rule, readme_version, rule};

/// One entry with a new hash of the same code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renewed {
    part: String,
    old: String,
    new: String,
}

/// Finds the entries of `all` whose code did not change since the commit
/// `base`, but whose hash did, because this version makes the map with
/// other rules than the older version that wrote the map of `base`:
///
/// 1. `base` has the same entry, and the page of its part says that the
///    text is current: the older version compared the hash by its rules;
/// 2. this version gives the part one hash in `base` and in the tree of
///    `made` (at `root`): the code did not change after `base`.
///
/// Without this proof an entry stays. `moved` has the new names since
/// `base`.
pub fn find(
    run: &Run,
    repository: &Repository,
    (all, made, root): (&EntryFiles, &CoreMap, &Path),
    moved: &[Moved],
    base: &str,
) -> Vec<Renewed> {
    let homes = Homes::of(&made.map);
    let entries: BTreeMap<&str, (&FileEntry, &str)> = all
        .names()
        .into_iter()
        .filter_map(|name| {
            let (_, entry) = all.entry(name, &homes)?;
            Some((name, (entry, entry.entry.code.as_deref()?)))
        })
        .collect();
    let hashes = hashes(made, root, |part| entries.contains_key(part));
    let differ: Vec<(&str, &FileEntry, &str, &String)> = entries
        .into_iter()
        .filter_map(|(name, (entry, old))| Some((name, entry, old, hashes.get(name)?)))
        .filter(|(_, _, old, new)| old != new)
        .collect();
    if differ.is_empty() {
        return Vec::new();
    }
    let Some(before) = Before::read(run, repository, base) else {
        return Vec::new();
    };
    differ
        .into_iter()
        .filter(|(name, entry, _, new)| {
            let from = moved
                .iter()
                .find_map(|item| match item {
                    Moved::To { from, to } if to == name => Some(from.as_str()),
                    _ => None,
                })
                .unwrap_or(name);
            before.proves(from, entry, new)
        })
        .map(|(name, _, old, new)| Renewed {
            part: name.to_owned(),
            old: old.to_owned(),
            new: new.clone(),
        })
        .collect()
}

/// Writes the new hashes into the entries that still have the old one.
pub fn put(all: &mut EntryFiles, renewed: &[Renewed]) {
    for item in renewed {
        for file in all.files.values_mut() {
            if let Some(entry) = file.entries.get_mut(&item.part)
                && entry.entry.code.as_ref() == Some(&item.old)
            {
                entry.entry.code = Some(item.new.clone());
            }
        }
    }
}

/// The hashes of the code of some parts, by stable name; none when a file
/// cannot be read (then `put_into` gives the error).
fn hashes(made: &CoreMap, root: &Path, wanted: impl Fn(&str) -> bool) -> BTreeMap<String, String> {
    let parts: Vec<&Part> = made
        .map
        .parts
        .iter()
        .filter(|part| wanted(part.name.as_str()))
        .collect();
    let comments: &dyn CommentReader = &TreeComments::new(root);
    let files = DiskFiles::new(root.to_path_buf());
    let found = code_hashes(&made.map, &parts, &files, comments).unwrap_or_default();
    parts
        .iter()
        .map(|part| part.name.as_str().to_owned())
        .zip(found)
        .collect()
}

/// The commit before the change: its texts, the pages of its parts as the
/// older version wrote them, and the hashes that this version gives.
struct Before {
    entries: EntryFiles,
    homes: Homes,
    pages: BTreeMap<String, String>,
    hashes: BTreeMap<String, String>,
}

impl Before {
    /// Reads the commit; none when there is no such commit, when it has no
    /// map of an older version, or when its map cannot be made.
    fn read(run: &Run, repository: &Repository, base: &str) -> Option<Before> {
        let (git, top) = (repository.git(), &repository.root);
        let commit = git.commit_of(top, base).ok()??;
        let export = git.export(top, Source::Commit(&commit)).ok()?;
        let page = |path: &str| {
            export
                .files
                .binary_search_by(|at| at.as_str().cmp(path))
                .ok()?;
            let bytes = fs::read(export.tree.join(path)).ok()?;
            let name = path.rsplit('/').next()?;
            is_own(name, &bytes).then(|| String::from_utf8(bytes).ok())?
        };
        let version = readme_version(&page(&readme_path())?);
        if !matches!(rule(version.as_ref(), run.version), Rule::MapOlder { .. }) {
            return None;
        }
        let (entries, _) = EntryFiles::load(&export.tree, &export.files).ok()?;
        let tree = Tree {
            root: export.tree.clone(),
            files: export.files.clone(),
        };
        let made = code_map_of_tree(&tree, run.var("PATH").cloned()).ok()?;
        let named = entries.names();
        let pages = page_paths(&made.map)
            .into_iter()
            .filter(|(part, _)| named.contains(part.as_str()))
            .filter_map(|(part, path)| {
                let text = page(&format!("{}/{path}", map_folder()))?;
                Some((part.as_str().to_owned(), text))
            })
            .collect();
        Some(Before {
            homes: Homes::of(&made.map),
            hashes: hashes(&made, &export.tree, |part| named.contains(part)),
            pages,
            entries,
        })
    }

    /// True when the text of the part was current in the commit, and the
    /// part has the hash `now` there too.
    fn proves(&self, part: &str, entry: &FileEntry, now: &String) -> bool {
        self.entries
            .entry(part, &self.homes)
            .is_some_and(|(_, old)| old == entry)
            && self
                .pages
                .get(part)
                .is_some_and(|page| says_current(page, &entry.entry))
            && self.hashes.get(part) == Some(now)
    }
}
