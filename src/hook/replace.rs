//! The replacement of a merge commit (`post-merge`) and of one
//! cherry-pick or one revert (`post-commit`), D120 (11a).

use std::fs;

use ikarita_core::{MapFile, map_folder};
use ikarita_git::{ReplaceError, Source};
use ikarita_model::NAME;

use super::agents::repair_blocks;
use super::events::{Failure, State, merge_record, version_rule};
use super::folder::map_into_folder;
use super::job::{adopt_job, raise_in_index, repair_job_index};
use crate::code_tree::CodeTree;
use crate::commands::first_map::raise;
use crate::commands::{Run, add_map};
use crate::description_file::keep_commit;
use crate::errors::ErrorMessage;
use crate::guarded::read_kept;
use crate::messages::{commit_replaced, of_git};
use crate::repository::Repository;
use crate::setup::ci_job::job_paths;

/// The replacement of a merge commit (11a, post-merge; D120).
pub fn post_merge(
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
                let bytes = read_kept(&record).unwrap_or_default();
                String::from_utf8(bytes).unwrap_or_default()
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
        version_rule(root, run)?;
        replace(run, repository, after, state)?;
    }
    Ok(())
}

/// The repair of the index after `git commit <paths>`, then the
/// replacement after one cherry-pick or one revert (11a, post-commit;
/// D120). Never in a rebase or a sequence of commits.
pub fn post_commit(
    run: &mut Run,
    repository: &Repository,
    state: &mut State,
) -> Result<(), Failure> {
    let git = repository.git();
    let root = &repository.root;
    let git_error = |error| Failure::Map(of_git(&error));
    git.repair_index(root, &map_folder(), &crate::description_file::folder())
        .map_err(git_error)?;
    repair_job_index(repository, run.version)?;
    repair_blocks(run, repository);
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
    let stamp = version_rule(root, run)?;
    let raised = stamp.raised.clone();
    let code = CodeTree::export(git, root, Source::Commit("HEAD")).map_err(Failure::Map)?;
    let index = code.index();
    // The older map of an update is the one of the commit before this one.
    let kept = keep_commit(run, repository, &code, &stamp, "HEAD^")?;
    kept.put_in_index(repository, index)?;
    let made = (kept.made.clone(), kept.files.clone());
    let (files, actions, map) = map_into_folder(run, repository, made)?;
    state.files = actions;
    add_map(repository, index, &files)?;
    if let Some(old) = &raised {
        raise(repository, run.version, old, run.output)?;
        raise_in_index(repository, index, run.version)?;
    }
    if stamp.adopted {
        adopt_job(repository, run.version, &map, run.output);
    }
    let tree = git.write_tree(root, index).map_err(git_error)?;
    replace(run, repository, &tree, state)?;
    let after = kept
        .write_index(repository)
        .and_then(|()| after_replace(run, repository, &files, raised.is_some()));
    after.map_err(|error| {
        let mut paths = vec![map_folder()];
        if raised.is_some() {
            let jobs = job_paths().into_iter();
            paths.extend(jobs.filter(|path| repository.root.join(path).is_file()));
        }
        Failure::Index {
            commit: state
                .replaced
                .as_ref()
                .map_or_else(|| "HEAD".to_owned(), |replaced| replaced.new.clone()),
            reason: error.reason,
            paths,
        }
    })
}

/// The real index after the replacement: the paths that the tool adds, and
/// the CI job file of `HEAD` when the hook raised the version.
fn after_replace(
    run: &Run,
    repository: &Repository,
    files: &[MapFile],
    raised: bool,
) -> Result<(), ErrorMessage> {
    add_map(repository, None, files)?;
    if raised {
        repair_job_index(repository, run.version)?;
        repair_blocks(run, repository);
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
