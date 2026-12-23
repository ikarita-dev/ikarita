//! The snapshot of now, made by one code for `open` and `share` (14a,
//! "The snapshot"; D84, D89): the map of now, the compared point and its
//! map, the change, the ages, the check of the position after the map,
//! and the values of the top level. So `share` sends what `open` shows at
//! that moment.

use std::path::Path;

use ikarita_core::CoreMap;
use ikarita_model::Map;

use super::{Run, map_now};
use crate::description_file::EntryFiles;
use crate::errors::ErrorMessage;
use crate::history::{Compared, DescriptionAge};
use crate::history::{ComparedPoint, History};
use crate::messages::Notice;
use crate::messages::compared_map_failed;
use crate::position::Position;
use crate::proposed::proposed;
use crate::repository::Repository;
use crate::settings::Settings;
use crate::snapshot::{
    CodeLinks, Commit, Descriptions, Header, Mode, Views, name_root_apps, snapshot_json,
};

/// The snapshot of now, before its time and its mode are set.
pub struct Now<'a> {
    pub history: History<'a>,
    /// The name of the repository (07a).
    pub repository: String,
    pub commit: Option<Commit>,
    pub uncommitted: bool,
    /// The canonical text of the position.
    pub start: String,
    pub compared: Compared,
    pub ages: Vec<DescriptionAge>,
    pub code_links: CodeLinks,
    /// The words of the compared point: line 3 of `open` (10c).
    pub words: String,
    /// The description template and the proposed part (23a).
    pub descriptions: Descriptions,
    map: CoreMap,
    views: Views,
    /// The map of the compared point, for the page that is made again.
    before: Option<CoreMap>,
}

impl<'a> Now<'a> {
    /// Makes the map of now, the compared point of `since` or of the
    /// default rule, its map, the change and the ages, then checks the
    /// position with step 4 of "The position text" (10a). A failure of the
    /// map of the compared point is a warning (13a).
    ///
    /// # Errors
    ///
    /// The error of a reader, `since-not-commit`, `git-failed` or
    /// `bad-position`.
    pub fn make<'r: 'a>(
        run: &mut Run<'r, '_>,
        repository: &'a Repository,
        position: &Position,
        since: Option<&str>,
    ) -> Result<Now<'a>, ErrorMessage> {
        // The old temporary folders (13a, "The cleanup").
        // A bad settings file does not stop the page: the template view
        // can write it again (23a).
        let settings = Settings::load_noted(&repository.root, run.output).unwrap_or_else(|error| {
            run.output.warning(Notice {
                code: error.code,
                message: error.message,
            });
            Settings::default()
        });
        let history = History::new(repository, run.env, run.version)?;
        history.remove_old_folders();
        // The map of now (the page does not show the version of the map
        // files, so the version of the tool stands for it).
        let (now, _) = map_now(repository, run, run.version)?;
        // The compared point, its map, the change and the ages.
        let point = history.compared_point(since)?;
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
        let history_root = repository.root.clone();
        let repository = repository_name(history.common());
        // The page shows the name of the repository for an App in the root
        // folder, whose label in the map data is `.` (D427).
        let mut now = now;
        name_root_apps(&mut now.map, &repository);
        let before = before.map(|mut before| {
            name_root_apps(&mut before.map, &repository);
            before
        });
        let views = Views::of(&now, before.as_ref(), &repository);
        // The position, step 4: before the page and before any request.
        position.check(|name| views.knows(&now.map, name))?;
        let uncommitted = !status.is_empty();
        let commit = commit(&history, &point)?;
        let code_links = history.code_links(
            commit.as_ref().map(|commit| commit.id.as_str()),
            point.commit.as_deref(),
            &status,
            &now.map,
        );
        let words = match &failure {
            Some(message) => first_sentence(&point.failed_words(message)),
            None => point.words(uncommitted),
        };
        let descriptions = Descriptions {
            template: settings.template,
            custom: settings.custom,
            proposed: proposed(&now.map, &history_root),
            files: None,
        };
        Ok(Now {
            descriptions,
            repository,
            commit,
            uncommitted,
            start: position.canonical(views.home_open.as_ref().map(|name| name.as_str())),
            compared: point.compared(failure.as_deref()),
            ages,
            code_links,
            words,
            history,
            map: now,
            views,
            before,
        })
    }

    /// The values of the top level, with the time and the mode; `served`
    /// is true for the page of the local server (23b).
    #[must_use]
    pub fn header(&self, made: i64, mode: Mode, served: bool) -> Header<'_> {
        Header {
            made,
            mode,
            repository: &self.repository,
            commit: self.commit.clone(),
            uncommitted: self.uncommitted,
            start: self.start.clone(),
            compared: self.compared.clone(),
            ages: &self.ages,
            code_links: self.code_links.clone(),
            descriptions: self.descriptions.clone(),
            served,
        }
    }

    /// The file of each part that has one, by stable name: the only files
    /// that the local server reads (23b, "Safety", rule 5).
    #[must_use]
    pub fn part_files(&self) -> std::collections::HashMap<String, String> {
        self.map
            .map
            .parts
            .iter()
            .filter(|part| !part.code.path.is_empty() && !part.code.path.ends_with('/'))
            .map(|part| (part.name.as_str().to_owned(), part.code.path.clone()))
            .collect()
    }

    /// The map of now.
    #[must_use]
    pub fn map(&self) -> &Map {
        &self.map.map
    }

    /// The bytes of the snapshot after the description files changed
    /// (29c, "Save"): the same map of the code with the entries of now, so
    /// a reload keeps the compared point. `None` when a file is bad.
    #[must_use]
    pub fn json_again(&self, header: &Header, root: &Path, paths: &[String]) -> Option<String> {
        let (all, _) = EntryFiles::load(root, paths).ok()?;
        let mut now = self.map.clone();
        all.put_into(&mut now, root).ok()?;
        let views = Views::of(&now, self.before.as_ref(), &self.repository);
        Some(snapshot_json(header, &now.map, &views))
    }

    /// The bytes of the snapshot with this header (14a, "The encoding").
    #[must_use]
    pub fn json(&self, header: &Header) -> String {
        snapshot_json(header, &self.map.map, &self.views)
    }
}

/// The name of the repository (07a): the last name of the folder of the
/// main worktree, with a `.git` at its end removed. The main worktree of
/// a clone is the folder of its common git folder `.git`; a bare clone
/// has no such folder, and its own name names it.
fn repository_name(common: &std::path::Path) -> String {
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

/// The commit of `HEAD` (14a); none with no commit.
fn commit(history: &History, point: &ComparedPoint) -> Result<Option<Commit>, ErrorMessage> {
    let head = point
        .head
        .clone()
        .map_or_else(|| history.head(), |head| Ok(Some(head)))?;
    Ok(head.map(|id| Commit { id }))
}

/// The text up to the end of its first sentence: the line of the case
/// "the map of the compared point failed" (10c, "The text output").
fn first_sentence(text: &str) -> String {
    match text.find(". ") {
        Some(at) => text[..=at].to_owned(),
        None => text.to_owned(),
    }
}
