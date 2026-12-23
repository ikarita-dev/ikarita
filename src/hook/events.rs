//! The four events of the hook (11a): the start of each event and the map
//! of the index (`pre-commit`, `pre-merge-commit`). The replacements of
//! `post-merge` and `post-commit` (D120) are in `replace`.

use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use ikarita_git::{Replaced, Side, Source};
use ikarita_model::{Map, NAME, Tree};

use super::agents::blocks_in_hook;
use super::folder::map_into_folder;
use super::job::{adopt_job, raise_in_index};
use super::replace::{post_commit, post_merge};
use crate::commands::first_map::raise;
use crate::commands::{Run, add_map, readme_path, stopped};
use crate::compare::Action;
use crate::description_file::keep;
use crate::descriptions::note_since_head;
use crate::errors::ErrorMessage;
use crate::messages::{of_git, write_failed};
use crate::repository::Repository;
use crate::settings::Settings;
use crate::setup::safe_write::replace_in;
use crate::setup::uses_tool;
use crate::version::readme_version;
use crate::version::stamp::{Stamp, stamp};

/// Why the hook did not do its work: the error of `map` in that case
/// (`hook-failed`), the replacement of a commit (`commit-not-replaced`),
/// or a step on the real index after the replacement (`index-not-updated`:
/// the commit has the map, and `paths` are the paths to reset).
pub enum Failure {
    Map(ErrorMessage),
    Replace {
        commit: String,
        reason: String,
    },
    Index {
        commit: String,
        reason: String,
        paths: Vec<String>,
    },
}

impl From<ErrorMessage> for Failure {
    fn from(error: ErrorMessage) -> Self {
        Failure::Map(error)
    }
}

/// What the hook did: the action of each file of the map folder, and the
/// commit that it replaced.
#[derive(Default)]
pub struct State {
    pub files: Vec<(String, Action)>,
    pub replaced: Option<Replaced>,
}

/// The environment of git as git gave it, with a relative
/// `GIT_INDEX_FILE` made absolute against the current folder (11a, "The
/// start of each event", step 2).
fn hook_env(run: &Run) -> Vec<(OsString, OsString)> {
    run.env
        .iter()
        .map(|(key, value)| {
            if key == "GIT_INDEX_FILE" && !value.as_bytes().starts_with(b"/") && !value.is_empty() {
                (key.clone(), run.folder.join(value).into_os_string())
            } else {
                (key.clone(), value.clone())
            }
        })
        .collect()
}

/// Runs one event.
///
/// # Errors
///
/// See `Failure`.
pub fn run_event(
    run: &mut Run,
    event: &str,
    args: &[String],
    state: &mut State,
) -> Result<(), Failure> {
    let env = hook_env(run);
    let mut run = Run {
        folder: run.folder,
        env: &env,
        version: run.version,
        release: run.release,
        output: &mut *run.output,
    };
    let repository = Repository::open(run.folder, &env)?;
    let root = repository.root.clone();
    if event != "post-merge" {
        // A record that a merge left when it stopped after
        // pre-merge-commit is stale: no post-merge may use it (D120).
        let _ = fs::remove_file(merge_record(&repository)?);
    }
    if !uses_tool(&root) {
        return Ok(());
    }
    let git = repository.git();
    let git_error = |error| Failure::Map(of_git(&error));
    match event {
        "pre-commit" => {
            let stamp = version_rule(&root, &run)?;
            let settings = Settings::load_noted(&root, run.output).map_err(Failure::Map)?;
            let map = map_index(&mut run, &repository, &stamp, &env, state)?;
            // The block of AGENTS.md (D340, D355), then the parts of the
            // commit with no description (D341, D354).
            let template = settings.template;
            blocks_in_hook(&mut run, &repository, template);
            note_since_head(&repository, &map, (Side::Index, template), run.output);
            Ok(())
        }
        "pre-merge-commit" => {
            let stamp = version_rule(&root, &run)?;
            let before = git.write_tree(&root, None).map_err(git_error)?;
            map_index(&mut run, &repository, &stamp, &env, state)?;
            let after = git.write_tree(&root, None).map_err(git_error)?;
            let head = git.revision(&root, "HEAD").map_err(git_error)?;
            let record = merge_record(&repository)?;
            let line = format!("{} {before} {after}\n", head.unwrap_or_default());
            let folder = record.parent().unwrap_or(&root);
            replace_in(folder, &record, line.as_bytes(), 0o644)
                .map_err(|error| write_failed(&record.display().to_string(), &error))?;
            Ok(())
        }
        "post-merge" => post_merge(&mut run, &repository, args, state),
        _ => post_commit(&mut run, &repository, state),
    }
}

/// The version rule of the README of the working folder (11c): the
/// version that the map gets, and an older map that the hook raises or a
/// map of a build from source that it adopts ("The builds").
///
/// # Errors
///
/// `tool-older` or `version-unreadable`.
pub(super) fn version_rule(root: &Path, run: &Run) -> Result<Stamp, Failure> {
    let readme = String::from_utf8_lossy(&fs::read(root.join(readme_path())).unwrap_or_default())
        .into_owned();
    stamp(readme_version(&readme).as_ref(), run.version, run.release)
        .map_err(|stop| stopped(stop, run.version).into())
}

/// The path of the record of `pre-merge-commit`, in the git folder of
/// the worktree.
pub(super) fn merge_record(repository: &Repository) -> Result<PathBuf, Failure> {
    repository
        .git()
        .git_path(&repository.root, &format!("{NAME}-merge"))
        .map_err(|error| Failure::Map(of_git(&error)))
}

/// The map of the index (11a): the working folder when it is equal to the
/// index, else the export of the index; the map files written; the paths
/// that the tool adds, on the index of the hook. Gives the map.
fn map_index(
    run: &mut Run,
    repository: &Repository,
    stamp: &Stamp,
    env: &[(OsString, OsString)],
    state: &mut State,
) -> Result<Map, Failure> {
    let git = repository.git();
    let root = &repository.root;
    let git_error = |error| Failure::Map(of_git(&error));
    let fast = git.working_equals_index(root).map_err(git_error)?;
    let export;
    let tree = if fast {
        repository.tree()
    } else {
        let index = match env.iter().rev().find(|(key, _)| key == "GIT_INDEX_FILE") {
            Some((_, value)) => PathBuf::from(value),
            None => git.git_path(root, "index").map_err(git_error)?,
        };
        export = git.export(root, Source::Index(&index)).map_err(git_error)?;
        Tree {
            root: export.tree.clone(),
            files: export.files.clone(),
        }
    };
    // The entries of the description files follow their parts (29a).
    let kept = keep(run, repository, (&tree, Side::Index), &stamp.version)?;
    kept.write_index(repository)?;
    let (files, actions, map) = map_into_folder(run, repository, (kept.made, kept.files))?;
    state.files = actions;
    add_map(repository, None, &files)?;
    raise_in_hook(run, repository, stamp)?;
    if stamp.adopted {
        adopt_job(repository, run.version, &map, run.output);
    }
    Ok(map)
}

/// A map of an older tool (11c): the CI job file of the working folder
/// gets the version of the tool, as with `map`, and the hook changes the
/// same line in the file of the index, so that the commit and its CI job
/// agree. An unstaged edit of the file stays unstaged.
fn raise_in_hook(run: &mut Run, repository: &Repository, stamp: &Stamp) -> Result<(), Failure> {
    let Some(old) = &stamp.raised else {
        return Ok(());
    };
    raise(repository, run.version, old, run.output)?;
    raise_in_index(repository, None, run.version)?;
    Ok(())
}
