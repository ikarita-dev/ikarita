use std::collections::BTreeMap;

use ikarita_model::{Place, ReadFact, StableName};

use crate::keep::by_path;
use crate::look::Look;
use crate::parse::{FoundRead, Made, PyFile, ReadFrom};
use crate::paths::{Repo, folder_of, folders_below, in_folder, is_skipped, join};
use crate::resolve::{Module, Spot};

/// The folders that the framework reads itself, and those that hold what
/// the app writes (32g).
const OWN: [&str; 16] = [
    "templates",
    "jinja2",
    "locale",
    "locales",
    "translations",
    "fixtures",
    "media",
    "uploads",
    "logs",
    "log",
    "tmp",
    "temp",
    "cache",
    "checkpoints",
    "output",
    "outputs",
];

/// The folder where the paths of an App start.
fn base(look: &Look<'_>, at: usize) -> String {
    let app = &look.run.apps.list[at];
    let manage = app.manage.first();
    manage.map_or_else(|| app.folder.clone(), |path| folder_of(path).to_owned())
}

/// The path of a read from the root of the repository.
fn place(
    look: &Look<'_>,
    repo: &Repo<'_>,
    (at, kept): (usize, &[&str]),
    path: &str,
    read: &FoundRead,
) -> Option<String> {
    let rest = read.path.trim_start_matches('/');
    match &read.from {
        ReadFrom::File => join(folder_of(path), rest),
        ReadFrom::App => join(&base(look, at), rest),
        ReadFrom::Flask => {
            let makes = |path: &&&str| {
                let file = look.file(path);
                file.is_some_and(|file| file.made.contains(&Made::Flask))
            };
            join(folder_of(kept.iter().find(makes)?), rest)
        }
        ReadFrom::Package(name) => match look.search.modules.absolute(at, path, name)?.0 {
            Module::Folder(folder) => join(&folder, rest),
            Module::File(file) => join(folder_of(&file), rest),
        },
        ReadFrom::Named(name) => {
            let Spot { path, name } = look.find(path, name)?;
            let found = look.file(&path)?.paths.get(&name?)?;
            let folder = if found.from_file {
                join(folder_of(&path), &found.path)?
            } else {
                join(&base(look, at), &found.path)?
            };
            join(&folder, rest)
        }
        // The folder where the program starts: only a path that the
        // repository holds is sure (D659).
        ReadFrom::Plain => [base(look, at).as_str(), folder_of(path), "."]
            .into_iter()
            .filter_map(|folder| join(folder, rest))
            .find(|path| repo.has(path) || repo.has_folder(path)),
    }
}

/// The paths that one kept file of the App `at` reads, each at its lowest
/// line (28a, D637). A path in a folder that the map leaves out, or that the
/// framework reads or the app writes, gives nothing.
pub(crate) fn of_file(
    look: &Look<'_>,
    repo: &Repo<'_>,
    (at, kept): (usize, &[&str]),
    from: &StableName,
    path: &str,
    file: &PyFile,
) -> Vec<ReadFact> {
    let app = &look.run.apps.list[at].folder;
    let mut lowest: BTreeMap<(String, bool), u32> = BTreeMap::new();
    for read in &file.reads {
        let Some(found) = place(look, repo, (at, kept), path, read) else {
            continue;
        };
        // A folder of tests or examples, or one that the app writes.
        let inside = in_folder(&found, "x");
        let own = folders_below(app, &inside)
            .iter()
            .any(|name| OWN.contains(&name.to_ascii_lowercase().as_str()));
        if found == *app || is_skipped(&found) || own || by_path(repo, app, &inside).is_some() {
            continue;
        }
        let line = lowest.entry((found, read.open)).or_insert(read.line);
        *line = (*line).min(read.line);
    }
    lowest
        .into_iter()
        .map(|((found, open), line)| ReadFact {
            from: from.clone(),
            path: found,
            open,
            place: Place::line(path, line),
        })
        .collect()
}
