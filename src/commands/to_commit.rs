//! The last lines of `map` (10b, line 4; D970): how to commit the files of
//! the tool that wait for a commit. It is a suggestion to copy, and it
//! never takes a file of the person. The map shows the working folder, so
//! a commit of only the map is right only when the other changes are not
//! in it (or when the hook makes the map of that commit); if not, the
//! lines say to commit the map with the code.

use std::fs;
use std::path::Path;

use ikarita_core::{MapFile, map_folder};
use ikarita_git::Source;
use ikarita_model::{Map, NAME};

use super::{Run, map_of_tree, prefix, readme_path};
use crate::agents::{AGENTS, CLAUDE, Merged, merged};
use crate::code_tree::CodeTree;
use crate::guarded::{has_bytes, read_inside};
use crate::ignored::leave_out_ignore_file;
use crate::repository::Repository;
use crate::setup::ci_job::{go_mod_of, job_paths, job_text, raised_text};
use crate::setup::comment_job::{comment_job_path, links_of};

/// What this run of `map` made.
pub(super) struct Made<'a> {
    pub map: &'a Map,
    pub files: &'a [MapFile],
    /// The version in the map files.
    pub stamp: &'a str,
    pub foreign: &'a [String],
    /// The hooks are installed: they write the map in each commit.
    pub hook: bool,
}

/// What waits for a commit. Each path is from the root.
#[derive(Debug, Default)]
struct Waiting {
    /// The files of the tool that wait, as the paths of a command: the
    /// folder of the map (or of the descriptions) by its name.
    files: Vec<String>,
    /// Those that git must still add.
    add: Vec<String>,
    /// Those that the hook does not add.
    not_by_hook: Vec<String>,
    /// Each waiting file of the tool, not the pages.
    beside: Vec<String>,
    map: bool,
    /// The changed files of the person.
    others: Vec<String>,
    /// A file in the folder that the tool did not make waits too.
    foreign: bool,
}

/// The lines, from the folder of the person; none when each file of the
/// tool is committed, or when git fails (the map is written already).
pub(super) fn lines(run: &Run, repository: &Repository, made: &Made) -> String {
    text(run, repository, made).unwrap_or_default()
}

fn text(run: &Run, repository: &Repository, made: &Made) -> Option<String> {
    let git = repository.git();
    let root = &repository.root;
    let found = waiting(run, repository, made)?;
    if found.files.is_empty() {
        return Some(String::new());
    }
    let folder = map_folder();
    if found.foreign {
        return Some(format!(
            "Before you commit the map, move the files that {NAME} did not make out of {folder}/.\n"
        ));
    }
    // Each name in a command is one of the tool, after `../` for each step
    // to the root: none needs a quote.
    let up = git.up_to_root(run.folder).ok()?;
    let list = |paths: &[String]| {
        let paths: Vec<String> = paths.iter().map(|path| format!("{up}{path}")).collect();
        paths.join(" ")
    };
    let add = |paths: &[String]| {
        if paths.is_empty() {
            String::new()
        } else {
            format!("  git add {}\n", list(paths))
        }
    };
    let first = git
        .revision(root, &format!("HEAD:{}", readme_path()))
        .ok()?
        .is_none();
    let operation = git.waiting(root).ok()?;
    let alone = operation.is_none()
        && (found.others.is_empty()
            || !found.map
            || (made.hook && first && git.revision(root, "HEAD").ok()?.is_some())
            || is_right_alone(run, repository, made, &found));
    if !alone {
        let why = operation.map_or_else(
            || "Your code changed too: commit it with the map.".to_owned(),
            |name| format!("A {name} is not finished: commit the map with it."),
        );
        let (needed, by_hook) = if made.hook {
            (&found.not_by_hook, " The git hook adds the map.")
        } else {
            (&found.add, "")
        };
        return Some(format!("{why}{by_hook}\n{}", add(needed)));
    }
    let (what, message) = match (found.map, first) {
        (true, true) => ("the map".to_owned(), format!("Add the {NAME} map")),
        (true, false) => ("the map".to_owned(), format!("Update the {NAME} map")),
        (false, _) => (
            format!("the files of {NAME}"),
            format!("Update the files of {NAME}"),
        ),
    };
    // With the paths, git leaves each other staged file as it is.
    let (only, paths) = if found.others.is_empty() {
        ("", String::new())
    } else {
        ("only ", format!(" -- {}", list(&found.files)))
    };
    Some(format!(
        "To commit {only}{what}, you can run:\n{}  git commit -m \"{message}\"{paths}\n",
        add(&found.add)
    ))
}

fn waiting(run: &Run, repository: &Repository, made: &Made) -> Option<Waiting> {
    let descriptions = crate::description_file::folder();
    let mut found = Waiting::default();
    // Waits, and must be added: for the pages, then for the descriptions.
    let (mut pages, mut texts) = ((false, false), (false, false));
    let mut unstaged = Vec::new();
    for entry in repository.git().changed_entries(&repository.root).ok()? {
        let path = String::from_utf8_lossy(&entry.path).into_owned();
        let add = entry.worktree != b' ';
        if made.foreign.contains(&path) {
            found.foreign = true;
        } else if path.starts_with(&prefix()) {
            let kind = if path.starts_with(&descriptions) {
                found.beside.push(path);
                &mut texts
            } else {
                &mut pages
            };
            *kind = (true, kind.1 || add);
        } else if is_of_tool(run, repository, made, &path) {
            if add {
                unstaged.push(path.clone());
            }
            found.beside.push(path);
        } else {
            found.others.push(path);
        }
    }
    found.map = pages.0 || texts.0;
    let texts_folder = descriptions.trim_end_matches('/').to_owned();
    let of_map = |pages: bool, texts: bool| match (pages, texts) {
        (true, _) => Some(map_folder()),
        (false, true) => Some(texts_folder.clone()),
        (false, false) => None,
    };
    found.files.extend(of_map(pages.0, texts.0));
    found.add.extend(of_map(pages.1, texts.1));
    found.not_by_hook.extend(of_map(false, texts.1));
    let blocks = [AGENTS.to_owned(), CLAUDE.to_owned()];
    for name in job_paths().into_iter().chain(blocks) {
        if unstaged.contains(&name) {
            found.add.push(name.clone());
            found.not_by_hook.push(name.clone());
        }
        if found.beside.contains(&name) {
            found.files.push(name);
        }
    }
    Some(found)
}

/// True when the only change of the file since `HEAD` is the one that the
/// tool writes. With an edit of the person in it, the file is theirs.
fn is_of_tool(run: &Run, repository: &Repository, made: &Made, path: &str) -> bool {
    let root = &repository.root;
    let is_job = job_paths().iter().any(|job| job == path);
    if !is_job && path != AGENTS && path != CLAUDE {
        return false;
    }
    let git = repository.git();
    let head = git
        .blob_hash(root, "HEAD", path)
        .ok()
        .flatten()
        .and_then(|hash| git.blob(root, &hash).ok())
        .and_then(|bytes| String::from_utf8(bytes).ok());
    // Each form of the comment, with or without the link (D1121).
    let is_own = |text: &String| links_of(text).is_some();
    if path == comment_job_path() && head.as_ref().is_none_or(is_own) {
        let disk = read_inside(root, path).ok();
        let disk = disk.and_then(|bytes| String::from_utf8(bytes).ok());
        return disk.is_some_and(|text| is_own(&text));
    }
    let written = if is_job {
        match &head {
            Some(text) => raised_text(text, run.version),
            None => Some(job_text(run.version, go_mod_of(root, made.map).as_deref())),
        }
    } else {
        match merged(head.as_deref(), run.version) {
            Merged::Changed(text) => Some(text),
            Merged::Same | Merged::Broken => None,
        }
    };
    written.is_some_and(|text| has_bytes(root, path, text.as_bytes()))
}

/// True when the map of `HEAD`, with the waiting files of the tool, is the
/// map on the disk: no other change is in it. A changed file of a part is
/// an answer with no second map.
fn is_right_alone(run: &Run, repository: &Repository, made: &Made, found: &Waiting) -> bool {
    let of_part = |path: &String| made.map.parts.iter().any(|part| part.code.path == *path);
    if found.others.iter().any(of_part) {
        return false;
    }
    let head = Source::Commit("HEAD");
    let Ok(mut code) = CodeTree::export(repository.git(), &repository.root, head) else {
        return false;
    };
    let files = &mut code.tree.files;
    for path in &found.beside {
        files.retain(|file| file != path);
        if put(&repository.root, &code.tree.root, path) {
            files.push(path.clone());
        }
    }
    files.sort();
    map_of_tree(&code, run, made.stamp).is_ok_and(|(_, mut files)| {
        leave_out_ignore_file(repository, &mut files);
        files == made.files
    })
}

/// The file of the working folder in the exported tree; false when it does
/// not exist or cannot be written.
fn put(root: &Path, tree: &Path, path: &str) -> bool {
    let to = tree.join(path);
    to.parent()
        .is_some_and(|folder| fs::create_dir_all(folder).is_ok())
        && read_inside(root, path).is_ok_and(|bytes| fs::write(to, bytes).is_ok())
}
