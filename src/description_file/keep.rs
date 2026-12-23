//! The entries at `map` and at the hook (29a, "Moves and removals"): the map of a tree with each entry at its part, the notes of what moved, and the description files written into the working folder and the index of the commit.

use std::cell::OnceCell;

use ikarita_core::{CoreMap, MapFile, map_files};
use ikarita_git::Side;
use ikarita_model::Tree;

use super::{EntryFiles, Gone, Head, Homes, Moved, settle, write_changes};
use crate::commands::{Run, code_map_of_tree};
use crate::errors::ErrorMessage;
use crate::history::History;
use crate::messages::{description_moved, description_orphan, description_removed, of_git};
use crate::output::Output;
use crate::repository::Repository;

/// The map of a tree with each entry at its part, and what changes in the
/// description files for it.
pub struct Kept {
    pub made: CoreMap,
    pub files: Vec<MapFile>,
    moved: Vec<Moved>,
    changes: Changes,
    /// The changes of the files that git ignores.
    local: Changes,
}

/// The new text of each file that changes; none for a file that goes.
type Changes = Vec<(String, Option<String>)>;

/// The map of a tree (the working folder, or the export of the index),
/// after the entries followed their parts from `HEAD` to the `side`, with
/// one note for each entry that moved or went and one warning for each
/// entry of no part.
///
/// # Errors
///
/// `descriptions-bad`, and the error of a reader or of the core.
pub fn keep(
    run: &mut Run,
    repository: &Repository,
    (tree, side): (&Tree, Side),
    stamp: &str,
) -> Result<Kept, ErrorMessage> {
    let (old, notes) = EntryFiles::load(&tree.root, &tree.files)?;
    for note in notes {
        run.output.note(note);
    }
    let mut made = code_map_of_tree(tree, run.var("PATH").cloned())?;
    let mut all = old.clone();
    let before = OnceCell::new();
    let head = || {
        before
            .get_or_init(|| head(run, repository, &made, side))
            .as_ref()
    };
    let mut moved = settle(&mut all, &made.map, Gone::Remove, head);
    let (local, more) = keep_ignored(repository, &made, head)?;
    moved.extend(more);
    for item in &moved {
        run.output.note(match item {
            Moved::To { from, to } => description_moved(from, to),
            Moved::Removed { from } => description_removed(from),
        });
    }
    warn_orphans(&all, &made, run.output);
    all.put_into(&mut made, &tree.root)?;
    Ok(Kept {
        files: map_files(&made.map, stamp),
        changes: all.changes(&old),
        made,
        moved,
        local,
    })
}

/// The moves in the files that git ignores (29a, D593): an entry follows
/// its part, but the entry of a part that is gone stays. These texts are
/// in no commit, so nobody could get one back, and a part that is gone on
/// this branch can be on another one.
fn keep_ignored<'h>(
    repository: &Repository,
    made: &CoreMap,
    head: impl FnOnce() -> Option<&'h Head>,
) -> Result<(Changes, Vec<Moved>), ErrorMessage> {
    let (old, _) = EntryFiles::load_ignored(&repository.root, &repository.paths)?;
    let mut all = old.clone();
    let moved = settle(&mut all, &made.map, Gone::Keep, head);
    let changes = all.changes(&old);
    // The home of an entry can be a file that git tracks, when git ignores
    // only some files: then nothing moves, so no text is written over.
    let tracked = |path: &String| repository.paths.binary_search(path).is_ok();
    if changes.iter().any(|(path, _)| tracked(path)) {
        return Ok((Vec::new(), Vec::new()));
    }
    Ok((changes, moved))
}

/// One warning for each entry of no part of the map.
pub fn warn_orphans(all: &EntryFiles, made: &CoreMap, output: &mut Output) {
    for (name, file) in all.orphans(&made.map) {
        output.warning(description_orphan(&name, &file));
    }
}

/// The map of `HEAD` and the renames of git from it; none in a repository
/// with no commit, or when the map of `HEAD` cannot be made: then each
/// entry stays.
fn head(run: &Run, repository: &Repository, now: &CoreMap, side: Side) -> Option<Head> {
    let git = repository.git();
    let root = &repository.root;
    let commit = git.commit_of(root, "HEAD").ok()??;
    let map = History::new(repository, run.env, run.version)
        .ok()?
        .old_map(&commit)
        .ok()?
        .map;
    let mut paths: Vec<String> = now
        .map
        .parts
        .iter()
        .flat_map(|part| part.files.iter().chain([&part.code.path]))
        .cloned()
        .collect();
    paths.sort();
    paths.dedup();
    let renames = git.renames(root, side, &paths).ok()?;
    Some(Head { map, renames })
}

impl Kept {
    /// Writes the description files that changed into the working folder,
    /// when the map is the map of the working folder.
    ///
    /// # Errors
    ///
    /// `write-failed`.
    pub fn write(&self, repository: &Repository) -> Result<(), ErrorMessage> {
        write_changes(&repository.root, &self.changes)?;
        write_changes(&repository.root, &self.local)
    }

    /// Puts the description files that changed into the index of the
    /// commit, and makes the same moves in the working folder, where an
    /// edit that is not staged stays and stays unstaged.
    ///
    /// # Errors
    ///
    /// `git-failed` or `write-failed`.
    pub fn write_index(&self, repository: &Repository) -> Result<(), ErrorMessage> {
        write_changes(&repository.root, &self.local)?;
        if self.changes.is_empty() {
            return Ok(());
        }
        let (git, root) = (repository.git(), &repository.root);
        let paths = repository.tree().files;
        // A file of the working folder that is bad now stays as it is.
        if let Ok((old, _)) = EntryFiles::load(root, &paths) {
            let homes = Homes::of(&self.made.map);
            let mut all = old.clone();
            settle(&mut all, &self.made.map, Gone::Remove, || None);
            for item in &self.moved {
                match item {
                    Moved::Removed { from } => {
                        all.remove(from);
                    }
                    Moved::To { from, to } => {
                        if let Some(entry) = all.remove(from) {
                            all.set(to, entry, &homes);
                        }
                    }
                }
            }
            write_changes(root, &all.changes(&old))?;
        }
        for (path, text) in &self.changes {
            match text {
                Some(text) => git.set_index_blob(root, None, path, "100644", text.as_bytes()),
                None => git.add_paths(root, None, &[], std::slice::from_ref(path)),
            }
            .map_err(|error| of_git(&error))?;
        }
        Ok(())
    }
}
