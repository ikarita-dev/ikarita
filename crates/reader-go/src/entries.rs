//! What the Go reader did not look for (05c, "What the Go reader did not
//! look for"; 05a, "Go packages", "A file that does not parse" and
//! "Sameness"), except the entries of the cases of a pattern, which come
//! with the patterns.

use std::collections::HashSet;

use ikarita_model::{NotLookedFor, Place};

use crate::modules::Module;
use crate::package::ReadPackage;
use crate::paths::{file_name, folder_of, is_inside, is_skipped};
use crate::patterns::is_library;
use crate::tags::COBRA;

/// The entry of Go code that `GOOS=linux` and `GOARCH=amd64` exclude.
const CONSTRAINTS: &str = "Go code that build constraints exclude for linux/amd64";

/// The entries with no place when a Go module exists.
const ALWAYS: [&str; 3] = [
    CONSTRAINTS,
    "Go imports that a replace directive sends to a different module",
    "static folders of Go code in a library other than net/http, Gin, Echo and Fiber",
];

/// The entry when a Go package imports cobra.
const COBRA_TREES: &str = "cobra command trees across Go packages";

/// The entry of a file that does not parse, the same for each reader.
const SYNTAX_ERROR: &str = "files with a syntax error";

/// The entry of a file that a limit refused (05a), the same for each
/// reader.
const OVER_A_LIMIT: &str = "files too large or too deeply nested to read";

/// The entries of the templates and the schemas over the limit of size.
pub(crate) fn too_large(paths: &[String]) -> Vec<NotLookedFor> {
    let entries = paths.iter();
    entries
        .map(|path| entry(OVER_A_LIMIT, Some(Place::file(path))))
        .collect()
}

/// The entry of a built file with a second package name.
const SECOND_NAME: &str = "Go files with a second package name in one folder";

/// The entry of a folder that `go` refuses as a package.
const REFUSED: &str = "Go folders that go refuses as packages";

/// The entries of the Go reader, when it found at least one Go module.
pub(crate) fn entries(
    files: &[String],
    modules: &[Module],
    packages: &[ReadPackage],
) -> Vec<NotLookedFor> {
    if modules.is_empty() {
        return Vec::new();
    }
    let mut entries: Vec<NotLookedFor> = ALWAYS.iter().map(|text| entry(text, None)).collect();
    let imports = |accept: &dyn Fn(&str) -> bool| {
        packages.iter().any(|package| {
            package
                .content
                .iter()
                .flat_map(|(_, file)| &file.imports)
                .any(|import| import.path.as_deref().is_some_and(accept))
        })
    };
    for text in crate::request::not_followed(packages) {
        entries.push(entry(text, None));
    }
    // cobra turns on only for its path, as its pattern (05c).
    if imports(&|path| is_library(path, COBRA)) {
        entries.push(entry(COBRA_TREES, None));
    }
    for package in packages {
        for path in &package.broken {
            entries.push(entry(SYNTAX_ERROR, Some(Place::file(path))));
        }
        for path in &package.refused {
            entries.push(entry(OVER_A_LIMIT, Some(Place::file(path))));
        }
        for path in &package.second {
            entries.push(entry(SECOND_NAME, Some(Place::file(path))));
        }
    }
    let refused: HashSet<&str> = modules
        .iter()
        .flat_map(|module| &module.packages)
        .filter(|package| package.refused)
        .map(|package| package.folder.as_str())
        .collect();
    // The first Go file of each refused folder, in byte order.
    let mut seen: HashSet<&str> = HashSet::new();
    for path in files {
        let folder = folder_of(path);
        if file_name(path).ends_with(".go") && refused.contains(folder) && seen.insert(folder) {
            entries.push(entry(REFUSED, Some(Place::file(path))));
        }
    }
    entries.extend(excluded_folders(files, modules, packages, &refused));
    entries
}

/// One entry for each folder of a Go module with a non-test Go file of
/// the list and no Go package, with its first such file in byte order. A
/// folder that `go` refuses has its own entry instead.
fn excluded_folders(
    files: &[String],
    modules: &[Module],
    packages: &[ReadPackage],
    refused: &HashSet<&str>,
) -> Vec<NotLookedFor> {
    let package_folders: HashSet<&str> = packages
        .iter()
        .filter_map(|package| package.part.folder.as_ref().map(|folder| folder.as_str()))
        .collect();
    let mut seen: HashSet<&str> = refused.clone();
    let mut entries = Vec::new();
    for path in files {
        let name = file_name(path);
        let is_code = name.ends_with(".go")
            && !name.ends_with("_test.go")
            && !name.starts_with(['.', '_'])
            && !is_skipped(path);
        // A file of a nested Go module is in that module; the folders of
        // the packages of all modules count, so the result is the same as
        // for each module alone.
        let in_module = modules
            .iter()
            .any(|module| is_inside(path, module.folder.as_str()));
        let folder = folder_of(path);
        if is_code && in_module && !package_folders.contains(folder) && seen.insert(folder) {
            entries.push(entry(CONSTRAINTS, Some(Place::file(path))));
        }
    }
    entries
}

/// Each fixed text of `notLookedFor` that the Go reader can give (09c): a
/// test checks that each one is safe as markdown.
#[must_use]
pub fn not_looked_for_texts() -> Vec<String> {
    let fixed = [
        COBRA_TREES,
        SYNTAX_ERROR,
        OVER_A_LIMIT,
        SECOND_NAME,
        REFUSED,
        crate::modules::UNREADABLE,
        crate::relations::AMBIGUOUS,
        crate::packages::ENV_DYNAMIC,
        ikarita_model::HOST_NOT_FIXED,
        ikarita_model::FOLDER_NOT_FIXED,
        ikarita_model::SERVED_NOT_FIXED,
        ikarita_model::SERVED_NOT_HERE,
        ikarita_model::SERVED_WITH_CODE,
        ikarita_model::TWO_FOLDERS,
        crate::patterns::cobra::NOT_FOUND,
        crate::patterns::cobra::NO_NAME,
    ];
    ALWAYS
        .iter()
        .copied()
        .chain(fixed)
        .chain(crate::request::texts())
        .map(str::to_owned)
        .chain(
            crate::patterns::PATTERNS
                .iter()
                .map(|pattern| pattern.id())
                .chain(crate::request::patterns())
                .map(ikarita_model::over_the_limit),
        )
        .collect()
}

fn entry(text: &str, place: Option<Place>) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place,
    }
}

#[cfg(test)]
mod tests;
