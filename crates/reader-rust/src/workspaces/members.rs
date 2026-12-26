//! The workspace of a package and the members of a workspace (04a, "The
//! workspace"), with the rules of `cargo`.

use std::collections::BTreeSet;

use ikarita_model::Place;
use toml_edit::Item;

use super::glob;
use super::join;
use super::manifests::{Manifest, Manifests, texts};
use super::package::{At, dependencies};
use super::paths::Paths;
use crate::resolve::parent;

pub(super) struct Search<'a> {
    pub paths: &'a Paths,
    pub manifests: &'a Manifests<'a>,
}

/// The root folder of the workspace of a package.
pub(super) struct Home {
    /// The folder of the package when it has no workspace.
    pub root: String,
    /// True when the package names a workspace that is not there.
    pub lost: bool,
}

impl Search<'_> {
    /// The workspace of a package: its own table `[workspace]`, the folder
    /// that it names, or the first folder above it with a `[workspace]` that
    /// does not exclude it.
    pub(super) fn root_of(&self, folder: &str) -> Home {
        let home = |root: String, lost: bool| Home { root, lost };
        let Ok(own) = self.manifests.of(folder) else {
            return home(folder.to_owned(), false);
        };
        if own.workspace().is_some() {
            return home(folder.to_owned(), false);
        }
        if let Some(named) = named_root(&own) {
            return match self.named(folder, named) {
                Some(root) => home(root, false),
                None => home(folder.to_owned(), true),
            };
        }
        let mut at = folder.to_owned();
        while !at.is_empty() {
            at = parent(&at);
            let Ok(above) = self.manifests.of(&at) else {
                continue;
            };
            if above.workspace().is_some() {
                if self.excludes(&at, &above, folder) {
                    continue;
                }
                return home(at, false);
            }
            if let Some(root) = named_root(&above).and_then(|named| self.named(&at, named)) {
                return home(root, false);
            }
        }
        home(folder.to_owned(), false)
    }

    /// The workspace that a `package.workspace` names, when it is one.
    fn named(&self, folder: &str, named: &str) -> Option<String> {
        let root = self.paths.package(folder, named)?;
        let manifest = self.manifests.of(&root).ok()?;
        manifest.workspace().map(|_| root)
    }

    /// True when the workspace excludes the folder: below a folder of
    /// `exclude` and not below one of `members`.
    fn excludes(&self, root: &str, manifest: &Manifest, folder: &str) -> bool {
        let below = |key: &str| {
            texts(
                manifest
                    .table(&["workspace"])
                    .and_then(|table| table.get(key)),
            )
            .iter()
            .filter_map(|(path, _)| self.paths.from(root, path))
            .any(|above| is_in(folder, &above))
        };
        below("exclude") && !below("members")
    }

    /// The folders of the packages of a workspace, and the places of the
    /// members that are not there. A root with no `[workspace]` has only its
    /// own package. The order is the one of `cargo`: each member as the list
    /// says it, with its path dependencies after it, and the root last.
    pub(super) fn members(&self, root: &str) -> (Vec<String>, Vec<Place>) {
        let mut folders = Vec::new();
        let mut missing = Vec::new();
        let Ok(manifest) = self.manifests.of(root) else {
            return (folders, missing);
        };
        let Some(table) = manifest.workspace() else {
            return (vec![root.to_owned()], missing);
        };
        let mut open = Vec::new();
        for (written, span) in texts(table.get("members")) {
            if glob::is_pattern(&written) {
                open.extend(self.matching(root, &written));
            } else if let Some(folder) = self.paths.package(root, &written) {
                open.push(folder);
            } else {
                missing.push(Place {
                    path: join(root, "Cargo.toml"),
                    line: manifest.line(span),
                });
            }
        }
        if manifest.package().is_some() {
            open.push(root.to_owned());
        }
        open.reverse();
        let mut seen = BTreeSet::new();
        while let Some(folder) = open.pop() {
            if seen.contains(&folder)
                || folder != root && self.excludes(root, &manifest, &folder)
                || self.root_of(&folder).root != root
            {
                continue;
            }
            // A path dependency of a member is a member too.
            if let Ok(own) = self.manifests.of(&folder) {
                let own = At {
                    folder: &folder,
                    manifest: &own,
                };
                let shared = At {
                    folder: root,
                    manifest: &manifest,
                };
                open.extend(
                    dependencies(own, Some(shared), self.paths)
                        .into_iter()
                        .filter(|dependency| dependency.missing.is_none())
                        .filter_map(|dependency| dependency.folder)
                        .rev(),
                );
            }
            seen.insert(folder.clone());
            folders.push(folder);
        }
        (folders, missing)
    }

    /// The folders with a `Cargo.toml` that a pattern of `members` names,
    /// also through a symbolic link.
    fn matching(&self, root: &str, pattern: &str) -> Vec<String> {
        // A pattern can start above the root (`../lib/*`).
        let mut base = root.to_owned();
        let mut rest = pattern;
        while let Some(after) = rest.strip_prefix("../") {
            base = parent(&base);
            rest = after;
        }
        let mut found: Vec<String> = self
            .paths
            .package_folders()
            .filter(|folder| below(folder, &base).is_some_and(|inside| glob::matches(rest, inside)))
            .map(str::to_owned)
            .collect();
        // The links of the folder before a last pattern (`crates/*`).
        if let Some((folder, last)) = rest.trim_end_matches('/').rsplit_once('/')
            && !glob::is_pattern(folder)
        {
            found.extend(
                self.paths
                    .names(&base, folder)
                    .iter()
                    .filter(|name| glob::matches(last, name))
                    .filter_map(|name| self.paths.package(&base, &format!("{folder}/{name}"))),
            );
        }
        found.sort();
        found
    }
}

/// The folder of the key `workspace` in `[package]`.
fn named_root(manifest: &Manifest) -> Option<&str> {
    manifest.package()?.get("workspace").and_then(Item::as_str)
}

/// The path of a folder below another one, the empty text for itself.
fn below<'f>(folder: &'f str, above: &str) -> Option<&'f str> {
    if above.is_empty() {
        return Some(folder);
    }
    let rest = folder.strip_prefix(above)?;
    if rest.is_empty() {
        return Some("");
    }
    rest.strip_prefix('/')
}

fn is_in(folder: &str, above: &str) -> bool {
    below(folder, above).is_some()
}
