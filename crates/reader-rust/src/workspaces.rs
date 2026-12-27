//! The workspaces of the tree (04a, "How the reader finds its files"): each
//! `Cargo.toml` with its workspace, as `cargo` finds them. A file that is
//! broken takes only its own package from the map.

use std::collections::BTreeMap;

use ikarita_model::{NotLookedFor, Place, TOO_LARGE, Unread};

use manifests::{Manifests, Refused};
use package::At;

pub(crate) use paths::Paths;

mod glob;
mod manifests;
mod members;
mod package;
mod paths;
mod require;
mod targets;

/// The entry for a package that its workspace does not include (04a).
pub(crate) const NOT_INCLUDED: &str = "Cargo packages under a workspace that does not include them";

/// The entry for a `Cargo.toml` that cannot be read (04a, D986).
pub(crate) const UNREADABLE: &str = "Cargo.toml files that cannot be read";

/// The entry for the `Cargo.toml` of a template of a project (04a, D986).
pub(crate) const TEMPLATE: &str = "Cargo.toml files that are templates";

/// The entry for a member of a workspace that is not there (04a, D986).
pub(crate) const NO_MEMBER: &str = "Cargo workspace members that are not in the repository";

/// The entry for a dependency with a path that is not there (04a, D986).
pub(crate) const NO_FOLDER: &str = "Cargo dependencies whose folder is not in the repository";

/// The entry for a package that names a workspace that is not there (04a,
/// D986).
pub(crate) const NO_WORKSPACE: &str = "Cargo packages whose workspace is not in the repository";

#[derive(Debug)]
pub(crate) struct Package {
    pub name: String,
    /// The path of its `Cargo.toml`.
    pub manifest: String,
    pub description: Option<String>,
    pub targets: Vec<Target>,
    pub dependencies: Vec<Dependency>,
}

/// The kinds of targets that the reader tells apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Library {
        cdylib: bool,
    },
    Binary,
    /// A test, an example, a benchmark or a build script.
    Other,
}

#[derive(Debug)]
pub(crate) struct Target {
    pub kind: Kind,
    pub name: String,
    /// The root file, `None` for a file outside the tree.
    pub root: Option<String>,
    /// True for the edition 2015, for the resolution of paths (04c).
    pub edition_2015: bool,
}

#[derive(Debug)]
pub(crate) struct Dependency {
    pub name: String,
    /// False for a dependency of the tests or of the build script.
    pub normal: bool,
    /// The key in `Cargo.toml` when the entry names its package.
    pub rename: Option<String>,
    /// The folder of a path dependency inside the tree.
    pub folder: Option<String>,
    /// The place of a path with no `Cargo.toml` in the tree.
    pub missing: Option<Place>,
    /// The version requirement; `*` when the manifest gives none.
    pub req: String,
    /// The features that the manifest writes.
    pub features: Vec<String>,
}

/// One workspace: its root folder, relative to the root of the tree, and its
/// packages that are candidates.
#[derive(Debug)]
pub(crate) struct Workspace {
    pub root: String,
    pub packages: Vec<Package>,
}

/// What the manifests of the tree give.
#[derive(Debug, Default)]
pub(crate) struct Found {
    /// In the order of the first candidate of each one.
    pub workspaces: Vec<Workspace>,
    pub entries: Vec<NotLookedFor>,
    /// The manifests that cannot be read (29a).
    pub unread: Vec<Unread>,
}

/// The workspaces of the candidates.
pub(crate) fn workspaces(
    paths: &Paths,
    candidates: &[String],
    read: &dyn Fn(&str) -> Option<String>,
) -> Found {
    let manifests = Manifests::new(read);
    let mut found = Found::default();
    let mut members: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for candidate in candidates {
        let folder = crate::resolve::parent(candidate);
        let own = match manifests.of(&folder) {
            Ok(own) => own,
            Err(refused) => {
                found.refuse(candidate, refused);
                continue;
            }
        };
        let search = members::Search {
            paths,
            manifests: &manifests,
        };
        let home = search.root_of(&folder);
        if home.lost {
            found.entry(NO_WORKSPACE, Place::file(candidate));
        }
        let of_root = members.entry(home.root.clone()).or_insert_with(|| {
            let (folders, missing) = search.members(&home.root);
            for place in missing {
                found.entry(NO_MEMBER, place);
            }
            folders
        });
        if own.package().is_none() {
            continue;
        }
        if !of_root.contains(&folder) {
            found.entry(NOT_INCLUDED, Place::file(candidate));
            continue;
        }
        let root = manifests.of(&home.root).ok();
        let root = root.as_deref().map(|manifest| At {
            folder: &home.root,
            manifest,
        });
        let own = At {
            folder: &folder,
            manifest: &own,
        };
        let Some(package) = package::package(own, root, paths) else {
            continue;
        };
        for dependency in &package.dependencies {
            if let Some(place) = &dependency.missing {
                found.entry(NO_FOLDER, place.clone());
            }
        }
        found.add(home.root, package);
    }
    // The crates of a workspace in the order of their folders: the order of
    // `members` says nothing about the code, so it changes nothing.
    for workspace in &mut found.workspaces {
        workspace
            .packages
            .sort_by(|a, b| a.manifest.cmp(&b.manifest));
    }
    found
}

impl Found {
    fn entry(&mut self, text: &str, place: Place) {
        self.entries.push(NotLookedFor {
            text: text.to_owned(),
            place: Some(place),
        });
    }

    /// Gives the files over the limit of size their reason.
    pub(crate) fn say_too_large(&mut self, large: &[String]) {
        for file in &mut self.unread {
            if large.contains(&file.path) {
                file.reason = Some(TOO_LARGE.to_owned());
            }
        }
    }

    fn refuse(&mut self, candidate: &str, refused: Refused) {
        let (line, reason) = match &refused {
            Refused::Template => return self.entry(TEMPLATE, Place::file(candidate)),
            Refused::NoText => (None, "it is not UTF-8 text"),
            Refused::Broken(line, reason) => (*line, reason.as_str()),
        };
        self.unread.push(Unread::because(candidate, line, reason));
        self.entry(
            UNREADABLE,
            Place {
                path: candidate.to_owned(),
                line,
            },
        );
    }

    fn add(&mut self, root: String, package: Package) {
        match self.workspaces.iter_mut().find(|other| other.root == root) {
            Some(workspace) => workspace.packages.push(package),
            None => self.workspaces.push(Workspace {
                root,
                packages: vec![package],
            }),
        }
    }
}

fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_owned()
    } else {
        format!("{folder}/{name}")
    }
}

// The tests write folders and compare the reader with the real `cargo`.
#[cfg(test)]
#[expect(clippy::disallowed_types, clippy::disallowed_methods)]
mod tests;
