//! What the Ruby reader did not look for (27a, "The entries of what the
//! map did not look for"; 27c; D46): the texts and their entries.

use std::collections::BTreeMap;

use ikarita_model::{NotLookedFor, Place};

use crate::child::Read;

pub(crate) const LOOSE: &str = "Ruby files outside a Gemfile, a gemspec and a Rack app";
pub(crate) const PARTIAL: &str = "Ruby files that the map reads only in part";
pub(crate) const OVER_REFERENCES: &str = "Ruby files with references over the limit of the map";
pub(crate) const UNREADABLE: &str = "Gemfiles and gemspecs that cannot be read";
pub(crate) const IN_CODE: &str = "gems that the Gemfile declares in code";
pub(crate) const NOT_HELD: &str = "requires of a file that the repository does not hold";
pub(crate) const DYNAMIC: &str = "requires whose path is not a fixed text";
pub(crate) const ANCESTORS: &str =
    "constants that Ruby finds through an ancestor or by a name in a string";
pub(crate) const OVER_FILES: &str = "code files over the limit of the map";
pub(crate) const REFUSED: &str = "files too large or too deeply nested to read";
pub(crate) const NO_ENGINE: &str = "database packages that do not name their engine";
pub(crate) const ENV_DYNAMIC: &str = "environment variables with a name that is not a fixed text";
pub(crate) const INFLECTIONS: &str = "inflection rules that the map cannot read";
pub(crate) const NOT_ON_MAP: &str = "routes whose controller is not on the map";
pub(crate) const GEM_ROUTES: &str = "routes that a gem adds with a method";
pub(crate) const PATH_NOT_FIXED: &str = "routes whose path is not a fixed text";
pub(crate) const UNREADABLE_JOBS: &str = "job files that cannot be read";
pub(crate) const NO_CODE: &str = "jobs whose code is not on the map";
pub(crate) const IN_CODE_JOBS: &str = "job schedules in code";

/// Each fixed text of `notLookedFor` that the reader gives (09c): a test
/// checks that each one is safe as markdown.
#[must_use]
pub fn not_looked_for_texts() -> Vec<String> {
    [
        LOOSE,
        PARTIAL,
        OVER_REFERENCES,
        UNREADABLE,
        IN_CODE,
        NOT_HELD,
        DYNAMIC,
        ANCESTORS,
        OVER_FILES,
        REFUSED,
        ENV_DYNAMIC,
        NO_ENGINE,
        INFLECTIONS,
        NOT_ON_MAP,
        GEM_ROUTES,
        PATH_NOT_FIXED,
        UNREADABLE_JOBS,
        NO_CODE,
        IN_CODE_JOBS,
        ikarita_model::HOST_NOT_FIXED,
        ikarita_model::FOLDER_NOT_FIXED,
    ]
    .map(str::to_owned)
    .into_iter()
    .chain([ikarita_model::over_the_limit(crate::routes::ROUTE)])
    .collect()
}

/// One entry.
pub(crate) fn entry(text: &str, place: Option<Place>) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place,
    }
}

/// The entries of the content of one kept file.
pub(crate) fn of_file(path: &str, read: Option<&Read>) -> Vec<NotLookedFor> {
    match read {
        Some(Read::Refused) => vec![entry(REFUSED, Some(Place::file(path)))],
        Some(Read::Code { file, .. }) => {
            let mut list = Vec::new();
            if let Some(line) = file.dynamic {
                list.push(entry(DYNAMIC, Some(Place::line(path, line))));
            }
            if let Some(line) = file.read_dynamic {
                list.push(entry(
                    ikarita_model::FOLDER_NOT_FIXED,
                    Some(Place::line(path, line)),
                ));
            }
            if file.partial {
                list.push(entry(PARTIAL, Some(Place::file(path))));
            }
            if file.over {
                list.push(entry(OVER_REFERENCES, Some(Place::file(path))));
            }
            list
        }
        _ => Vec::new(),
    }
}

/// One entry of the loose files for each folder of the root, at its
/// first file (D406).
pub(crate) fn loose<'a>(files: impl Iterator<Item = &'a String>) -> Vec<NotLookedFor> {
    let mut first: BTreeMap<&str, &str> = BTreeMap::new();
    for path in files {
        let top = path.split_once('/').map_or(".", |(top, _)| top);
        first.entry(top).or_insert(path);
    }
    first
        .into_values()
        .map(|path| entry(LOOSE, Some(Place::file(path))))
        .collect()
}
