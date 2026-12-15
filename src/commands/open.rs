//! `<name> open` (10c): writes the interactive page of the working folder,
//! with the changes that are not committed, as one file, and opens it in
//! the browser (D61, D89).

mod browser;
mod page_file;
mod result;

use std::path::{Path, PathBuf};

use ikarita_core::CoreMap;

use super::{Run, map_now};
use crate::errors::ErrorMessage;
use crate::history::{ComparedPoint, History, time};
use crate::messages::{compared_map_failed, look_not_recorded};
use crate::position::Position;
use crate::repository::Repository;
use crate::setup::repair;
use crate::snapshot::{CodeLinks, Commit, Header, Mode, Views, snapshot_json};
use browser::open_browser;
use page_file::{out_file, page_name, pages_folder, write_out, write_page};
use result::{Done, print};

/// The options of `open`.
pub struct Options<'a> {
    pub position: Option<&'a str>,
    pub since: Option<&'a str>,
    pub out: Option<&'a str>,
    pub json: bool,
}

/// Where the page goes: the cache folder of the user, or `--out`.
enum Target<'a> {
    Pages(PathBuf),
    Out { path: PathBuf, given: &'a str },
}

/// Runs `open`. Gives the exit code: 0 when the page is written, also
/// when no browser opens.
///
/// # Errors
///
/// Each error of 10d that stops `open`; then no page is written and no
/// look is recorded.
pub fn open(run: &mut Run, options: &Options) -> Result<i32, ErrorMessage> {
    // 1. The arguments and the position text, steps 1 to 3.
    let position = Position::parse(options.position.unwrap_or(""))?;
    // 2. The repository and git, the repair of the setup and the hooks.
    let repository = Repository::open(run.folder, run.env)?;
    let (setup, _) = repair(&repository, run.env, run.output, true);
    let target = match options.out {
        Some(given) => Target::Out {
            path: out_file(run.folder, given, &repository.root)?,
            given,
        },
        None => Target::Pages(pages_folder(run.env, run.folder)?),
    };
    // 3. The old temporary folders.
    let history = History::new(&repository, run.env, run.version)?;
    history.remove_old_folders();
    // 4. The map of now (the page does not show the version of the map
    // files, so the version of the tool stands for it).
    let (now, _) = map_now(&repository, run, run.version)?;
    // 5. The compared point, its map, the change and the ages.
    let point = history.compared_point(options.since)?;
    let status = history.uncommitted()?;
    let (old, ages) = history.old_map_and_ages(point.commit.as_deref(), &now.map, &status);
    let (before, failure) = match old {
        Some(Ok(old)) => (
            Some(CoreMap {
                map: old.map,
                contents: old.contents,
            }),
            None,
        ),
        Some(Err(error)) => (None, Some(error.message)),
        None => (None, None),
    };
    if let (Some(message), Some(commit)) = (&failure, &point.commit) {
        run.output.warning(compared_map_failed(commit, message));
    }
    let views = Views::of(&now, before.as_ref());
    // 6. The position, step 4.
    position.check(|name| views.knows(&now.map, name))?;
    // 7. The snapshot.
    let uncommitted = !status.is_empty();
    let header = Header {
        tool: run.version,
        made: time::now(),
        mode: match target {
            Target::Pages(_) => Mode::Local,
            Target::Out { .. } => Mode::File,
        },
        repository: &repository_name(history.common()),
        commit: commit(&history, &point)?,
        uncommitted,
        start: position.canonical(views.home_open.as_ref().map(|name| name.as_str())),
        compared: point.compared(failure.as_deref()),
        ages: &ages,
        code_links: code_links(&status),
    };
    let snapshot = snapshot_json(&header, &now.map, &views);
    let page = ikarita_view::local_page(run.version, &snapshot);
    // 8. The page; 9. the look and the browser.
    let (path, browser, look_recorded) = match &target {
        Target::Pages(pages) => {
            let path = write_page(pages, &page_name(&repository.root), page.as_bytes())?;
            let recorded = match history.record_look() {
                Ok(look) => look.is_some(),
                Err(reason) => {
                    run.output.warning(look_not_recorded(&reason));
                    false
                }
            };
            let opened = open_browser(&path, run.env);
            (path, Some(opened), recorded)
        }
        Target::Out { path, given } => {
            write_out(path, given, page.as_bytes())?;
            (path.clone(), None, false)
        }
    };
    // 10. The note of the skill, then the result.
    for notice in crate::skill::outdated(run.env, run.folder, run.version) {
        run.output.note(notice);
    }
    let words = match &failure {
        Some(message) => first_sentence(&point.failed_words(message)),
        None => point.words(uncommitted),
    };
    let done = Done {
        header: &header,
        page: &path,
        given: match &target {
            Target::Out { given, .. } => Some(given),
            Target::Pages(_) => None,
        },
        bytes: page.len(),
        browser,
        words,
        look_recorded,
        setup,
    };
    print(run, &done, options.json);
    Ok(0)
}

/// The name of the repository (07a): the last name of the folder of the
/// main worktree, with a `.git` at its end removed. The main worktree of
/// a clone is the folder of its common git folder `.git`; a bare clone
/// has no such folder, and its own name names it.
fn repository_name(common: &Path) -> String {
    let folder = if common.file_name().is_some_and(|name| name == ".git") {
        common.parent().unwrap_or(common)
    } else {
        common
    };
    let name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    name.strip_suffix(".git").map(str::to_owned).unwrap_or(name)
}

/// The commit of `HEAD` with its date (14a); none with no commit.
///
/// The date is the author date of `HEAD`: the git crate gives no
/// committer date yet. The page of this step does not show it.
fn commit(history: &History, point: &ComparedPoint) -> Result<Option<Commit>, ErrorMessage> {
    let Some(id) = point
        .head
        .clone()
        .map_or_else(|| history.head(), |head| Ok(Some(head)))?
    else {
        return Ok(None);
    };
    let date = history
        .author_time(&id)
        .map(time::utc_time)
        .unwrap_or_default();
    Ok(Some(Commit { id, date }))
}

/// The links to the code (12e): `notCommitted` from the `git status` call
/// of "Now" (13a), both paths of a rename, in byte order. `now` and
/// `before` stay null until the git crate reads the remote `origin`.
fn code_links(status: &[ikarita_git::StatusEntry]) -> CodeLinks {
    let mut paths: Vec<String> = status
        .iter()
        .flat_map(|entry| std::iter::once(&entry.path).chain(entry.old.as_ref()))
        .map(|path| String::from_utf8_lossy(path).into_owned())
        .collect();
    paths.sort();
    paths.dedup();
    CodeLinks {
        now: None,
        before: None,
        not_committed: paths,
    }
}

/// The text up to the end of its first sentence: the line of the case
/// "the map of the compared point failed" (10c, "The text output").
fn first_sentence(text: &str) -> String {
    match text.find(". ") {
        Some(at) => text[..=at].to_owned(),
        None => text.to_owned(),
    }
}
