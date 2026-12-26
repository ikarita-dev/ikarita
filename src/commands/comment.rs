//! `<name> comment` (37a): prints the comment of a pull request, in Markdown. It only prints: it uses no network and writes no file, so a CI job can run it with no token (D1048).

use std::collections::BTreeSet;

use ikarita_core::{Points, touched};
use ikarita_model::Map;

use super::now::repository_name;
use super::{Run, code_map_of_tree, readme_path};
use crate::code_tree::CodeTree;
use crate::comment::{Facts, Form, comment_json, markdown};
use crate::description_file::EntryFiles;
use crate::errors::ErrorMessage;
use crate::history::{History, addresses_of_map};
use crate::messages::{
    comment_job_exists, comment_job_not_release, manifests_unread, no_comment, nothing_to_compare,
    of_git, read_from_files, write_failed,
};
use crate::output::json_document;
use crate::repository::Repository;
use crate::setup::ci_job::{JobFile, write_job};
use crate::setup::comment_job::{comment_job_of, comment_job_path};
use crate::snapshot::name_root_apps;

/// The options of `comment`.
pub struct Options<'a> {
    pub since: Option<&'a str>,
    pub short: bool,
    pub json: bool,
}

/// Runs `comment`. Gives the exit code: 0 when the text is printed, also when
/// the change touches no part of the map.
///
/// # Errors
///
/// `since-not-commit`, `nothing-to-compare`, `git-failed`, and the error of a
/// reader.
pub fn comment(run: &mut Run, options: &Options) -> Result<i32, ErrorMessage> {
    let repository = Repository::open(run.folder, run.env)?;
    let history = History::new(&repository, run.env, run.version)?;
    let (base, commit) = points(&repository, &history, options.since)?;
    let git = repository.git();
    let root = &repository.root;
    let files = git.changed_files(root, &base);
    let mut files = files.map_err(|error| of_git(&error))?;
    let known: BTreeSet<&String> = files.iter().map(|(_, path)| path).collect();
    // A new file that git does not track yet is a part of the work too.
    let all = git.changed_paths(root, Some(&base), ikarita_git::Side::Working);
    let all = all.map_err(|error| of_git(&error))?;
    let new: Vec<_> = all
        .into_iter()
        .filter(|path| !known.contains(path))
        .collect();
    files.extend(new.into_iter().map(|path| ('A', path)));
    let paths: BTreeSet<String> = files.iter().map(|(_, path)| path.clone()).collect();

    let code = CodeTree::working(&repository);
    let path = run.var("PATH").cloned();
    let (before, now) = std::thread::scope(|scope| {
        let before = scope.spawn(|| history.map_and_addresses(&base, &paths));
        let now = code_map_of_tree(&code, path);
        (before.join(), now)
    });
    let mut now = now?;
    let (before, ways_before) =
        before.unwrap_or_else(|_| Err(crate::messages::internal("the map of a commit failed")))?;
    for warning in manifests_unread(&now.unread) {
        run.output.warning(warning);
    }
    if let Some(warning) = read_from_files(&now.from_files) {
        run.output.warning(warning);
    }
    let (texts, _) = EntryFiles::load(root, &repository.paths)?;
    texts.put_into(&mut now, &code)?;
    let ways_now = addresses_of_map(&now, root, &paths)?;
    let found = touched(&Points {
        now: &now,
        before: &before,
        files: &files,
        ways_now: &ways_now,
        ways_before: &ways_before,
    });

    let describes = describes(&repository, &now.map);
    name_root_apps(&mut now.map, &repository_name(history.common()));
    let facts = Facts {
        touched: &found,
        map: &now.map,
        commit: &commit,
        uncommitted: !history.uncommitted()?.is_empty(),
        describes,
    };
    let text = markdown(
        &facts,
        Form {
            short: options.short,
        },
    );
    if options.json {
        let value = comment_json(&facts, &base, text.as_deref());
        run.output.result(&json_document("comment", &value));
    } else if let Some(text) = &text {
        run.output.result(text);
    }
    if text.is_none() {
        run.output.note(no_comment());
    }
    Ok(0)
}

/// Runs `comment --on`: writes the CI job file that posts the comment on
/// GitHub (D1047). It never writes over a file.
///
/// # Errors
///
/// `comment-job-not-release`, `comment-job-exists`, `write-failed`, and the
/// error of a reader.
pub fn turn_on(run: &mut Run, json: bool) -> Result<i32, ErrorMessage> {
    let path = comment_job_path();
    if !run.release {
        return Err(comment_job_not_release(&path));
    }
    let repository = Repository::open(run.folder, run.env)?;
    let code = CodeTree::working(&repository);
    let map = code_map_of_tree(&code, run.var("PATH").cloned())?.map;
    let root = &repository.root;
    let text = comment_job_of(root, run.version, &map);
    let done = write_job(root, &path, &text, false);
    let is_new = match done.map_err(|error| write_failed(&path, &error))? {
        JobFile::Written => true,
        JobFile::Same => false,
        JobFile::NotWritten => return Err(comment_job_exists(&path)),
    };
    let what = if is_new {
        format!("Wrote {path}. Commit it to turn the comment on.")
    } else {
        format!("The comment is on already: {path} has this text.")
    };
    run.output.result(&if json {
        let value = serde_json::json!({ "path": path, "written": is_new });
        json_document("commentJob", &value)
    } else {
        format!(
            "{what}
On GitHub, each pull request gets one comment: what changed, and the URLs to check.
The comment is updated at each push. For a fork, the text is in the summary of the job.
The job that can write sees no code; the job that reads the code cannot write.
To turn the comment off, delete the file.
"
        )
    });
    Ok(0)
}

/// The commit to compare with, and the commit whose code a person knows.
///
/// With no `--since`, it is the first parent of `HEAD`: a CI job of a pull
/// request has the merge of the request, whose first parent is the branch that
/// gets it. The merge itself is a commit that no person sees, so the comment
/// names the head of the request.
fn points(
    repository: &Repository,
    history: &History,
    since: Option<&str>,
) -> Result<(String, String), ErrorMessage> {
    let git = repository.git();
    let root = &repository.root;
    let Some(head) = history.head()? else {
        return Err(nothing_to_compare());
    };
    let parents = git.head_parents(root).map_err(|error| of_git(&error))?;
    let base = match since {
        None => parents.first().cloned().ok_or_else(nothing_to_compare)?,
        Some(_) => {
            let point = history.compared_point(since)?;
            let commit = point.commit.ok_or_else(nothing_to_compare)?;
            // The work of others that came later on that branch is no change
            // of this one. A shallow clone can have no common commit.
            let common = git.merge_base(root, &commit, &head);
            common.map_err(|error| of_git(&error))?.unwrap_or(commit)
        }
    };
    let commit = match parents.as_slice() {
        [first, second] if *first == base => second.clone(),
        _ => head,
    };
    Ok((base, commit))
}

/// True for a repository with a committed map and a description in it.
fn describes(repository: &Repository, map: &Map) -> bool {
    let has_text = |part: &ikarita_model::Part| {
        let own = part.description.as_ref();
        own.is_some_and(|own| own.description_file.is_some())
    };
    repository.root.join(readme_path()).is_file() && map.parts.iter().any(has_text)
}
