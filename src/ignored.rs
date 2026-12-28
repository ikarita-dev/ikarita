//! Map files that git ignores: the `.gitignore` of the map folder lets git take each page (09a), except when a person ignores the whole folder or has a file of their own there; then a message names the rule.

use ikarita_core::MapFile;

use crate::errors::ErrorMessage;
use crate::folder::{Kind, answerable_by_git, kind, prefix};
use crate::messages::{add_ignored, map_folder_ignored};
use crate::output::Output;
use crate::repository::Repository;

/// Takes the `.gitignore` of the map folder out of the map files when the
/// tool must not write it (09a, "The file .gitignore"): a person wrote a
/// file there, or git ignores the file before the tool writes it. No rule
/// for a folder of the code has its name, so such a rule ignores the whole
/// map folder, and the tool does not work against it. git runs only when the
/// file is not in the list of the working folder.
pub fn leave_out_ignore_file(repository: &Repository, files: &mut Vec<MapFile>) {
    let name = ".gitignore";
    let path = format!("{}{name}", prefix());
    let root = &repository.root;
    let of_person = kind(root, &path).is_some_and(|kind| kind == Kind::Foreign)
        && root.join(&path).is_file()
        && answerable_by_git(root, &path);
    let ignored = || repository.paths.binary_search(&path).is_err() && is_whole(repository, &path);
    if of_person || ignored() {
        files.retain(|file| file.path != name);
    }
}

/// True when a rule ignores the `.gitignore` of the map folder at the path:
/// then git ignores the whole folder, and does not read that file.
fn is_whole(repository: &Repository, path: &str) -> bool {
    answerable_by_git(&repository.root, path)
        && repository
            .git()
            .ignore_rule(&repository.root, path)
            .is_ok_and(|rule| rule.is_some())
}

/// The warning `map-folder-ignored` (10d) when git ignores a map file:
/// then the map cannot be committed, and `check` does not see it. It
/// names the first such path and its rule. A path in the list of the working
/// folder is not ignored, so git runs only for the map files that are not in
/// the list, and only for those that git can answer for: with no symbolic
/// link and no other git repository on the way. A page that the `.gitignore`
/// of this run will let git take has no warning. The warning is only a
/// help: when git still refuses, there is no warning, and the result of
/// the command does not change.
pub fn warn_when_ignored(repository: &Repository, files: &[MapFile], output: &mut Output) {
    let root = &repository.root;
    let absent: Vec<String> = files
        .iter()
        .map(|file| format!("{}{}", prefix(), file.path))
        .filter(|path| repository.paths.binary_search(path).is_err())
        .filter(|path| answerable_by_git(root, path))
        .collect();
    let ours = files.iter().find(|file| file.path == ".gitignore");
    let is_taken = |file: &MapFile| !is_whole(repository, &format!("{}{}", prefix(), file.path));
    if absent.is_empty() || ours.is_some_and(is_taken) {
        return;
    }
    if let Some((path, rule)) = first(repository, absent) {
        output.warning(map_folder_ignored(&path, &rule));
    }
}

/// The error of a `git add` of the paths that failed because git ignores
/// one of them, with the first such path and its rule.
#[must_use]
pub fn first_ignored(repository: &Repository, paths: &[String]) -> Option<ErrorMessage> {
    first(repository, paths.to_vec()).map(|(path, rule)| add_ignored(&path, &rule))
}

/// The first of the paths in byte order that git ignores, and its rule.
fn first(
    repository: &Repository,
    mut paths: Vec<String>,
) -> Option<(String, ikarita_git::IgnoreRule)> {
    if paths.is_empty() {
        return None;
    }
    paths.sort();
    let path = repository.ignored(&paths).ok()?.into_iter().min()?;
    let rule = repository
        .git()
        .ignore_rule(&repository.root, &path)
        .ok()??;
    Some((path, rule))
}
