//! The CI job file in an index, when the hook raises the version of the
//! map (11c, "The versions", row `hook`): the hook changes the line of the
//! version in the blob of the index and never runs `git add` on the file,
//! so an unstaged edit of the person stays unstaged.

use std::path::Path;

use crate::errors::ErrorMessage;
use crate::messages::of_git;
use crate::repository::Repository;
use crate::setup::ci_job::{job_path, raised_text};

/// Changes the line of the version of the CI job file in the index (the
/// index of the tool, or the index that git gave the hook) to the version
/// of the tool. True when the index changed.
///
/// # Errors
///
/// `git-failed`.
pub fn raise_in_index(
    repository: &Repository,
    index: Option<&Path>,
    version: &str,
) -> Result<bool, ErrorMessage> {
    let git = repository.git();
    let root = &repository.root;
    let path = job_path();
    let Some(blob) = git
        .index_blob(root, index, &path)
        .map_err(|error| of_git(&error))?
    else {
        return Ok(false);
    };
    let Ok(text) = std::str::from_utf8(&blob.bytes) else {
        return Ok(false);
    };
    let Some(changed) = raised_text(text, version) else {
        return Ok(false);
    };
    git.set_index_blob(root, index, &path, &blob.mode, changed.as_bytes())
        .map_err(|error| of_git(&error))?;
    Ok(true)
}

/// The real index after a commit with a raise (11a, post-commit): when
/// the CI job file of the real index differs from the file of `HEAD` only
/// by the line of the version that the hook raised, the real index gets
/// the file of `HEAD`. Any other staged change keeps the index as it is.
///
/// # Errors
///
/// `git-failed`.
pub fn repair_job_index(repository: &Repository, version: &str) -> Result<(), ErrorMessage> {
    let git = repository.git();
    let root = &repository.root;
    let path = job_path();
    let head = git
        .blob_hash(root, "HEAD", &path)
        .map_err(|error| of_git(&error))?;
    let Some(head) = head else {
        return Ok(());
    };
    let Some(blob) = git
        .index_blob(root, None, &path)
        .map_err(|error| of_git(&error))?
    else {
        return Ok(());
    };
    if blob.hash == head {
        return Ok(());
    }
    let Ok(text) = std::str::from_utf8(&blob.bytes) else {
        return Ok(());
    };
    let Some(changed) = raised_text(text, version) else {
        return Ok(());
    };
    let committed = git.blob(root, &head).map_err(|error| of_git(&error))?;
    if changed.as_bytes() == committed {
        git.set_index_entry(root, None, &path, &blob.mode, &head)
            .map_err(|error| of_git(&error))?;
    }
    Ok(())
}
