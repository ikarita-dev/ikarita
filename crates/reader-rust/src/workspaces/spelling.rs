//! The spelling of a path from `cargo` (04a, step 5.2): `cargo` can name a
//! manifest in another way than the file list (cargo 1.99 drops the byte
//! 0x7F of a folder name; on macOS, git and cargo can spell a decomposed
//! `é` in two ways). The answer of `cargo` for a candidate must hold that
//! candidate, else the reader gives an entry at the candidate.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use super::{Metadata, Package, Paths, join};

/// The entry for a candidate that the answer of `cargo` does not name at
/// its path (04a, 04d).
pub(crate) const OTHER_PATH: &str = "Cargo packages that cargo names at another path";

/// The identity of a file: its device and its inode.
pub(super) type Identity = dyn Fn(&Path) -> Option<(u64, u64)>;

/// The device and the inode of the file at the path.
pub(super) fn identity(path: &Path) -> Option<(u64, u64)> {
    std::fs::metadata(path)
        .ok()
        .map(|meta| (meta.dev(), meta.ino()))
}

/// Gives each path of the answer the spelling of the file list: a
/// manifest that is not a candidate, but is the same file (the same
/// device and inode) as a candidate, takes the folder of that candidate,
/// in each path of its package below its folder. The same for the root
/// `Cargo.toml` of the workspace.
pub(super) fn respell(
    metadata: &mut Metadata,
    root: &Path,
    paths: &Paths,
    candidates: &[String],
    identity: &Identity,
) {
    let known: Vec<((u64, u64), PathBuf)> = candidates
        .iter()
        .filter_map(|candidate| {
            let path = root.join(candidate);
            Some((identity(&path)?, path))
        })
        .collect();
    let spelled = |manifest: &Path| -> Option<(PathBuf, PathBuf)> {
        if paths
            .relative(manifest)
            .is_some_and(|relative| candidates.contains(&relative))
        {
            return None;
        }
        let same = identity(manifest)?;
        let (_, candidate) = known.iter().find(|(other, _)| *other == same)?;
        Some((
            manifest.parent()?.to_path_buf(),
            candidate.parent()?.to_path_buf(),
        ))
    };
    if let Some((from, to)) = spelled(&metadata.workspace_root.join("Cargo.toml")) {
        replace(&mut metadata.workspace_root, &from, &to);
    }
    for package in &mut metadata.packages {
        if let Some((from, to)) = spelled(&package.manifest_path) {
            respell_package(package, &from, &to);
        }
    }
}

fn respell_package(package: &mut Package, from: &Path, to: &Path) {
    replace(&mut package.manifest_path, from, to);
    for target in &mut package.targets {
        replace(&mut target.src_path, from, to);
    }
    for dependency in &mut package.dependencies {
        if let Some(path) = &mut dependency.path {
            replace(path, from, to);
        }
    }
}

/// The path with the folder `from` at its start replaced by `to`.
fn replace(path: &mut PathBuf, from: &Path, to: &Path) {
    if let Ok(rest) = path.strip_prefix(from) {
        *path = to.join(rest);
    }
}

/// True when the answer of `cargo` for the candidate holds it: a package
/// with the candidate as its manifest, or a workspace whose root
/// `Cargo.toml` is the candidate (a virtual manifest).
pub(super) fn holds(metadata: &Metadata, paths: &Paths, candidate: &str) -> bool {
    let root = paths
        .relative(&metadata.workspace_root)
        .map(|root| join(&root, "Cargo.toml"));
    root.as_deref() == Some(candidate)
        || metadata
            .packages
            .iter()
            .any(|package| paths.relative(&package.manifest_path).as_deref() == Some(candidate))
}

#[cfg(test)]
mod tests;
