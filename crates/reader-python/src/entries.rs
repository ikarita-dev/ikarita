use std::collections::BTreeMap;

use ikarita_model::{CodeRead, NotLookedFor, Place};

use crate::parse::PyFile;
use crate::request::{NO_PROGRAM, OPEN_TABLE, OVER_STEPS};

pub(crate) const LOOSE: &str = "Python files outside a Python project";
pub(crate) const PARTIAL: &str = "Python files that the map reads only in part";
pub(crate) const OVER_REFERENCES: &str = "Python files with references over the limit of the map";
pub(crate) const UNREADABLE: &str = "Python manifests that cannot be read";
pub(crate) const DYNAMIC: &str = "imports whose module is not a fixed text";
pub(crate) const NOT_HELD: &str = "imports of a file that the repository does not hold";
pub(crate) const STRINGS: &str =
    "functions and classes that a signal, a plugin or a name in a string gives";
pub(crate) const NO_ENGINE: &str = "database packages that do not name their engine";
pub(crate) const ENV_DYNAMIC: &str = "environment variables with a name that is not a fixed text";
pub(crate) const DEFAULT_ENGINE: &str = "the database engine that the environment chooses: the map shows the default of the configuration";
pub(crate) const REFUSED: &str = "files too large or too deeply nested to read";
pub(crate) const OVER_FILES: &str = "code files over the limit of the map";
pub(crate) const NOT_ON_MAP: &str = "routes whose controller is not on the map";
pub(crate) const PATH_NOT_FIXED: &str = "routes whose path is not a fixed text";
pub(crate) const PACKAGE_ROUTES: &str = "routes that a package adds";
pub(crate) const VIEW_NOT_FIXED: &str = "views with a name that is not a fixed text";
pub(crate) const COMMAND_NOT_FIXED: &str = "commands with a name that is not a fixed text";
pub(crate) const ARGPARSE: &str = "commands of argparse";
pub(crate) const TOOL_NOT_FIXED: &str = "tools with a name that is not a fixed text";
pub(crate) const MCP_OTHER: &str = "resources and prompts of an MCP server";
pub(crate) const NO_CODE: &str = "jobs whose code is not on the map";
pub(crate) const IN_CODE_JOBS: &str = "job schedules in code";
pub(crate) const FOREIGN: &str = "notebooks of another language than Python";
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
        STRINGS,
        NO_ENGINE,
        ENV_DYNAMIC,
        DEFAULT_ENGINE,
        REFUSED,
        OVER_FILES,
        NOT_ON_MAP,
        PATH_NOT_FIXED,
        PACKAGE_ROUTES,
        VIEW_NOT_FIXED,
        COMMAND_NOT_FIXED,
        ARGPARSE,
        TOOL_NOT_FIXED,
        MCP_OTHER,
        NO_CODE,
        IN_CODE_JOBS,
        SERVER_CRON,
        FOREIGN,
        OVER_STEPS,
        OPEN_TABLE,
        NO_PROGRAM,
        ikarita_model::HOST_NOT_FIXED,
        ikarita_model::FOLDER_NOT_FIXED,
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
pub(crate) fn of_file(path: &str, read: Option<&CodeRead<PyFile>>) -> Vec<NotLookedFor> {
    let at_file = |text| entry(text, Some(Place::file(path)));
    match read {
        Some(CodeRead::Refused) => vec![at_file(REFUSED)],
        Some(CodeRead::Code { file, .. }) => [
            file.partial.then(|| at_file(PARTIAL)),
            file.over.then(|| at_file(OVER_REFERENCES)),
            file.dynamic
                .map(|line| entry(DYNAMIC, Some(Place::line(path, line)))),
        ]
        .into_iter()
        .flatten()
        .collect(),
        Some(CodeRead::Script(_)) | None => Vec::new(),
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
