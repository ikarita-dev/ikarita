//! The four events of the hook (11a): the start of each event, the map of
//! the index (`pre-commit`, `pre-merge-commit`), the replacement of a
//! merge commit (`post-merge`) and of one cherry-pick or one revert
//! (`post-commit`), D120.

use std::ffi::OsString;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use ikarita_core::map_folder;
use ikarita_git::{ReplaceError, Replaced, Source};
use ikarita_model::{NAME, Tree};

use super::folder::map_into_folder;
use crate::commands::first_map::raise;
use crate::commands::{Run, add_map, readme_path};
use crate::compare::Action;
use crate::errors::ErrorMessage;
use crate::messages::{commit_replaced, of_git, tool_older, version_unreadable, write_failed};
use crate::repository::Repository;
use crate::setup::ci_job::job_path;
use crate::setup::safe_write::replace_in;
use crate::setup::uses_tool;
use crate::version::{Rule, readme_version, rule};

/// Why the hook did not do its work: the error of `map` in that case
/// (`hook-failed`), or the replacement of a commit (`commit-not-replaced`).
pub enum Failure {
    Map(ErrorMessage),
    Replace { commit: String, reason: String },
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
            let raised = version_rule(&root, run.version)?;
            map_index(&mut run, &repository, raised.as_deref(), &env, state)
        }
        "pre-merge-commit" => {
            let raised = version_rule(&root, run.version)?;
            let before = git.write_tree(&root, None).map_err(git_error)?;
            map_index(&mut run, &repository, raised.as_deref(), &env, state)?;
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
/// version of an older map, which the hook raises.
///
/// # Errors
///
/// `tool-older` or `version-unreadable`.
fn version_rule(root: &Path, version: &str) -> Result<Option<String>, Failure> {
    let readme = String::from_utf8_lossy(&fs::read(root.join(readme_path())).unwrap_or_default())
        .into_owned();
    match rule(readme_version(&readme).as_ref(), version) {
        Rule::ToolOlder { map } => Err(tool_older(&map, version).into()),
        Rule::Unreadable { lines } => Err(version_unreadable(&readme_path(), &lines).into()),
        Rule::MapOlder { map } => Ok(Some(map)),
        Rule::Same => Ok(None),
    }
}

/// The path of the record of `pre-merge-commit`, in the git folder of
/// the worktree.
fn merge_record(repository: &Repository) -> Result<PathBuf, Failure> {
    repository
        .git()
        .git_path(&repository.root, &format!("{NAME}-merge"))
        .map_err(|error| Failure::Map(of_git(&error)))
}

/// The map of the index (11a): the working folder when it is equal to the
/// index, else the export of the index; the map files written; the paths
/// that the tool adds, on the index of the hook.
fn map_index(
    run: &mut Run,
    repository: &Repository,
    raised: Option<&str>,
    env: &[(OsString, OsString)],
    state: &mut State,
) -> Result<(), Failure> {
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
    let (files, actions) = map_into_folder(run, repository, &tree)?;
    state.files = actions;
    add_map(repository, None, &files)?;
    raise_in_hook(run, repository, raised)
}

/// A map of an older tool (11c): the CI job file gets the version of the
/// tool, and the hook adds it, so that the commit and its CI job agree.
fn raise_in_hook(
    run: &mut Run,
    repository: &Repository,
    raised: Option<&str>,
) -> Result<(), Failure> {
    let Some(old) = raised else {
        return Ok(());
    };
    if raise(repository, run.version, old, run.output)? {
        repository
            .git()
            .add_one(&repository.root, &job_path())
            .map_err(|error| Failure::Map(of_git(&error)))?;
    }
    Ok(())
}

/// The replacement of a merge commit (11a, post-merge; D120).
fn post_merge(
    run: &mut Run,
    repository: &Repository,
    args: &[String],
    state: &mut State,
) -> Result<(), Failure> {
    let git = repository.git();
    let root = &repository.root;
    let git_error = |error| Failure::Map(of_git(&error));
    let record = merge_record(repository)?;
    let text = match fs::symlink_metadata(&record) {
        Ok(meta) => {
            let text = if meta.is_file() {
                fs::read_to_string(&record).unwrap_or_default()
            } else {
                String::new()
            };
            let _ = fs::remove_file(&record);
            text
        }
        Err(_) => return Ok(()),
    };
    if args.first().is_some_and(|arg| arg == "1") {
        return Ok(());
    }
    let fields: Vec<&str> = text.split_whitespace().collect();
    let [head, before, after] = fields[..] else {
        return Ok(());
    };
    let is_merge = git.revision(root, "HEAD^2").map_err(git_error)?.is_some();
    let parent = git.revision(root, "HEAD^1").map_err(git_error)?;
    let tree = git.revision(root, "HEAD^{tree}").map_err(git_error)?;
    let previous = git.revision(root, "HEAD@{1}").map_err(git_error)?;
    let subject = git.reflog_subject(root).map_err(git_error)?;
    // The merge commit that git made in this run: never a commit that a
    // fast-forward brought (D120).
    if is_merge
        && parent.as_deref() == Some(head)
        && previous.as_deref() == Some(head)
        && tree.as_deref() == Some(before)
        && !subject.contains("Fast-forward")
    {
        version_rule(root, run.version)?;
        replace(run, repository, after, state)?;
    }
    Ok(())
}

/// The repair of the index after `git commit <paths>`, then the
/// replacement after one cherry-pick or one revert (11a, post-commit;
/// D120). Never in a rebase or a sequence of commits.
fn post_commit(run: &mut Run, repository: &Repository, state: &mut State) -> Result<(), Failure> {
    let git = repository.git();
    let root = &repository.root;
    let git_error = |error| Failure::Map(of_git(&error));
    git.repair_index(root, &map_folder()).map_err(git_error)?;
    let subject = git.reflog_subject(root).map_err(git_error)?;
    if !subject.starts_with("cherry-pick: ") && !subject.starts_with("revert: ") {
        return Ok(());
    }
    for name in ["rebase-merge", "rebase-apply", "sequencer"] {
        if fs::symlink_metadata(git.git_path(root, name).map_err(git_error)?).is_ok() {
            return Ok(());
        }
    }
    // The version only when there is a commit to replace: a failure line
    // of pre-commit is not printed a second time.
    let raised = version_rule(root, run.version)?;
    let export = git
        .export(root, Source::Commit("HEAD"))
        .map_err(git_error)?;
    let tree = Tree {
        root: export.tree.clone(),
        files: export.files.clone(),
    };
    let (files, actions) = map_into_folder(run, repository, &tree)?;
    state.files = actions;
    add_map(repository, Some(&export.index), &files)?;
    let job = match &raised {
        Some(old) => raise(repository, run.version, old, run.output)?,
        None => false,
    };
    if job {
        git.add_paths(root, Some(&export.index), &[job_path()], &[])
            .map_err(git_error)?;
    }
    let tree = git
        .write_tree(root, Some(&export.index))
        .map_err(git_error)?;
    replace(run, repository, &tree, state)?;
    add_map(repository, None, &files)?;
    if job {
        git.add_one(root, &job_path()).map_err(git_error)?;
    }
    Ok(())
}

/// Replaces `HEAD` with the tree (11a, "Replacing HEAD with a tree"), and
/// prints the note `commit-replaced`.
fn replace(
    run: &mut Run,
    repository: &Repository,
    tree: &str,
    state: &mut State,
) -> Result<(), Failure> {
    let reflog = format!("{NAME}: add the map to the commit");
    match repository
        .git()
        .replace_head(&repository.root, tree, &reflog)
    {
        Ok(None) => Ok(()),
        Ok(Some(replaced)) => {
            run.output
                .note(commit_replaced(&replaced.old, &replaced.new));
            state.replaced = Some(replaced);
            Ok(())
        }
        Err(error) => {
            let (commit, reason) = match error {
                ReplaceError::Header { old, name } => (old, header_reason(&name)),
                ReplaceError::Refused { old, reason } => (old, reason),
                ReplaceError::Moved { old } => (old, "HEAD changed during the hook".to_owned()),
                ReplaceError::Git { old, error } => (
                    old.unwrap_or_else(|| "HEAD".to_owned()),
                    of_git(&error).reason,
                ),
            };
            Err(Failure::Replace { commit, reason })
        }
    }
}

/// The reason of a commit with a header that the replacement would lose:
/// `it has an encoding header`, `it has a mergetag header` (11a).
fn header_reason(name: &str) -> String {
    let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    };
    format!("it has {article} {name} header")
}
