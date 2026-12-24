use std::collections::BTreeMap;

use ikarita_model::{Place, ReadFact, ReaderError};

use crate::cake::is_cake;
use crate::keep::{Plan, is_view, reason};
use crate::kinds::PHP_FILE;
use crate::parse::{PhpFile, ReadFrom};
use crate::parts::name;
use crate::paths::{folder_of, in_folder, is_skipped, join};
use crate::run::Run;

/// The folders of an app that the framework reads itself (31f).
const OWN: [&str; 3] = ["lang", "translations", "locales"];

/// True when the sorted list has the file, or a file below the folder.
fn holds(repo: &[String], path: &str) -> bool {
    let start = format!("{path}/");
    let at = repo.partition_point(|file| *file < start);
    repo.binary_search_by(|file| file.as_str().cmp(path))
        .is_ok()
        || repo.get(at).is_some_and(|file| file.starts_with(&start))
}

/// The paths that one kept file of the App `at` reads, from the root of the
/// repository, each at its lowest line (28a, D583). A path that leaves the
/// repository, or that is in a folder that the map leaves out, gives
/// nothing.
pub(crate) fn of_file(
    repo: &[String],
    run: &Run,
    at: usize,
    path: &str,
    file: &PhpFile,
) -> Result<Vec<ReadFact>, ReaderError> {
    let app = &run.apps.list[at];
    let mut lowest: BTreeMap<(String, bool), u32> = BTreeMap::new();
    for read in &file.reads {
        let found = match read.from {
            ReadFrom::App => join(&app.folder, &read.path),
            ReadFrom::Cake if is_cake(&run.apps, at) => join(&app.folder, &read.path),
            ReadFrom::Cake => None,
            ReadFrom::File(up) => {
                let mut folder = folder_of(path);
                for _ in 0..up {
                    folder = folder_of(folder);
                }
                join(folder, &read.path)
            }
            ReadFrom::Plain => [Some(folder_of(path)), Some(&app.folder), app.web.as_deref()]
                .into_iter()
                .flatten()
                .filter_map(|folder| join(folder, &read.path))
                .find(|path| holds(repo, path)),
        };
        let Some(found) = found.filter(|path| !is_skipped(path) && *path != app.folder) else {
            continue;
        };
        if is_left_out(run, &found) || is_left_out(run, &in_folder(&found, "x.php")) {
            continue;
        }
        let line = lowest.entry((found, read.open)).or_insert(read.line);
        *line = (*line).min(read.line);
    }
    let from = name(&PHP_FILE, path)?;
    Ok(lowest
        .into_iter()
        .map(|((found, open), line)| ReadFact {
            from: from.clone(),
            path: found,
            open,
            place: Place::line(path, line),
        })
        .collect())
}

/// True for a path that the map leaves out, for a view and for a
/// translation.
fn is_left_out(run: &Run, path: &str) -> bool {
    let Some(at) = run.apps.owner(path) else {
        return false;
    };
    let app = &run.apps.list[at];
    let folders = crate::paths::folders_below(&app.folder, path);
    matches!(reason(&run.apps, at, path), Plan::Left(_))
        || is_view(app, path)
        || folders.iter().take(2).any(|name| OWN.contains(name))
}
