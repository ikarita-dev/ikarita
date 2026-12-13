//! The Go modules and their packages (05a, "How the reader finds its
//! files" and "The calls of go"): the calls for each Go module in byte
//! order of its `go.mod`, the short path and the folder of each package,
//! and its files that are in the list.

use std::collections::HashSet;

use ikarita_model::{CommandRunner, Folder, ReaderError, StableName, Tree};

use crate::golist::{self, ListedPackage};
use crate::paths::{candidates, folder_of, is_skipped_folder, join};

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

/// Each Go module of the tree, with its packages. No candidate gives no
/// module, and runs no `go`.
///
/// # Errors
///
/// The errors of the calls of `go`, for the first Go module that gives
/// one.
pub(crate) fn modules(tree: &Tree, run: &dyn CommandRunner) -> Result<Vec<Module>, ReaderError> {
    let listed: HashSet<&str> = tree.files.iter().map(String::as_str).collect();
    let mut modules = Vec::new();
    for go_mod in candidates(&tree.files) {
        let folder = Folder::new(folder_of(go_mod)).map_err(|error| ReaderError::Internal {
            message: format!("the folder of {go_mod} is not valid: {error}"),
        })?;
        let path = golist::module_path(run, &folder, go_mod)?;
        let packages = golist::packages(run, &folder, go_mod)?
            .into_iter()
            .filter_map(|package| keep(package, &folder, &path, &listed))
            .collect();
        modules.push(Module {
            go_mod: go_mod.to_owned(),
            name: StableName::of_go_module(&folder),
            folder,
            path,
            packages,
        });
    }
    Ok(modules)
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
