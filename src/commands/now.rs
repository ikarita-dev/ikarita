//! The snapshot of now, made by one code for `open` and `share` (14a,
//! "The snapshot"; D84, D89): the map of now, the compared point and its
//! map, the change, the ages, the check of the position after the map,
//! and the values of the top level. So `share` sends what `open` shows at
//! that moment.

use ikarita_core::{CoreMap, PartTree, TreeEntry, TreeInput, tree_rows};
use ikarita_git::StatusEntry;
use ikarita_model::Map;

use super::{Run, code_map_with_contents, map_of_tree_with};
use crate::code_tree::CodeTree;
use crate::description_file::EntryFiles;
use crate::errors::ErrorMessage;
use crate::history::{Compared, ComparedPoint, DescriptionAge, History};
use crate::json_edits::edits;
use crate::leaving::{hidden, is_in_no_commit, touches};
use crate::messages::{compared_map_failed, read_from_files};
use crate::position::Position;
use crate::repository::Repository;
use crate::snapshot::{CodeLinks, Commit, Header, Mode, Views, name_root_apps, snapshot_json};
use crate::tree_json::{changed_paths, tree_entries};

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
    pub(super) map: CoreMap,
    views: Views,
    /// For a local page, the map that its button `Share` sends, when a file
    /// is in no commit (D780).
    leaving: Option<Leaving>,
    /// The map of the compared point, for the page that is made again.
    before: Option<CoreMap>,
    /// The paths of the list "Parts" (33a).
    entries: Vec<TreeEntry>,
}

/// The map that leaves the computer: it names no file of `hidden`.
struct Leaving {
    map: CoreMap,
    code_links: CodeLinks,
    ages: Vec<DescriptionAge>,
}

impl<'a> Now<'a> {
    /// Makes the map of now, the compared point of `since` or of the
    /// default rule, its map, the change and the ages, then checks the
    /// position with step 4 of "The position text" (10a). `leaves` is true
    /// for a page or a share that leaves the computer (D780). A failure of the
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
        leaves: bool,
    ) -> Result<Now<'a>, ErrorMessage> {
        // The old temporary folders (13a, "The cleanup").
        let history = History::new(repository, run.env, run.version)?;
        history.remove_old_folders();
        // The map of now (the page does not show the version of the map
        // files, so the version of the tool stands for it).
        let code = CodeTree::working(repository);
        let (mut now, _) = map_of_tree_with(&code, run.var("PATH").cloned(), run.version)?;
        if let Some(warning) = read_from_files(&now.from_files) {
            run.output.warning(warning);
        }
        // The page also shows the texts of a file that git ignores: they
        // are only on this computer (29a, D593).
        let (all, _) = EntryFiles::load_all(&repository.root, &repository.paths)?;
        all.put_into(&mut now, &code)?;
        let status = history.uncommitted()?;
        let start = if leaves {
            position.leaving()
        } else {
            position.clone()
        };
        let mut other = without_hidden(run, repository, &now, &status, &all)?;
        if leaves && let Some(map) = other.take() {
            now = map;
        }
        // The compared point, its map, the change and the ages.
        let point = history.compared_point(since)?;
        let (old, ages) = history.old_map_and_ages(point.commit.as_deref(), &now.map, &status);
        let (before, failure) = match old {
            Some(Ok(old)) => (
                Some(CoreMap {
                    map: old.map,
                    contents: old.contents,
                    tree: old.tree,
                    reach: Default::default(),
                    from_files: Vec::new(),
                    flows: Vec::new(),
                    tables: Default::default(),
                    tables_made: Vec::new(),
                    work: Default::default(),
                }),
                None,
            ),
            Some(Err(error)) => (None, Some(error.message)),
            None => (None, None),
        };
        if let (Some(message), Some(commit)) = (&failure, &point.commit) {
            run.output.warning(compared_map_failed(commit, message));
        }
        // The signs need a compared map, as the marks of the parts.
        let changes = match (&before, &point.commit) {
            (Some(_), Some(commit)) => history.changed_files(commit),
            _ => Vec::new(),
        };
        let entries = tree_entries(&repository.root, &repository.paths, &changes, &status);
        let is_new = status.iter().any(is_in_no_commit);
        let repository = repository_name(history.common());
        // The page shows the name of the repository for an App in the root
        // folder, whose label in the map data is `.` (D427).
        name_root_apps(&mut now.map, &repository);
        let before = before.map(|mut before| {
            name_root_apps(&mut before.map, &repository);
            before
        });
        let views = Views::of(&now, before.as_ref(), &changed_paths(&entries, leaves));
        // The position, step 4: before the page and before any request.
        position.check(
            |name| views.knows(&now.map, name),
            |label| now.reach.follows(&now.map, label),
        )?;
        let uncommitted = !status.is_empty();
        let commit = commit(&history, &point)?;
        let links = |map: &Map| {
            let head = commit.as_ref().map(|commit| commit.id.as_str());
            history.code_links(head, point.commit.as_deref(), &status, map)
        };
        let code_links = links(&now.map);
        let leaving = (is_new && !leaves).then(|| {
            let mut map = other.unwrap_or_else(|| now.clone());
            name_root_apps(&mut map.map, &repository);
            let is_part = |age: &&DescriptionAge| {
                let parts = &map.map.parts;
                parts
                    .binary_search_by(|part| part.name.cmp(&age.part))
                    .is_ok()
            };
            Leaving {
                code_links: links(&map.map),
                ages: ages.iter().filter(is_part).cloned().collect(),
                map,
            }
        });
        let words = match &failure {
            Some(message) => first_sentence(&point.failed_words(message)),
            None => point.words(uncommitted),
        };
        Ok(Now {
            repository,
            commit,
            uncommitted,
            start: start.canonical(views.home_open.as_ref().map(|name| name.as_str())),
            compared: point.compared(failure.as_deref()),
            ages,
            code_links,
            words,
            history,
            map: now,
            views,
            leaving,
            before,
            entries,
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
            description_files: None,
            served,
        }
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
    pub fn json_again(&self, header: &Header, repository: &Repository) -> Option<String> {
        let (all, _) = EntryFiles::load_all(&repository.root, &repository.paths).ok()?;
        let code = CodeTree::working(repository);
        let mut now = self.map.clone();
        all.put_into(&mut now, &code).ok()?;
        let views = Views::of(
            &now,
            self.before.as_ref(),
            &changed_paths(&self.entries, false),
        );
        let leaving = match &self.leaving {
            Some(leaving) => {
                let mut map = leaving.map.clone();
                all.put_into(&mut map, &code).ok()?;
                Some((leaving, map))
            }
            None => None,
        };
        let leaving = leaving.as_ref().map(|(leaving, map)| (*leaving, map));
        Some(self.text(header, (&now, &views), leaving))
    }

    /// The bytes of the snapshot with this header (14a, "The encoding").
    #[must_use]
    pub fn json(&self, header: &Header) -> String {
        let leaving = self.leaving.as_ref().map(|leaving| (leaving, &leaving.map));
        self.text(header, (&self.map, &self.views), leaving)
    }

    /// The bytes of the snapshot; a local page also gets the edits that make
    /// the map that leaves (`leaving`). The page itself sets the mode, the
    /// position and the names of people, also after a Save.
    fn text(
        &self,
        header: &Header,
        (now, views): (&CoreMap, &Views),
        leaving: Option<(&Leaving, &CoreMap)>,
    ) -> String {
        let tree = self.tree(header.mode != Mode::Local, now, views);
        let text = snapshot_json(header, now, views, &tree, &[]);
        let Some((leaving, map)) = leaving.filter(|_| header.mode == Mode::Local) else {
            return text;
        };
        let other = Header {
            ages: &leaving.ages,
            code_links: leaving.code_links.clone(),
            description_files: header.description_files.clone(),
            start: header.start.clone(),
            repository: header.repository,
            commit: header.commit.clone(),
            compared: header.compared.clone(),
            ..*header
        };
        let views_there = Views::of(
            map,
            self.before.as_ref(),
            &changed_paths(&self.entries, true),
        );
        let tree_there = self.tree(true, map, &views_there);
        let sent = snapshot_json(&other, map, &views_there, &tree_there, &[]);
        // The text of a snapshot always parses.
        let value = |text: &str| serde_json::from_str(text).unwrap_or_default();
        let edits = edits(&value(&text), &value(&sent));
        snapshot_json(header, now, views, &tree, &edits)
    }

    /// The rows of the list "Parts" for the mode of the page.
    fn tree(&self, leaves: bool, now: &CoreMap, views: &Views) -> PartTree {
        tree_rows(&TreeInput {
            now,
            before: self.before.as_ref(),
            removed: views
                .change
                .as_ref()
                .map_or(&[], |change| &change.removed_parts),
            entries: &self.entries,
            leaves,
        })
    }
}

/// The map of now from the tree without the files that must not leave the
/// computer (D780), with the texts of the same description files; `None`
/// when nothing in the map comes from such a file.
fn without_hidden(
    run: &Run,
    repository: &Repository,
    now: &CoreMap,
    status: &[StatusEntry],
    texts: &EntryFiles,
) -> Result<Option<CoreMap>, ErrorMessage> {
    let hidden = hidden(now, status);
    if !touches(now, &hidden) {
        return Ok(None);
    }
    let mut code = CodeTree::working(repository);
    code.tree.files.retain(|path| !hidden.contains(path));
    let mut made = code_map_with_contents(&code, run.var("PATH").cloned())?;
    texts.put_into(&mut made, &code)?;
    Ok(Some(made))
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
