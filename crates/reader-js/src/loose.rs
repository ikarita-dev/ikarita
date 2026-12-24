//! The loose code files and the files of the Apps that no part owns
//! (19a, 19b).

use std::collections::BTreeMap;

use ikarita_model::{LeftOutReason, NotLookedFor, Place};

use crate::apps::{Owner, Source};
use crate::entries::{LOOSE, entry};
use crate::leave;
use crate::paths::{folder_of, is_source};
use crate::run::Run;
use crate::scan::Repo;

/// One entry for each crate, Go module and folder of the root with a code
/// file that is not left out and in no App: at its first file.
pub(crate) fn loose(repo: &Repo<'_>, run: &Run) -> Vec<NotLookedFor> {
    let mut first: BTreeMap<String, &str> = BTreeMap::new();
    let dropped = |path: &str| {
        run.dropped
            .iter()
            .any(|folder| crate::paths::at_or_below(folder, path))
    };
    for path in repo.files.iter().filter(|path| is_source(path)) {
        let key = match run.apps.owner(repo, path) {
            Owner::App(_) => continue,
            Owner::Crate(_) if dropped(path) => continue,
            Owner::Crate(folder) => {
                let place = leave::Place {
                    base: folder,
                    website: false,
                    configuration: repo.packages.contains_key(folder_of(path)),
                };
                if leave::by_path(path, place).is_some() {
                    continue;
                }
                format!("crate {folder}")
            }
            Owner::Loose => {
                if dropped(path)
                    || run
                        .plan
                        .get(path.as_str())
                        .is_none_or(|code| code.reason.is_some())
                {
                    continue;
                }
                let root = path.split_once('/').map_or(".", |(top, _)| top);
                format!("folder {root}")
            }
        };
        first.entry(key).or_insert(path);
    }
    first
        .into_values()
        .map(|path| entry(LOOSE, Some(Place::file(path))))
        .collect()
}

/// The left-out files of the Apps that no part owns: each left-out code
/// file but a configuration file in the App folder, and each file in a
/// folder that the App leaves out by its name (19b, D126).
pub(crate) fn not_owned(repo: &Repo<'_>, run: &Run) -> Vec<String> {
    let mut list: Vec<String> = run
        .status
        .left
        .iter()
        .filter(|(path, reason)| {
            let own = **reason == LeftOutReason::Configuration
                && matches!(run.apps.owner(repo, path), Owner::App(at) if folder_of(path) == run.apps.list[at].folder);
            !own
        })
        .map(|(path, _)| path.clone())
        .collect();
    list.extend(other_files(repo, run).map(|(path, _)| path));
    list
}

/// Each file that is no code, in a folder that its App leaves out by its
/// name, with the reason.
fn other_files<'a>(
    repo: &'a Repo<'_>,
    run: &'a Run,
) -> impl Iterator<Item = (String, LeftOutReason)> + 'a {
    let files = repo.files.iter().filter(|path| !is_source(path));
    files.filter_map(|path| {
        let Owner::App(at) = run.apps.owner(repo, path) else {
            return None;
        };
        let app = &run.apps.list[at];
        let place = leave::Place {
            base: &app.folder,
            website: app.source == Source::Website,
            configuration: false,
        };
        Some((path.clone(), leave::by_folder(path, place)?))
    })
}

/// Why the map leaves out each file (33a, D750), also a code file of no
/// App.
pub(crate) fn left(repo: &Repo<'_>, run: &Run) -> Vec<(String, LeftOutReason)> {
    let loose = run
        .plan
        .iter()
        .filter(|(_, code)| code.app.is_none())
        .filter_map(|(path, code)| Some((path.clone(), code.reason?)));
    let of_apps = run.status.left.iter();
    of_apps
        .map(|(path, reason)| (path.clone(), *reason))
        .chain(loose)
        .chain(other_files(repo, run))
        .collect()
}
