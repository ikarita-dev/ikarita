//! The Go modules and their packages (05a, "How the reader finds its
//! files" and "The calls of go"): the calls for each Go module in byte
//! order of its `go.mod`, the short path and the folder of each package,
//! and its files that are in the list.

use std::collections::HashSet;

use ikarita_model::{
    CommandRunner, DATA_LIMIT, Folder, FromFiles, NotLookedFor, Place, Program, ReaderError,
    StableName, TOO_LARGE, Tree, Unread, read_start,
};

use crate::golist::{self, ListedPackage, NoAnswer};
use crate::gomod::Fault;
use crate::paths::{candidates, folder_of, is_skipped_folder, join};
use crate::{from_files, gomod};

pub(crate) const UNREADABLE: &str = "go.mod files that cannot be read";

/// One Go module, with the packages of the output of `go` that the
/// reader keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Module {
    pub go_mod: String,
    /// The module folder.
    pub folder: Folder,
    pub name: StableName,
    /// The module path.
    pub path: String,
    pub packages: Vec<Package>,
    /// Set when `go` could not answer, so that the packages come from the
    /// files alone (05a).
    pub from_files: Option<FromFiles>,
}

/// One package of the output of `go`, with its files of the list as
/// paths from the root, each list in byte order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Package {
    /// The package folder.
    pub folder: Folder,
    pub short: String,
    pub import_path: String,
    /// `Name` of `go list`, empty when `go` gives none.
    pub name: String,
    /// The names in `GoFiles` and `CgoFiles`.
    pub built: Vec<String>,
    /// The names in `IgnoredGoFiles` that do not end in `_test.go`.
    pub other: Vec<String>,
    /// The test files.
    pub tests: Vec<String>,
    /// True when `go` gives none of the five file lists: a folder that
    /// `go` refuses as a package, for example a name with a space.
    pub refused: bool,
}

/// The Go modules of the tree, and the `go.mod` files that cannot be read.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Modules {
    pub list: Vec<Module>,
    pub entries: Vec<NotLookedFor>,
    pub unread: Vec<Unread>,
}

/// Each Go module of the tree, with its packages. No candidate gives no
/// module, and runs no `go`. A `go.mod` that `go` refuses gives an entry
/// and no module (05a).
///
/// # Errors
///
/// The error of a call of `go` that has another reason than the `go.mod`,
/// for the first Go module that gives one. When `go` is missing or too old,
/// the packages come from the files (05a).
pub(crate) fn modules(tree: &Tree, run: &dyn CommandRunner) -> Result<Modules, ReaderError> {
    let listed: HashSet<&str> = tree.files.iter().map(String::as_str).collect();
    let mut modules = Modules::default();
    let found = candidates(&tree.files);
    let folders: Vec<&str> = found.iter().map(|go_mod| folder_of(go_mod)).collect();
    for go_mod in found {
        let folder = Folder::new(folder_of(go_mod)).map_err(|error| ReaderError::Internal {
            message: format!("the folder of {go_mod} is not valid: {error}"),
        })?;
        let bytes = read_start(&tree.root.join(go_mod), DATA_LIMIT + 1).unwrap_or_default();
        if bytes.len() as u64 > DATA_LIMIT {
            // No call of `go`, which would read it too.
            modules.refused(go_mod, Some((None, TOO_LARGE)), &NoAnswer::Missing);
            continue;
        }
        let answer = golist::module_path(run, &folder)
            .and_then(|path| Ok((path, golist::packages(run, &folder)?)));
        let (path, listed_packages, from_files) = match answer {
            Ok((path, packages)) => (path, packages, None),
            Err(NoAnswer::Failed(error)) if !golist::is_too_old(&error) => return Err(error),
            Err(answer) => {
                let read = match String::from_utf8(bytes) {
                    Ok(text) => gomod::read(&text),
                    Err(_) => Err((None, "it is not UTF-8 text")),
                };
                let module = match read {
                    Ok(module) if golist::cannot_answer(&answer) => module,
                    read => {
                        modules.refused(go_mod, read.err(), &answer);
                        continue;
                    }
                };
                let packages = from_files::packages(tree, folder.as_str(), &module, &folders);
                let from_files = FromFiles {
                    manifest: go_mod.to_owned(),
                    command: Program::Go,
                    missing: answer == NoAnswer::Missing,
                    version: module.version,
                };
                (module.path, packages, Some(from_files))
            }
        };
        let packages = listed_packages
            .into_iter()
            .filter_map(|package| keep(package, &folder, &path, &listed))
            .collect();
        modules.list.push(Module {
            go_mod: go_mod.to_owned(),
            name: StableName::of_go_module(&folder),
            folder,
            path,
            packages,
            from_files,
        });
    }
    Ok(modules)
}

impl Modules {
    /// A `go.mod` that gives no module. The map gets only the line that
    /// this reader finds itself, so that it is the same with each `go`; the
    /// message to the person has the words of `go`.
    fn refused(&mut self, go_mod: &str, fault: Option<Fault>, answer: &NoAnswer) {
        let line = fault.and_then(|(line, _)| line);
        self.entries.push(NotLookedFor {
            text: UNREADABLE.to_owned(),
            place: Some(Place {
                path: go_mod.to_owned(),
                line,
            }),
        });
        let words = match answer {
            NoAnswer::Refused(message) => golist::fault(message),
            _ => None,
        };
        self.unread.push(match (words, fault) {
            (Some((own, reason)), _) => Unread::because(go_mod, own.or(line), &reason),
            (None, Some((line, reason))) => Unread::because(go_mod, line, reason),
            (None, None) => Unread::file(go_mod),
        });
    }
}

/// A package of the output, or `None` when its `ImportPath` does not
/// start with the module path or its folder is in a skipped path.
fn keep(
    package: ListedPackage,
    module_folder: &Folder,
    module_path: &str,
    listed: &HashSet<&str>,
) -> Option<Package> {
    let short = if package.import_path == module_path {
        "."
    } else {
        package
            .import_path
            .strip_prefix(module_path)?
            .strip_prefix('/')?
    }
    .to_owned();
    let folder = join(module_folder.as_str(), &short);
    if is_skipped_folder(&folder) {
        return None;
    }
    let folder = Folder::new(&folder).ok()?;
    let in_list = |names: &mut dyn Iterator<Item = &String>| -> Vec<String> {
        let mut paths: Vec<String> = names
            .filter(|name| !name.contains('/'))
            .map(|name| join(folder.as_str(), name))
            .filter(|path| listed.contains(path.as_str()))
            .collect();
        paths.sort();
        paths.dedup();
        paths
    };
    let refused = package.go_files.is_empty()
        && package.cgo_files.is_empty()
        && package.ignored_go_files.is_empty()
        && package.test_go_files.is_empty()
        && package.x_test_go_files.is_empty();
    let is_test = |name: &&String| name.ends_with("_test.go");
    let built = in_list(&mut package.go_files.iter().chain(&package.cgo_files));
    let other = in_list(
        &mut package
            .ignored_go_files
            .iter()
            .filter(|name| !is_test(name)),
    );
    let tests = in_list(
        &mut package
            .test_go_files
            .iter()
            .chain(&package.x_test_go_files)
            .chain(package.ignored_go_files.iter().filter(is_test)),
    );
    Some(Package {
        short,
        folder,
        import_path: package.import_path,
        name: package.name,
        built,
        other,
        tests,
        refused,
    })
}

#[cfg(test)]
mod tests;
