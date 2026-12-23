use std::collections::BTreeMap;

use ikarita_model::{NotLookedFor, Place};

use crate::child::Read;

pub(crate) const LOOSE: &str = "PHP files outside a composer.json and a website";
pub(crate) const PARTIAL: &str = "PHP files that the map reads only in part";
pub(crate) const OVER_REFERENCES: &str = "PHP files with references over the limit of the map";
pub(crate) const UNREADABLE: &str = "composer.json files that cannot be read";
pub(crate) const DYNAMIC: &str = "requires whose path is not a fixed text";
pub(crate) const NOT_HELD: &str = "requires of a file that the repository does not hold";
pub(crate) const CONTAINER: &str =
    "classes and functions that a service container, a facade, a hook or a name in a string gives";
pub(crate) const DATA: &str = "PHP code in configuration files, route files and templates";
pub(crate) const NO_ENGINE: &str = "database packages that do not name their engine";
pub(crate) const ENV_DYNAMIC: &str = "environment variables with a name that is not a fixed text";
pub(crate) const DEFAULT_ENGINE: &str = "the database engine that the environment chooses: the map shows the default of the configuration";
pub(crate) const REFUSED: &str = "files too large or too deeply nested to read";
pub(crate) const OVER_FILES: &str = "code files over the limit of the map";
pub(crate) const LATER: [&str; 2] = [
    "PHP routes, views and commands",
    "PHP schedules, addresses and content folders",
];

/// Each fixed text of `notLookedFor` that the reader gives (09c): a test
/// checks that each one is safe as markdown.
#[must_use]
pub fn not_looked_for_texts() -> Vec<String> {
    [
        LOOSE,
        PARTIAL,
        OVER_REFERENCES,
        UNREADABLE,
        DYNAMIC,
        NOT_HELD,
        CONTAINER,
        DATA,
        NO_ENGINE,
        ENV_DYNAMIC,
        DEFAULT_ENGINE,
        REFUSED,
        OVER_FILES,
    ]
    .into_iter()
    .chain(LATER)
    .map(str::to_owned)
    .collect()
}

pub(crate) fn entry(text: &str, place: Option<Place>) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place,
    }
}

/// The entries of the content of one kept file.
pub(crate) fn of_file(path: &str, read: Option<&Read>) -> Vec<NotLookedFor> {
    let at_file = |text| entry(text, Some(Place::file(path)));
    match read {
        Some(Read::Refused) => vec![at_file(REFUSED)],
        Some(Read::Code { file, .. }) => [
            file.partial.then(|| at_file(PARTIAL)),
            file.over.then(|| at_file(OVER_REFERENCES)),
        ]
        .into_iter()
        .flatten()
        .collect(),
        None => Vec::new(),
    }
}

/// One entry of the loose files for each folder of the root, at its first
/// file.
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
