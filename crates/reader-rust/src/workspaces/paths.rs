//! The paths of the tree: a path that a `Cargo.toml` writes becomes
//! relative to the root, after the symbolic links of both are resolved
//! (04a).

use std::collections::BTreeSet;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};

use super::join;

/// The root of the tree and its files. When a path, as it is written, is a
/// file or a folder of the file list with no symbolic link on the way, it
/// keeps that spelling: on macOS the resolved path has the spelling of the
/// disk (a decomposed `é`), and git lists the precomposed one.
pub(crate) struct Paths {
    given: PathBuf,
    resolved: PathBuf,
    /// The files of the list and their folders, as the list spells them.
    listed: BTreeSet<String>,
}

impl Paths {
    pub(crate) fn new(root: &Path, files: &BTreeSet<String>) -> Self {
        let mut listed = BTreeSet::from([String::new()]);
        for file in files {
            listed.insert(file.clone());
            let mut at = file.as_str();
            while let Some((folder, _)) = at.rsplit_once('/') {
                if !listed.insert(folder.to_owned()) {
                    break;
                }
                at = folder;
            }
        }
        Paths {
            given: root.to_path_buf(),
            resolved: root.canonicalize().unwrap_or_else(|_| root.to_path_buf()),
            listed,
        }
    }

    /// The path that a file of the folder writes, relative to the root with
    /// `/`: the empty text for the root itself, `None` outside the tree.
    pub(crate) fn from(&self, folder: &str, written: &str) -> Option<String> {
        self.relative(&normal(&self.given.join(folder).join(written)))
    }

    /// The folder that a `Cargo.toml` writes, when it has a `Cargo.toml` of
    /// the list. A folder with another spelling of the same name (macOS)
    /// takes the spelling of the list.
    pub(crate) fn package(&self, folder: &str, written: &str) -> Option<String> {
        let found = self.from(folder, written)?;
        if self.lists(&join(&found, "Cargo.toml")) {
            return Some(found);
        }
        let identity = |path: &Path| {
            let meta = std::fs::metadata(path).ok()?;
            Some((meta.dev(), meta.ino()))
        };
        let same = identity(&self.given.join(join(&found, "Cargo.toml")))?;
        self.listed
            .iter()
            .filter_map(|path| manifest_folder(path))
            .find(|other| identity(&self.given.join(join(other, "Cargo.toml"))) == Some(same))
            .map(str::to_owned)
    }

    /// The path of a target file that is there: a file of the list, or a
    /// symbolic link. A file that git ignores is not there: another
    /// computer does not have it.
    pub(crate) fn target(&self, folder: &str, written: &str) -> Option<String> {
        let path = normal(&self.given.join(folder).join(written));
        let found = self.relative(&path)?;
        if self.lists(&found) {
            return path.is_file().then_some(found);
        }
        path.symlink_metadata()
            .is_ok_and(|meta| meta.file_type().is_symlink())
            .then_some(found)
    }

    /// The names in a folder that a package writes: the ones of the list,
    /// and the symbolic links on the disk.
    pub(crate) fn names(&self, folder: &str, written: &str) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        let Some(found) = self.from(folder, written).filter(|found| self.lists(found)) else {
            return names;
        };
        names.extend(
            self.below(&found)
                .filter(|path| !path.contains('/'))
                .map(str::to_owned),
        );
        let entries = std::fs::read_dir(self.given.join(&found))
            .into_iter()
            .flatten();
        for entry in entries.flatten() {
            if entry.file_type().is_ok_and(|kind| kind.is_symlink()) {
                names.extend(entry.file_name().into_string());
            }
        }
        names
    }

    /// Each folder of the list with a `Cargo.toml`, in byte order.
    pub(crate) fn package_folders(&self) -> impl Iterator<Item = &str> {
        self.listed.iter().filter_map(|path| manifest_folder(path))
    }

    pub(crate) fn lists(&self, path: &str) -> bool {
        self.listed.contains(path)
    }

    /// The listed paths below a folder, relative to it.
    fn below<'s>(&'s self, folder: &str) -> impl Iterator<Item = &'s str> {
        let prefix = if folder.is_empty() {
            String::new()
        } else {
            format!("{folder}/")
        };
        self.listed
            .range(prefix.clone()..)
            .map_while(move |path| path.strip_prefix(&prefix))
            .filter(|path| !path.is_empty())
    }

    fn relative(&self, path: &Path) -> Option<String> {
        if let Some(spelled) = self.as_listed(path) {
            return Some(spelled);
        }
        let resolved = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
        let rest = resolved
            .strip_prefix(&self.resolved)
            .or_else(|_| resolved.strip_prefix(&self.given))
            .ok()?;
        let names: Option<Vec<&str>> = rest.iter().map(|name| name.to_str()).collect();
        Some(names?.join("/"))
    }

    /// The path below the root as it is spelled, when that is a file or
    /// a folder of the list and no name on the way is a symbolic link.
    fn as_listed(&self, path: &Path) -> Option<String> {
        let (root, rest) = [&self.given, &self.resolved]
            .into_iter()
            .find_map(|root| Some((root, path.strip_prefix(root).ok()?)))?;
        let mut names = Vec::new();
        for component in rest.components() {
            let Component::Normal(name) = component else {
                return None;
            };
            names.push(name.to_str()?);
        }
        let relative = names.join("/");
        if !self.listed.contains(&relative) {
            return None;
        }
        let mut at = root.clone();
        for name in names {
            at.push(name);
            let meta = std::fs::symlink_metadata(&at).ok()?;
            if meta.file_type().is_symlink() {
                return None;
            }
        }
        Some(relative)
    }
}

/// The folder of a `Cargo.toml`.
fn manifest_folder(path: &str) -> Option<&str> {
    if path == "Cargo.toml" {
        return Some("");
    }
    path.strip_suffix("/Cargo.toml")
}

/// The path with no `.` and no `..`, as `cargo` makes it: from the names
/// only, before a symbolic link is resolved.
fn normal(path: &Path) -> PathBuf {
    let mut made = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                made.pop();
            }
            other => made.push(other),
        }
    }
    made
}
