//! The CI job file in an index, when the hook raises the version of the
//! map (11c, "The versions", row `hook`): the hook changes the line of the
//! version in the blob of the index and never runs `git add` on the file,
//! so an unstaged edit of the person stays unstaged. And the CI job file
//! that the hook of a release build writes when it adopts a map of a
//! build from source ("The builds").

use std::path::Path;

use ikarita_model::Map;

use crate::errors::ErrorMessage;
use crate::messages::{Notice, ci_job_not_written, ci_job_written_unstaged, of_git, write_failed};
use crate::output::Output;
use crate::repository::Repository;
use crate::setup::ci_job::{
    JobFile, go_mod_of, job_path, job_paths, job_text, raised_text, write_job,
};

/// Changes the line of the version of the CI job files in the index (the
/// index of the tool, or the index that git gave the hook) to the version
/// of the tool.
///
/// # Errors
///
/// `git-failed`.
pub fn raise_in_index(
    repository: &Repository,
    index: Option<&Path>,
    version: &str,
) -> Result<(), ErrorMessage> {
    for path in job_paths() {
        raise_one(repository, index, &path, version)?;
    }
    Ok(())
}

fn raise_one(
    repository: &Repository,
    index: Option<&Path>,
    path: &str,
    version: &str,
) -> Result<(), ErrorMessage> {
    let git = repository.git();
    let root = &repository.root;
    let Some(blob) = git
        .index_blob(root, index, path)
        .map_err(|error| of_git(&error))?
    else {
        return Ok(());
    };
    let Ok(text) = std::str::from_utf8(&blob.bytes) else {
        return Ok(());
    };
    let Some(changed) = raised_text(text, version) else {
        return Ok(());
    };
    git.set_index_blob(root, index, path, &blob.mode, changed.as_bytes())
        .map_err(|error| of_git(&error))?;
    Ok(())
}

/// The real index after a commit with a raise (11a, post-commit): when
/// a CI job file of the real index differs from the file of `HEAD` only
/// by the line of the version that the hook raised, the real index gets
/// the file of `HEAD`. Any other staged change keeps the index as it is.
///
/// # Errors
///
/// `git-failed`.
pub fn repair_job_index(repository: &Repository, version: &str) -> Result<(), ErrorMessage> {
    for path in job_paths() {
        repair_one(repository, &path, version)?;
    }
    Ok(())
}

fn repair_one(repository: &Repository, path: &str, version: &str) -> Result<(), ErrorMessage> {
    let git = repository.git();
    let root = &repository.root;
    let head = git
        .blob_hash(root, "HEAD", path)
        .map_err(|error| of_git(&error))?;
    let Some(head) = head else {
        return Ok(());
    };
    let Some(blob) = git
        .index_blob(root, None, path)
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
        git.set_index_entry(root, None, path, &blob.mode, &head)
            .map_err(|error| of_git(&error))?;
    }
    Ok(())
}

/// The hook of a release build adopts a map of a build from source (11c,
/// "The builds"): it writes the CI job file in the working folder when no
/// file has its path, as the first map does, and never puts it into an
/// index: the person commits it. A failure is a warning.
pub fn adopt_job(repository: &Repository, version: &str, map: &Map, output: &mut Output) {
    let root = &repository.root;
    let path = job_path();
    let text = job_text(version, go_mod_of(root, map).as_deref());
    match write_job(root, &path, &text, false) {
        Ok(JobFile::Written) => output.note(ci_job_written_unstaged(&path)),
        Ok(JobFile::NotWritten) => output.note(ci_job_not_written(&path)),
        Ok(JobFile::Same) => {}
        Err(error) => {
            let failed = write_failed(&path, &error);
            output.warning(Notice {
                code: failed.code,
                message: failed.message,
            });
        }
    }
}
