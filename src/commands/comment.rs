//! `<name> comment` (37a): prints the comment of a pull request, in Markdown. It writes no file, and it uses the network only with `--link` (D1048, D1122).

mod link;
mod turn_on;

use std::collections::BTreeSet;

use ikarita_core::{Points, touched};
use ikarita_model::Map;

use super::now::repository_name;
use super::{Run, code_map_of_tree, readme_path};
use crate::code_tree::CodeTree;
use crate::comment::{Facts, Form, comment_json, has_text, markdown};
use crate::description_file::EntryFiles;
use crate::errors::ErrorMessage;
use crate::history::{History, addresses_of_map};
use crate::messages::{manifests_unread, no_comment, nothing_to_compare, of_git};
use crate::output::json_document;
use crate::repository::Repository;
use crate::snapshot::name_root_apps;
pub use turn_on::turn_on;

/// The options of `comment`.
pub struct Options<'a> {
    pub since: Option<&'a str>,
    /// Makes the shared map that the text links to.
    pub link: bool,
    /// The service of the link, as given.
    pub service: Option<&'a str>,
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
    let path = run.search_path();
    let (before, now) = std::thread::scope(|scope| {
        let before = scope.spawn(|| history.map_and_addresses(&base, &paths));
        let now = code_map_of_tree(&code, path);
        (before.join(), now)
    });
    let mut now = now?;
    let (before, ways_before) =
        before.unwrap_or_else(|_| Err(crate::messages::internal("the map of a commit failed")))?;
    let (texts, _) = EntryFiles::load(root, &repository.paths)?;
    texts.put_into(&mut now, &code)?;
    let ways_now = addresses_of_map(&now, (root, &code.replies()), &paths)?;
    let found = touched(&Points {
        now: &now,
        before: &before,
        files: &files,
        ways_now: &ways_now,
        ways_before: &ways_before,
    });

    // The map of the link gives the same warnings.
    let has_link = options.link && has_text(&found);
    if !has_link {
        for warning in manifests_unread(&now.unread) {
            run.output.warning(warning);
        }
        run.warn_from_files(&now.from_files);
    }
    let describes = describes(&repository, &now.map);
    name_root_apps(&mut now.map, &repository_name(history.common()));
    let uncommitted = !history.uncommitted()?.is_empty();
    let link = if has_link {
        link::link(
            run,
            &repository,
            options.service,
            (&base, &commit),
            options.since,
        )
    } else {
        None
    };
    let command = link::command(run.env, options.since, &base);
    let facts = Facts {
        touched: &found,
        map: &now.map,
        commit: &commit,
        uncommitted,
        describes,
        link: link.as_ref(),
        command: &command,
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
