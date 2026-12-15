//! Two paths of the repository that differ only in the letter case,
//! compared by the entry on the disk, not by the bytes: a gitlink of the
//! index against a map folder (09a, the safety rule, step 1), and a file
//! of the tree against a map file (10b, step 5). On a disk that ignores
//! the letter case (the default on macOS), the gitlink `Docs` is the
//! folder `docs` and `Readme.md` is `README.md`; on a disk that keeps it
//! (Linux), they are two entries.

use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The device and the inode of the entry at the path, with no link
/// followed.
fn identity(path: &Path) -> Option<(u64, u64)> {
    std::fs::symlink_metadata(path)
        .ok()
        .map(|meta| (meta.dev(), meta.ino()))
}

/// True when the disk of the root ignores the letter case: `.GIT` is the
/// entry `.git` of the root (a folder, or the file of a linked worktree or
/// of a submodule). With no `.git` at the root, the disk counts as one
/// that keeps the letter case.
fn ignores_case(root: &Path) -> bool {
    match (identity(&root.join(".git")), identity(&root.join(".GIT"))) {
        (Some(lower), Some(upper)) => lower == upper,
        _ => false,
    }
}

/// True when the gitlink `link` names the folder `path` (both from the
/// root): the same bytes; or the same name in another ASCII letter case
/// and the same entry on the disk (device and inode). When neither is on
/// the disk, a folder that the map writes at `path` would be the folder
/// of the gitlink exactly when the disk ignores the letter case.
#[must_use]
pub fn same_folder(root: &Path, link: &str, path: &str) -> bool {
    if link == path {
        return true;
    }
    link.eq_ignore_ascii_case(path) && same_entry(root, link, path)
}

/// True when the paths `one` and `other` (from the root), which differ
/// only in the letter case, are one entry on the disk (device and inode).
/// When neither is on the disk, an entry that the tool writes at one of
/// them would be the other exactly when the disk ignores the letter case.
/// When only one is on the disk, they are two entries.
#[must_use]
pub fn same_entry(root: &Path, one: &str, other: &str) -> bool {
    match (identity(&root.join(one)), identity(&root.join(other))) {
        (Some(of_one), Some(of_other)) => of_one == of_other,
        (None, None) => ignores_case(root),
        _ => false,
    }
}

/// True when the gitlink `link` is below the folder `folder` (both from
/// the root) on the disk: its first pieces name the folder
/// (`same_folder`), and it has more pieces.
#[must_use]
pub fn inside(root: &Path, link: &str, folder: &str) -> bool {
    let depth = folder.split('/').count();
    let pieces: Vec<&str> = link.split('/').collect();
    pieces.len() > depth && same_folder(root, &pieces[..depth].join("/"), folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_with_other_bytes_or_another_name() {
        let root = std::env::temp_dir().join(format!("same-folder-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("docs/map")).expect("a folder");
        assert!(same_folder(&root, "docs", "docs"));
        assert!(!same_folder(&root, "docsx", "docs"));
        assert!(!same_folder(&root, "lib", "docs"));
        assert!(inside(&root, "docs/map/a/b", "docs/map"));
        assert!(!inside(&root, "docs/map", "docs/map"));
        assert!(!inside(&root, "docs/other/a", "docs/map"));
        // No `.git` at the root: the disk counts as one that keeps the case.
        assert!(!same_folder(&root, "Missing", "missing"));
        let ignores = root.join("DOCS").is_dir();
        assert_eq!(same_folder(&root, "Docs", "docs"), ignores);
        assert_eq!(inside(&root, "DOCS/MAP/x", "docs/map"), ignores);
        let _ = std::fs::remove_dir_all(&root);
    }
}
