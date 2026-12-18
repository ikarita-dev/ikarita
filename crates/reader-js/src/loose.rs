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
    for path in repo.files.iter().filter(|path| !is_source(path)) {
        if let Owner::App(at) = run.apps.owner(repo, path) {
            let app = &run.apps.list[at];
            let place = leave::Place {
                base: &app.folder,
                website: app.source == Source::Website,
                configuration: false,
            };
            if leave::by_folder(path, place).is_some() {
                list.push(path.clone());
            }
        }
    }
    list
}
