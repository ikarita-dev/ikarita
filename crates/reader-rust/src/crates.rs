//! The crates (04a, step 6 of "How the reader finds its files", "Crates",
//! "The output", "Tags"): the packages of the kept workspaces that are
//! candidates and have a library or a `bin` target.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{CrateKey, NotLookedFor, Output, Place};

use crate::resolve::parent;
use crate::workspaces::{Package, Paths, Workspace};

/// The kinds of a library target (04a).
const LIBRARY_KINDS: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];

/// The kinds of the targets that do not count (04a).
const OTHER_KINDS: [&str; 4] = ["test", "example", "bench", "custom-build"];

/// The crates that say what a part is (04a, D125): the one list.
const TAGS: [&str; 14] = [
    "actix-web",
    "askama",
    "axum",
    "clap",
    "diesel",
    "reqwest",
    "rmcp",
    "rocket",
    "rusqlite",
    "sea-orm",
    "sqlx",
    "tauri",
    "tonic",
    "worker",
];

/// One crate, with its paths relative to the root of the tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Crate {
    pub package: String,
    /// The path of its `Cargo.toml`.
    pub manifest: String,
    /// The folder of its `Cargo.toml`: the empty text for the root.
    pub folder: String,
    /// The root folder of its workspace.
    pub workspace_root: String,
    pub description: Option<String>,
    /// The targets that count: the library target first, then the `bin`
    /// targets in byte order of name.
    pub targets: Vec<CrateTarget>,
    /// The root files of the `test`, `example`, `bench` and
    /// `custom-build` targets.
    pub other_files: Vec<String>,
    /// The package names of its normal dependencies.
    pub normal: BTreeSet<String>,
    /// Its normal dependencies with a path inside the tree, in the order
    /// of `cargo` (04c).
    pub path_dependencies: Vec<PathDependency>,
}

/// A normal dependency with a `path` (04c).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PathDependency {
    pub name: String,
    pub rename: Option<String>,
    /// The folder of the dependency, relative to the root of the tree.
    pub folder: String,
}

/// One target that counts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CrateTarget {
    pub name: String,
    pub root: String,
    pub library: bool,
    pub cdylib: bool,
    /// True for the edition 2015 (04c).
    pub edition_2015: bool,
}

/// The entry for a library or `bin` target whose root file is not a file
/// of the tree (04a).
pub(crate) const ROOT_NOT_IN_TREE: &str = "Cargo targets whose root file is not in the tree";

/// The crates of the kept workspaces, and an entry for each package with
/// a library or `bin` target whose root file is not a file of the tree:
/// a file that git ignores, a symbolic link, or a file outside the root.
/// Such a target does not count.
pub(crate) fn crates(
    workspaces: &[Workspace],
    candidates: &[String],
    paths: &Paths,
    files: &BTreeSet<String>,
) -> (Vec<Crate>, Vec<NotLookedFor>) {
    let candidates: BTreeSet<&str> = candidates.iter().map(String::as_str).collect();
    let mut found = Vec::new();
    let mut entries = Vec::new();
    for workspace in workspaces {
        for package in &workspace.packages {
            let Some(manifest) = paths.relative(&package.manifest_path) else {
                continue;
            };
            // A package that is not a candidate is in a skipped folder or
            // not in the file list. A candidate that `cargo` names at
            // another path already has its entry (`workspaces`).
            if !candidates.contains(manifest.as_str()) {
                continue;
            }
            let place = Place::file(&manifest);
            let (made, skipped) = crate_of(package, manifest, &workspace.root, paths, files);
            if skipped {
                entries.push(NotLookedFor {
                    text: ROOT_NOT_IN_TREE.to_owned(),
                    place: Some(place),
                });
            }
            found.extend(made);
        }
    }
    (found, entries)
}

fn crate_of(
    package: &Package,
    manifest: String,
    workspace_root: &str,
    paths: &Paths,
    files: &BTreeSet<String>,
) -> (Option<Crate>, bool) {
    let mut library = None;
    let mut bins = Vec::new();
    let mut other_files = Vec::new();
    let mut skipped = false;
    for target in &package.targets {
        let has = |kinds: &[&str]| {
            target
                .kind
                .iter()
                .any(|kind| kinds.contains(&kind.as_str()))
        };
        let counts = has(&LIBRARY_KINDS) || has(&["bin"]);
        let root = paths
            .relative(&target.src_path)
            .filter(|root| !counts || files.contains(root));
        let Some(root) = root else {
            skipped |= counts;
            continue;
        };
        if has(&LIBRARY_KINDS) {
            library.get_or_insert(CrateTarget {
                name: target.name.clone(),
                root,
                library: true,
                cdylib: target.crate_types.iter().any(|kind| kind == "cdylib"),
                edition_2015: target.edition == "2015",
            });
        } else if has(&["bin"]) {
            bins.push(CrateTarget {
                name: target.name.clone(),
                root,
                library: false,
                cdylib: false,
                edition_2015: target.edition == "2015",
            });
        } else if has(&OTHER_KINDS) {
            other_files.push(root);
        }
    }
    if library.is_none() && bins.is_empty() {
        return (None, skipped);
    }
    bins.sort_by(|a, b| a.name.cmp(&b.name));
    let normal = package
        .dependencies
        .iter()
        .filter(|dependency| dependency.kind.is_none())
        .map(|dependency| dependency.name.clone())
        .collect();
    let path_dependencies = package
        .dependencies
        .iter()
        .filter(|dependency| dependency.kind.is_none())
        .filter_map(|dependency| {
            let folder = paths.relative(dependency.path.as_deref()?)?;
            Some(PathDependency {
                name: dependency.name.clone(),
                rename: dependency.rename.clone(),
                folder,
            })
        })
        .collect();
    let made = Crate {
        package: package.name.clone(),
        folder: parent(&manifest),
        manifest,
        workspace_root: workspace_root.to_owned(),
        description: package.description.clone(),
        targets: library.into_iter().chain(bins).collect(),
        other_files,
        normal,
        path_dependencies,
    };
    (Some(made), skipped)
}

impl Crate {
    /// The main target (04a, 02d): the library target; else the `bin`
    /// target with `<crate folder>/src/main.rs`; else the first `bin`
    /// target in byte order of name.
    pub(crate) fn main_target(&self) -> Option<&CrateTarget> {
        let main = if self.folder.is_empty() {
            "src/main.rs".to_owned()
        } else {
            format!("{}/src/main.rs", self.folder)
        };
        self.targets
            .iter()
            .find(|target| target.library)
            .or_else(|| self.targets.iter().find(|target| target.root == main))
            .or_else(|| self.targets.first())
    }

    /// The outputs, in the fixed order of 04a.
    pub(crate) fn outputs(&self) -> Vec<Output> {
        let library = self.targets.iter().find(|target| target.library);
        let has_bin = self.targets.iter().any(|target| !target.library);
        let worker = library.is_some_and(|target| target.cdylib) && self.normal.contains("worker");
        let desktop = has_bin && self.normal.contains("tauri");
        let mut outputs = Vec::new();
        if library.is_some() && !worker && !desktop {
            outputs.push(Output::Library);
        }
        if has_bin && !desktop {
            outputs.push(Output::Binary);
        }
        if worker {
            outputs.push(Output::Worker);
        }
        if desktop {
            outputs.push(Output::DesktopApp);
        }
        outputs
    }

    /// The tags: each name of the list with a normal dependency, in byte
    /// order.
    pub(crate) fn tags(&self) -> Vec<String> {
        TAGS.iter()
            .filter(|tag| self.normal.contains(**tag))
            .map(|tag| (*tag).to_owned())
            .collect()
    }
}

/// The crate key of each crate, by its manifest: the package name, or the
/// package name and the folder when two crates have the same name (02d).
pub(crate) fn keys(
    crates: &[Crate],
) -> Result<BTreeMap<String, CrateKey>, ikarita_model::NameError> {
    let mut count: BTreeMap<&str, usize> = BTreeMap::new();
    for item in crates {
        *count.entry(&item.package).or_default() += 1;
    }
    crates
        .iter()
        .map(|item| {
            let key = if count.get(item.package.as_str()).copied().unwrap_or(0) > 1 {
                CrateKey::with_folder(&item.package, crate::merge::folder_of(&item.folder)?)
            } else {
                CrateKey::new(&item.package)
            };
            Ok((item.manifest.clone(), key))
        })
        .collect()
}

#[cfg(test)]
mod tests;
