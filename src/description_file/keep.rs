//! The entries at `map` and at the hook (29a, "Moves and removals"): the map of a tree with each entry at its part, the notes of what moved, and the description files written into the working folder and the index of the commit.

use std::cell::OnceCell;
use std::path::Path;

use ikarita_core::{CoreMap, MapFile, map_files};
use ikarita_git::Side;
use ikarita_model::Unread;

use super::conflict::conflict;
use super::renew::{self, Renewed};
use super::{EntryFiles, Gone, Head, Homes, Moved, Now, partly_read, settle, write_changes};
use crate::code_tree::CodeTree;
use crate::commands::{Run, code_map_of_tree};
use crate::errors::ErrorMessage;
use crate::history::History;
use crate::ignored::leave_out_ignore_file;
use crate::messages::{
    description_moved, description_orphan, description_removed, descriptions_kept,
    descriptions_kept_partly, descriptions_renewed, manifests_unread, of_git,
};
use crate::output::Output;
use crate::repository::Repository;
use crate::version::stamp::Stamp;

/// The map of a tree with each entry at its part, and what changes in the
/// description files for it.
pub struct Kept {
    pub made: CoreMap,
    pub files: Vec<MapFile>,
    moved: Vec<Moved>,
    renewed: Vec<Renewed>,
    changes: Changes,
    /// The changes of the files that git ignores.
    local: Changes,
}

/// The new text of each file that changes; none for a file that goes.
type Changes = Vec<(String, Option<String>)>;

/// The map of a tree (the working folder, or the export of the index),
/// after the entries followed their parts from `HEAD` to the `side`, with
/// one note for each entry that moved or went, one note for the entries
/// with a new hash of the same code, and one warning for each entry of no
/// part.
///
/// # Errors
///
/// `descriptions-bad`, and the error of a reader or of the core.
pub fn keep(
    run: &mut Run,
    repository: &Repository,
    (code, side): (&CodeTree, Side),
    stamp: &Stamp,
) -> Result<Kept, ErrorMessage> {
    let (old, notes) = EntryFiles::load(&code.tree.root, &code.tree.files)?;
    for note in notes {
        run.output.note(note);
    }
    let mut made = code_map_of_tree(code, run.search_path())?;
    let mut all = old.clone();
    let before = OnceCell::new();
    let head = || {
        before
            .get_or_init(|| head(run, repository, (&made, code), side))
            .as_ref()
    };
    let now = Now {
        map: &made.map,
        unread: &made.unread,
        files: &code.tree.files,
    };
    let mut moved = settle(&mut all, now, Gone::Remove, head);
    let (local, more) = keep_ignored(repository, now, head)?;
    moved.extend(more);
    for item in &moved {
        run.output.note(match item {
            Moved::To { from, to } => description_moved(from, to),
            Moved::Removed { from } => description_removed(from),
        });
    }
    let renewed = renew(
        run,
        repository,
        (&mut all, &made, code),
        &moved,
        stamp,
        "HEAD",
    );
    if !warn_orphans(&all, &made, code, run.output) {
        for warning in manifests_unread(&to_say(repository, side, &made.unread)) {
            run.output.warning(warning);
        }
    }
    all.put_into(&mut made, code)?;
    let mut files = map_files(&made.map, &made.reach, &stamp.version);
    leave_out_ignore_file(repository, &mut files);
    Ok(Kept {
        files,
        changes: all.changes(&old),
        made,
        moved,
        renewed,
        local,
    })
}

/// The map of the tree of a commit that exists already (a cherry-pick or a
/// revert, D120), with the entries of the older map of its parent `base`.
/// No entry moves.
///
/// # Errors
///
/// `descriptions-bad`, and the error of a reader or of the core.
pub fn keep_commit(
    run: &mut Run,
    repository: &Repository,
    code: &CodeTree,
    stamp: &Stamp,
    base: &str,
) -> Result<Kept, ErrorMessage> {
    let (old, _) = EntryFiles::load(&code.tree.root, &code.tree.files)?;
    let mut made = code_map_of_tree(code, run.search_path())?;
    let mut all = old.clone();
    let renewed = renew(run, repository, (&mut all, &made, code), &[], stamp, base);
    all.put_into(&mut made, code)?;
    let mut files = map_files(&made.map, &made.reach, &stamp.version);
    leave_out_ignore_file(repository, &mut files);
    Ok(Kept {
        files,
        changes: all.changes(&old),
        made,
        moved: Vec::new(),
        renewed,
        local: Vec::new(),
    })
}

/// Gives the entries whose code did not change their new hash, only when
/// this run raises an older map (29a, "An update of the tool"), with one
/// note.
fn renew(
    run: &mut Run,
    repository: &Repository,
    (all, made, code): (&mut EntryFiles, &CoreMap, &CodeTree),
    moved: &[Moved],
    stamp: &Stamp,
    base: &str,
) -> Vec<Renewed> {
    if stamp.raised.is_none() {
        return Vec::new();
    }
    let renewed = renew::find(run, repository, (all, made, code), moved, base);
    renew::put(all, &renewed);
    if !renewed.is_empty() {
        run.output.note(descriptions_renewed(renewed.len()));
    }
    renewed
}

/// The files that the person must hear about: with `map`, each one that
/// cannot be read; at a commit, only the ones that this commit changes, so
/// that a broken file of a test does not speak at each commit (D1012).
fn to_say(repository: &Repository, side: Side, unread: &[Unread]) -> Vec<Unread> {
    if side == Side::Working || unread.is_empty() {
        return unread.to_vec();
    }
    let changed = repository.git().renames(&repository.root, side, &[]);
    let changed = changed.map(|found| found.changed).unwrap_or_default();
    let is_changed = |file: &&Unread| changed.contains(&file.path);
    unread.iter().filter(is_changed).cloned().collect()
}

/// The moves in the files that git ignores (29a, D593): an entry follows
/// its part, but the entry of a part that is gone stays. These texts are
/// in no commit, so nobody could get one back, and a part that is gone on
/// this branch can be on another one.
fn keep_ignored<'h>(
    repository: &Repository,
    now: Now,
    head: impl FnOnce() -> Option<&'h Head>,
) -> Result<(Changes, Vec<Moved>), ErrorMessage> {
    let (old, _) = EntryFiles::load_ignored(&repository.root, &repository.paths)?;
    let mut all = old.clone();
    let moved = settle(&mut all, now, Gone::Keep, head);
    let changes = all.changes(&old);
    // The home of an entry can be a file that git tracks, when git ignores
    // only some files: then nothing moves, so no text is written over.
    let tracked = |path: &String| repository.paths.binary_search(path).is_ok();
    if changes.iter().any(|(path, _)| tracked(path)) {
        return Ok((Vec::new(), Vec::new()));
    }
    Ok((changes, moved))
}

/// One warning for each entry of no part of the map; or one for all of
/// them, when a file cannot be read, or only in part: their parts can come
/// back. True when such a line names a file that cannot be read.
pub fn warn_orphans(
    all: &EntryFiles,
    made: &CoreMap,
    code: &CodeTree,
    output: &mut Output,
) -> bool {
    let orphans = all.orphans(&made.map);
    if orphans.is_empty() {
        return false;
    }
    let mut partly = partly_read(&made.map);
    partly.extend(conflict(&code.tree, &code.tree.files));
    if let Some(warning) = descriptions_kept(&made.unread, orphans.len())
        .or_else(|| descriptions_kept_partly(&partly, orphans.len()))
    {
        output.warning(warning);
        return !made.unread.is_empty();
    }
    for (name, file) in orphans {
        output.warning(description_orphan(&name, &file));
    }
    false
}

/// The map of `HEAD` and the renames of git from it; none in a repository
/// with no commit, or when the map of `HEAD` cannot be made: then each
/// entry stays.
fn head(
    run: &Run,
    repository: &Repository,
    (now, code): (&CoreMap, &CodeTree),
    side: Side,
) -> Option<Head> {
    let git = repository.git();
    let root = &repository.root;
    let commit = git.commit_of(root, "HEAD").ok()??;
    let old = History::new(repository, run.env, run.version)
        .ok()?
        .old_map(&commit)
        .ok()?;
    let mut paths: Vec<String> = now
        .map
        .parts
        .iter()
        .flat_map(|part| part.files.iter().chain([&part.code.path]))
        .cloned()
        .collect();
    paths.sort();
    paths.dedup();
    let found = git.renames(root, side, &paths).ok()?;
    Some(Head {
        map: old.map,
        renames: found.renames,
        unread: !old.unread.is_empty() || conflict(&code.tree, &found.changed).is_some(),
    })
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
        let root = &repository.root;
        let paths = repository.tree().files;
        // A file of the working folder that is bad now stays as it is.
        if let Ok((old, _)) = EntryFiles::load(root, &paths) {
            let homes = Homes::of(&self.made.map);
            let mut all = old.clone();
            let now = Now {
                map: &self.made.map,
                unread: &self.made.unread,
                files: &paths,
            };
            settle(&mut all, now, Gone::Remove, || None);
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
            renew::put(&mut all, &self.renewed);
            write_changes(root, &all.changes(&old))?;
        }
        self.put_in_index(repository, None)
    }

    /// Puts the description files that changed into an index: the one of
    /// the environment, or a temporary index of the tool.
    ///
    /// # Errors
    ///
    /// `git-failed`.
    pub fn put_in_index(
        &self,
        repository: &Repository,
        index: Option<&Path>,
    ) -> Result<(), ErrorMessage> {
        let (git, root) = (repository.git(), &repository.root);
        for (path, text) in &self.changes {
            match text {
                Some(text) => git.set_index_blob(root, index, path, "100644", text.as_bytes()),
                None => git.add_paths(root, index, &[], std::slice::from_ref(path)),
            }
            .map_err(|error| of_git(&error))?;
        }
        Ok(())
    }
}
