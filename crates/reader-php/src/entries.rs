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
pub(crate) const DATA: &str = "PHP code in configuration files";
pub(crate) const TEMPLATES: &str = "the content of Blade, Twig and PHP templates";
pub(crate) const NO_ENGINE: &str = "database packages that do not name their engine";
pub(crate) const ENV_DYNAMIC: &str = "environment variables with a name that is not a fixed text";
pub(crate) const DEFAULT_ENGINE: &str = "the database engine that the environment chooses: the map shows the default of the configuration";
pub(crate) const REFUSED: &str = "files too large or too deeply nested to read";
pub(crate) const OPEN_QUERY: &str =
    "queries of a CakePHP or a Laravel app whose table the code does not name";
pub(crate) const OVER_FILES: &str = "code files over the limit of the map";
pub(crate) const NOT_ON_MAP: &str = "routes whose controller is not on the map";
pub(crate) const NO_ROUTE: &str = "controllers that no route of the map reaches";
pub(crate) const NAME_NOT_REACHED: &str =
    "actions whose name no address reaches: DashedRoute of CakePHP changes it";
pub(crate) const PATH_NOT_FIXED: &str = "routes whose path is not a fixed text";
pub(crate) const PACKAGE_ROUTES: &str = "routes that a package adds";
pub(crate) const NOT_LOADED: &str = "route files that no code loads by a fixed path";
pub(crate) const UNREADABLE_ROUTES: &str = "route files that cannot be read";
pub(crate) const VIEW_NOT_FIXED: &str = "views with a name that is not a fixed text";
pub(crate) const COMMAND_NOT_FIXED: &str = "commands with a name that is not a fixed text";
pub(crate) const NO_CODE: &str = "jobs whose code is not on the map";
pub(crate) const IN_CODE_JOBS: &str = "job schedules in code";
pub(crate) const SERVER_CRON: &str =
    "cron jobs of the server: no file of the repository declares them";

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
        TEMPLATES,
        NO_ENGINE,
        ENV_DYNAMIC,
        DEFAULT_ENGINE,
        REFUSED,
        OPEN_QUERY,
        OVER_FILES,
        NOT_ON_MAP,
        NO_ROUTE,
        NAME_NOT_REACHED,
        PATH_NOT_FIXED,
        PACKAGE_ROUTES,
        NOT_LOADED,
        UNREADABLE_ROUTES,
        VIEW_NOT_FIXED,
        COMMAND_NOT_FIXED,
        NO_CODE,
        IN_CODE_JOBS,
        SERVER_CRON,
        ikarita_model::HOST_NOT_FIXED,
        ikarita_model::FOLDER_NOT_FIXED,
        ikarita_model::NO_WAY_IN,
    ]
    .into_iter()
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
        Some(Read::Script(_)) | None => Vec::new(),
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
