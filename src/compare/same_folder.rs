//! A gitlink of the index against a map folder (09a, the safety rule,
//! step 1): the same folder on the disk, not the same bytes. On a disk
//! that ignores the letter case (the default on macOS), the gitlink
//! `Docs` is the folder `docs`; on a disk that keeps it (Linux), they are
//! two folders.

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
    if !link.eq_ignore_ascii_case(path) {
        return false;
    }
    match (identity(&root.join(link)), identity(&root.join(path))) {
        (Some(of_link), Some(of_path)) => of_link == of_path,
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
        std::fs::create_dir_all(root.join("docs/ikarita")).expect("a folder");
        assert!(same_folder(&root, "docs", "docs"));
        assert!(!same_folder(&root, "docsx", "docs"));
        assert!(!same_folder(&root, "lib", "docs"));
        assert!(inside(&root, "docs/ikarita/a/b", "docs/ikarita"));
        assert!(!inside(&root, "docs/ikarita", "docs/ikarita"));
        assert!(!inside(&root, "docs/other/a", "docs/ikarita"));
        // No `.git` at the root: the disk counts as one that keeps the case.
        assert!(!same_folder(&root, "Missing", "missing"));
        let ignores = root.join("DOCS").is_dir();
        assert_eq!(same_folder(&root, "Docs", "docs"), ignores);
        assert_eq!(inside(&root, "DOCS/IKARITA/x", "docs/ikarita"), ignores);
        let _ = std::fs::remove_dir_all(&root);
    }
}
